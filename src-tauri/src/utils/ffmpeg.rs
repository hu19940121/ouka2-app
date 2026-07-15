//! FFmpeg 工具模块

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use tauri::Manager;
use tokio::io::AsyncReadExt;
use tokio::process::Command as TokioCommand;

/// FFmpeg 管理器
pub struct FFmpegManager;

impl FFmpegManager {
    /// 检测系统中的 FFmpeg
    ///
    /// 按以下顺序查找：
    /// 1. 应用资源目录中的 FFmpeg (binaries/ffmpeg 或 binaries/ffmpeg.exe)
    /// 2. 系统 PATH 中的 FFmpeg
    pub fn detect_ffmpeg(app_resource_dir: Option<&PathBuf>) -> Option<PathBuf> {
        // 根据目标系统确定 FFmpeg 二进制文件名
        #[cfg(target_os = "windows")]
        let ffmpeg_binary = "ffmpeg.exe";
        #[cfg(not(target_os = "windows"))]
        let ffmpeg_binary = "ffmpeg";

        // 1. 检查应用资源目录 (Tauri 会将 binaries 目录打包到 resources)
        if let Some(resource_dir) = app_resource_dir {
            // Tauri 2 资源路径结构
            let bundled_paths = [
                resource_dir.join("binaries").join(ffmpeg_binary),
                resource_dir.join(ffmpeg_binary),
            ];

            for bundled_ffmpeg in bundled_paths {
                if bundled_ffmpeg.exists() {
                    log::debug!("bundled ffmpeg: {:?}", bundled_ffmpeg);
                    return Some(bundled_ffmpeg);
                }
            }
        }

        // 2. 检查系统 PATH
        if Self::check_ffmpeg_in_path() {
            log::debug!("system ffmpeg from PATH");
            return Some(PathBuf::from("ffmpeg"));
        }

        log::error!("未找到 FFmpeg");
        None
    }

    /// 检查 FFmpeg 是否在系统 PATH 中
    fn check_ffmpeg_in_path() -> bool {
        #[cfg(target_os = "windows")]
        let result = Command::new("cmd")
            .args(["/C", "ffmpeg", "-version"])
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false);

        #[cfg(not(target_os = "windows"))]
        let result = Command::new("ffmpeg")
            .arg("-version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false);

        result
    }

    /// 获取 FFmpeg 版本信息
    pub fn get_version(ffmpeg_path: &PathBuf) -> Option<String> {
        Command::new(ffmpeg_path)
            .arg("-version")
            .output()
            .ok()
            .and_then(|output| {
                if output.status.success() {
                    String::from_utf8(output.stdout)
                        .ok()
                        .and_then(|s| s.lines().next().map(|l| l.to_string()))
                } else {
                    None
                }
            })
    }

    /// 校验流地址格式：仅允许 http / https
    pub fn validate_stream_url(url: &str) -> Result<(), String> {
        let url = url.trim();
        if url.is_empty() {
            return Err("流地址不能为空".to_string());
        }
        if url.chars().any(|c| c.is_whitespace()) {
            return Err("流地址不能包含空白字符".to_string());
        }

        let lower = url.to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) {
            return Err("流地址必须以 http:// 或 https:// 开头".to_string());
        }

        // 粗略拒绝明显无效的主机部分
        let without_scheme = if let Some(rest) = lower.strip_prefix("https://") {
            rest
        } else {
            lower.trim_start_matches("http://")
        };
        if without_scheme.is_empty() || without_scheme.starts_with('/') {
            return Err("流地址格式无效，请检查主机名".to_string());
        }

        Ok(())
    }

    /// 用 FFmpeg 探测流是否可打开（短超时采样）
    pub async fn probe_stream_url(ffmpeg_path: &Path, stream_url: &str) -> Result<(), String> {
        Self::validate_stream_url(stream_url)?;

        let mut cmd = TokioCommand::new(ffmpeg_path);
        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-reconnect",
            "1",
            "-reconnect_streamed",
            "1",
            "-reconnect_delay_max",
            "3",
            "-rw_timeout",
            "8000000",
            "-i",
            stream_url.trim(),
            "-t",
            "2",
            "-vn",
            "-f",
            "null",
            "-",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

        #[cfg(target_os = "windows")]
        {
            #[allow(unused_imports)]
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("无法启动 FFmpeg 探测: {}", e))?;

        let stderr = child.stderr.take();
        let wait_result = tokio::time::timeout(Duration::from_secs(12), child.wait()).await;

        match wait_result {
            Ok(Ok(status)) if status.success() => Ok(()),
            Ok(Ok(status)) => {
                let detail = read_stderr_preview(stderr).await;
                let code = status.code().unwrap_or(-1);
                if detail.is_empty() {
                    Err(format!(
                        "流地址无法播放（FFmpeg 退出码 {}），请确认链接可访问且为 FFmpeg 支持的格式",
                        code
                    ))
                } else {
                    Err(format!("流地址无法播放: {}", detail))
                }
            }
            Ok(Err(e)) => Err(format!("FFmpeg 探测失败: {}", e)),
            Err(_) => {
                let _ = child.kill().await;
                let _ = child.wait().await;
                Err("流地址探测超时，请检查网络或链接是否可达".to_string())
            }
        }
    }
}

async fn read_stderr_preview(
    stderr: Option<impl tokio::io::AsyncRead + Unpin>,
) -> String {
    let Some(mut stderr) = stderr else {
        return String::new();
    };

    let mut buf = Vec::new();
    let _ = tokio::time::timeout(Duration::from_millis(500), stderr.read_to_end(&mut buf)).await;
    String::from_utf8_lossy(&buf)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .take(3)
        .collect::<Vec<_>>()
        .join("；")
        .chars()
        .take(280)
        .collect()
}

/// 检查 FFmpeg 是否可用
#[tauri::command]
pub fn check_ffmpeg(app_handle: tauri::AppHandle) -> Result<String, String> {
    // 获取资源目录，与 lib.rs 初始化时的逻辑保持一致
    let resource_dir = app_handle.path().resource_dir().ok();

    if let Some(path) = FFmpegManager::detect_ffmpeg(resource_dir.as_ref()) {
        if let Some(version) = FFmpegManager::get_version(&path) {
            Ok(version)
        } else {
            Err("FFmpeg 存在但无法获取版本信息".to_string())
        }
    } else {
        Err(
            "FFmpeg 未安装。请下载 FFmpeg 并放到应用目录的 binaries 文件夹中，或安装到系统 PATH"
                .to_string(),
        )
    }
}
