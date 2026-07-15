<script setup lang="ts">
import { NButton, NSwitch } from 'naive-ui'
import { Settings } from 'lucide-vue-next'

defineProps<{
  visible: boolean
  isDarkTheme: boolean
  isDebugMode: boolean
  autoStartServer: boolean
}>()

const emit = defineEmits<{
  close: []
  'update:isDarkTheme': [value: boolean]
  'update:isDebugMode': [value: boolean]
  'update:autoStartServer': [value: boolean]
}>()
</script>

<template>
  <Transition name="modal">
    <div v-if="visible" class="modal-overlay" @click.self="emit('close')">
      <div class="modal-content info-dialog">
        <div class="modal-header">
          <div>
            <h2>设置</h2>
            <p>集中管理应用偏好和诊断入口。</p>
          </div>
        </div>

        <div class="settings-list">
          <div class="setting-row">
            <div>
              <strong>暗色主题</strong>
              <span>切换后会保存为本机偏好，下次打开自动沿用。</span>
            </div>
            <NSwitch
              :value="isDarkTheme"
              @update:value="emit('update:isDarkTheme', $event)"
            />
          </div>

          <div class="setting-row">
            <div>
              <strong>启动时自动开服务器</strong>
              <span>应用启动后自动启动本地流媒体服务器（默认开启）。</span>
            </div>
            <NSwitch
              :value="autoStartServer"
              @update:value="emit('update:autoStartServer', $event)"
            />
          </div>

          <div class="setting-row">
            <div>
              <strong>调试模式</strong>
              <span>打开后侧边栏显示“日志”菜单，用于查看运行诊断信息。</span>
            </div>
            <NSwitch
              :value="isDebugMode"
              @update:value="emit('update:isDebugMode', $event)"
            />
          </div>
        </div>

        <div class="empty-feature compact">
          <Settings :size="28" />
          <strong>更多设置敬请期待</strong>
          <span>服务器端口、播放偏好和安装路径等配置将在后续版本开放。</span>
        </div>

        <div class="modal-footer">
          <NButton type="primary" @click="emit('close')">知道了</NButton>
        </div>
      </div>
    </div>
  </Transition>
</template>
