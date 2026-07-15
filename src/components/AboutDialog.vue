<script setup lang="ts">
import { NButton } from 'naive-ui'

defineProps<{
  visible: boolean
  appVersion: string
}>()

const emit = defineEmits<{
  close: []
}>()
</script>

<template>
  <Transition name="modal">
    <div v-if="visible" class="modal-overlay" @click.self="emit('close')">
      <div class="modal-content info-dialog">
        <div class="modal-header">
          <div>
            <h2>关于欧卡2中国电台</h2>
            <p>版本 {{ appVersion }} · ETS2-CN-Radio</p>
          </div>
        </div>

        <div class="about-body">
          <p>
            这是一个面向《欧洲卡车模拟 2》的中文电台管理工具，用本地代理服务把中文电台流写入并提供给游戏播放。
          </p>
          <div class="about-grid">
            <span>应用标识</span>
            <strong>com.ouka2.radio</strong>
            <span>技术栈</span>
            <strong>Vue 3 / Tauri 2 / Naive UI</strong>
            <span>主要能力</span>
            <strong>电台抓取、本地播放、队列安装、日志诊断</strong>
          </div>
        </div>

        <div class="modal-footer">
          <NButton type="primary" @click="emit('close')">关闭</NButton>
        </div>
      </div>
    </div>
  </Transition>
</template>
