// 电台信息
export interface Station {
    id: string
    name: string
    subtitle: string
    image: string
    province: string
    play_url_low?: string
    mp3_play_url_low?: string
    mp3_play_url_high?: string
    is_custom?: boolean
}

// 服务器状态
export interface ServerStatus {
    running: boolean
    port: number
    active_streams: number
    total_stations: number
}

// 诊断日志
export interface DiagnosticLogEntry {
    time: string
    level: 'debug' | 'info' | 'warn' | 'error'
    module: 'app' | 'server' | 'stream' | 'ffmpeg' | 'api' | 'diagnostics' | string
    message: string
    stationId?: string
    stationName?: string
    detail?: string
}

// 爬虫进度
export interface CrawlProgress {
    current: number
    total: number
    province: string
    stations_found: number
}

// 省份统计
export type ProvinceStats = [string, number][]

// 安装列表状态
export interface InstallSelectionState {
    stationIds: string[]
    hasSavedSelection: boolean
}

// 安装到欧卡2的结果
export interface InstallResult {
    path: string
    backupPath?: string | null
    port: number
}

// 已安装 SII 与当前服务器端口对照
export interface PortMatchStatus {
    hasInstall: boolean
    installedPort?: number | null
    currentPort: number
    serverRunning: boolean
    matches: boolean
}
