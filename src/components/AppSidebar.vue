<script setup lang="ts">
import { computed } from 'vue'
import { NTag } from 'naive-ui'
import {
  FileText,
  Info,
  ListMusic,
  Plus,
  Settings,
  Upload,
} from 'lucide-vue-next'
import appLogo from '../assets/app-logo-ui.png'

const props = defineProps<{
  appVersion: string
  serverRunning: boolean
  serverPort: number
  isDebugMode: boolean
}>()

defineEmits<{
  custom: []
  install: []
  settings: []
  logs: []
  about: []
}>()

const serverStatusType = computed(() => (props.serverRunning ? 'success' : 'error'))
const serverStatusText = computed(() => (props.serverRunning ? '运行中' : '已停止'))
</script>

<template>
  <aside class="app-sidebar">
    <div class="brand">
      <div class="brand-mark">
        <img :src="appLogo" alt="欧卡2中国电台" />
      </div>
      <div>
        <h1>欧卡2中国电台</h1>
        <p>900+ 中文电台，畅听中国</p>
      </div>
    </div>

    <div :class="['server-card', { 'status-pulse': serverRunning }]">
      <div class="server-card-title">
        <span>本地服务器</span>
        <NTag :type="serverStatusType" round size="small">{{ serverStatusText }}</NTag>
      </div>
      <p>端口 {{ serverPort }}</p>
    </div>

    <nav class="side-nav" aria-label="主导航">
      <button class="side-nav-item active" type="button">
        <ListMusic :size="20" class="nav-icon" />
        电台列表
      </button>
      <button class="side-nav-item" type="button" @click="$emit('custom')">
        <Plus :size="20" class="nav-icon" />
        自定义电台
      </button>
      <button class="side-nav-item" type="button" @click="$emit('install')">
        <Upload :size="20" class="nav-icon" />
        管理队列
      </button>
      <button class="side-nav-item" type="button" @click="$emit('settings')">
        <Settings :size="20" class="nav-icon" />
        设置
      </button>
      <button
        v-if="isDebugMode"
        class="side-nav-item"
        type="button"
        @click="$emit('logs')"
      >
        <FileText :size="20" class="nav-icon" />
        日志
      </button>
      <button class="side-nav-item" type="button" @click="$emit('about')">
        <Info :size="20" class="nav-icon" />
        关于
      </button>
    </nav>

    <div class="sidebar-footer">
      <span>版本 {{ appVersion }}</span>
    </div>
  </aside>
</template>
