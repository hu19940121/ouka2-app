<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { NConfigProvider, zhCN } from 'naive-ui'
import { CUSTOM_STATION_FILTER, useRadioStore } from './stores/radio'
import { useAppSettings } from './composables/useAppSettings'
import { useNaiveTheme } from './composables/useNaiveTheme'
import { useToast } from './composables/useToast'
import AboutDialog from './components/AboutDialog.vue'
import AppSidebar from './components/AppSidebar.vue'
import AppToast from './components/AppToast.vue'
import AppTopbar from './components/AppTopbar.vue'
import AudioPlayer from './components/AudioPlayer.vue'
import CrawlProgress from './components/CrawlProgress.vue'
import CustomStationDialog from './components/CustomStationDialog.vue'
import InstallStationsDialog from './components/InstallStationsDialog.vue'
import InstallQueuePanel from './components/InstallQueuePanel.vue'
import LogPanel from './components/LogPanel.vue'
import SettingsDialog from './components/SettingsDialog.vue'
import StationTable from './components/StationTable.vue'
import type { Station } from './types'
import './styles/app-shell.css'

const store = useRadioStore()
const appVersion = __APP_VERSION__
const {
  isDebugMode,
  isDarkTheme,
  autoStartServer,
  setDebugMode,
  setDarkTheme,
  setAutoStartServer,
} = useAppSettings()
const { currentNaiveTheme, themeToggleLabel, naiveThemeOverrides } = useNaiveTheme(isDarkTheme)
const { toast, showToast } = useToast()

const currentStation = ref<Station | null>(null)
const playerKey = ref(0)
const isPlayerPlaying = ref(false)
const playerRef = ref<{
  togglePlay: () => void
  pause: () => void
  resume: () => Promise<void>
} | null>(null)
const showCustomDialog = ref(false)
const isAddingCustom = ref(false)
const showInstallDialog = ref(false)
const isInstalling = ref(false)
const showLogPanel = ref(false)
const showSettingsDialog = ref(false)
const showAboutDialog = ref(false)
const isPlayerCollapsed = ref(false)
const bootIn = ref(true)

let statusPollTimer: ReturnType<typeof setInterval> | null = null
let bootTimer: ReturnType<typeof setTimeout> | null = null

const provinceOptions = computed(() => [
  { label: '全部地区', value: '' },
  { label: '自定义电台', value: CUSTOM_STATION_FILTER },
  ...store.provinces.map((province) => ({ label: province, value: province })),
])

const currentStreamUrl = computed(() => {
  if (!currentStation.value) return ''
  return store.getStreamUrl(currentStation.value.id)
})

const notifyPortMismatch = async () => {
  try {
    const status = await store.checkInstallPortMatch()
    // 仅在服务器已启动且能解析已安装端口时提示，避免默认端口误报
    if (
      !status.serverRunning ||
      !status.hasInstall ||
      status.matches ||
      status.installedPort == null
    ) {
      return
    }

    showToast(
      `游戏配置端口为 ${status.installedPort}，当前服务器为 ${status.currentPort}，请重新「安装选中电台」`,
      'error'
    )
  } catch {
    // 端口检查失败不影响主流程
  }
}

const handleToggleStationSelection = async (station: Station) => {
  await store.toggleStationSelection(station.id)
}

const handleToggleAllFiltered = async () => {
  const filteredIds = store.filteredStations.map((station) => station.id)
  if (filteredIds.length === 0) return

  const selectedSet = new Set(store.selectedStationIds)
  const allSelected = filteredIds.every((id) => selectedSet.has(id))

  if (allSelected) {
    const filteredIdSet = new Set(filteredIds)
    await store.setSelectedStationIds(
      store.selectedStationIds.filter((id) => !filteredIdSet.has(id))
    )
    return
  }

  await store.setSelectedStationIds(
    Array.from(new Set([...store.selectedStationIds, ...filteredIds]))
  )
}

const handleRemoveFromQueue = async (stationId: string) => {
  await store.setSelectedStationIds(
    store.selectedStationIds.filter((id) => id !== stationId)
  )
}

const handleClearQueue = async () => {
  await store.setSelectedStationIds([])
}

const handlePlay = async (station: Station) => {
  if (!store.serverStatus.running) {
    showToast('请先启动服务器', 'error')
    return
  }

  isPlayerCollapsed.value = false

  // 同一电台：暂停中则继续播放，避免整条流重建
  if (currentStation.value?.id === station.id) {
    if (!isPlayerPlaying.value) {
      await playerRef.value?.resume()
    }
    return
  }

  if (currentStation.value) {
    currentStation.value = null
    isPlayerPlaying.value = false
    playerKey.value++
    await new Promise((resolve) => setTimeout(resolve, 50))
  }

  await store.stopActiveStreams()
  isPlayerPlaying.value = false
  playerKey.value++
  currentStation.value = station
}

const handlePauseStation = (station: Station) => {
  if (currentStation.value?.id !== station.id) return
  playerRef.value?.pause()
}

const handlePlayerPlayingChange = (playing: boolean) => {
  isPlayerPlaying.value = playing
}

const handlePlayAdjacent = async (direction: -1 | 1) => {
  const stations = store.filteredStations
  if (!currentStation.value || stations.length <= 1) return

  const currentIndex = stations.findIndex(
    (station) => station.id === currentStation.value?.id
  )
  const baseIndex = currentIndex >= 0 ? currentIndex : 0
  const nextIndex = (baseIndex + direction + stations.length) % stations.length
  await handlePlay(stations[nextIndex])
}

const handleCopyStationUrl = async (station: Station) => {
  try {
    await navigator.clipboard.writeText(store.getStreamUrl(station.id))
    showToast('地址已复制到剪贴板', 'success')
  } catch {
    showToast('复制失败，请稍后重试', 'error')
  }
}

const handleClosePlayer = async () => {
  currentStation.value = null
  isPlayerPlaying.value = false
  isPlayerCollapsed.value = false
  playerKey.value++
  await store.stopActiveStreams()
}

const handleStartServer = async (options?: { silent?: boolean }) => {
  await store.startServer()
  if (store.serverStatus.running) {
    if (!options?.silent) {
      showToast('服务器已启动', 'success')
    }
    await notifyPortMismatch()
  } else if (store.error) {
    showToast(store.error, 'error')
  }
}

const handleStopServer = async () => {
  currentStation.value = null
  isPlayerPlaying.value = false
  playerKey.value++
  await store.stopServer()
  showToast('服务器已停止', 'info')
}

const handleOpenLogs = () => {
  if (!isDebugMode.value) {
    showToast('请先在设置中打开调试模式', 'info')
    return
  }
  showLogPanel.value = true
}

const handleToggleDebugMode = (value: boolean) => {
  setDebugMode(value)
  if (!value) {
    showLogPanel.value = false
  }
}

const handleCrawl = async () => {
  await store.crawlStations()
  await store.syncInstallSelection()
  showToast(`已获取 ${store.stations.length} 个电台`, 'success')
}

const handleInstall = async () => {
  if (store.allStations.length === 0) {
    showToast('没有可安装的电台，请先刷新数据', 'error')
    return
  }

  if (store.selectedStationCount === 0) {
    showToast('请先选择要安装的电台', 'error')
    return
  }

  isInstalling.value = true
  try {
    const result = await store.installToEts2(store.selectedStationIds)
    const backupHint = result.backupPath ? '（已备份原配置）' : ''
    showToast(
      `已安装 ${store.selectedStationCount} 个电台到: ${result.path}${backupHint}`,
      'success'
    )
  } catch (e) {
    showToast(String(e), 'error')
  } finally {
    isInstalling.value = false
  }
}

const handleConfirmInstall = async (stationIds: string[]) => {
  await store.setSelectedStationIds(stationIds)
  showInstallDialog.value = false
  showToast(`安装队列已更新，共 ${stationIds.length} 个电台`, 'success')
}

const openInstallDialog = async () => {
  if (store.allStations.length === 0) {
    showToast('没有可选择的电台，请先刷新数据', 'error')
    return
  }

  await store.syncInstallSelection()
  showInstallDialog.value = true
}

const handleAddCustom = async (payload: { name: string; url: string }) => {
  if (!payload.name || !payload.url) {
    showToast('请填写电台名称和流地址', 'error')
    return
  }

  isAddingCustom.value = true
  try {
    await store.addCustomStation(payload.name, payload.url)
    showCustomDialog.value = false
    showToast('自定义电台添加成功', 'success')
  } catch (e) {
    showToast(String(e), 'error')
  } finally {
    isAddingCustom.value = false
  }
}

const handleDeleteStation = async (station: Station) => {
  try {
    await store.removeCustomStation(station.id)
    if (currentStation.value?.id === station.id) {
      await handleClosePlayer()
    }
    showToast(`已删除: ${station.name}`, 'success')
  } catch (e) {
    showToast(String(e), 'error')
  }
}

onMounted(async () => {
  // 入场动画只播一次，结束后去掉 class 避免后续布局抖动
  bootTimer = setTimeout(() => {
    bootIn.value = false
    bootTimer = null
  }, 700)

  await store.initDiagnosticLogs()
  await store.checkFfmpeg()
  await store.loadStations()
  await store.loadCustomStations()
  await store.loadInstallSelection()

  if (store.allStations.length === 0) {
    showToast('首次使用，请点击“刷新数据”获取电台', 'info')
  }

  if (autoStartServer.value) {
    await handleStartServer({ silent: true })
    if (store.serverStatus.running) {
      showToast(`本地服务器已自动启动（端口 ${store.serverStatus.port}）`, 'success')
    }
  } else {
    await store.refreshServerStatus()
    await notifyPortMismatch()
  }

  statusPollTimer = setInterval(() => {
    if (store.serverStatus.running) {
      store.refreshServerStatus()
    }
  }, 5000)
})

onUnmounted(() => {
  if (statusPollTimer) {
    clearInterval(statusPollTimer)
    statusPollTimer = null
  }
  if (bootTimer) {
    clearTimeout(bootTimer)
    bootTimer = null
  }
})
</script>

<template>
  <NConfigProvider
    :locale="zhCN"
    :theme="currentNaiveTheme"
    :theme-overrides="naiveThemeOverrides"
  >
    <div :class="['app-shell', { 'theme-dark': isDarkTheme, 'boot-in': bootIn }]">
      <AppSidebar
        :app-version="appVersion"
        :server-running="store.serverStatus.running"
        :server-port="store.serverStatus.port"
        :is-debug-mode="isDebugMode"
        @custom="showCustomDialog = true"
        @install="openInstallDialog"
        @settings="showSettingsDialog = true"
        @logs="handleOpenLogs"
        @about="showAboutDialog = true"
      />

      <div class="app-main">
        <AppTopbar
          :search-query="store.searchQuery"
          :selected-province="store.selectedProvince"
          :province-options="provinceOptions"
          :is-dark-theme="isDarkTheme"
          :theme-toggle-label="themeToggleLabel"
          :is-crawling="store.isCrawling"
          :selected-station-count="store.selectedStationCount"
          @update:search-query="store.searchQuery = $event"
          @update:selected-province="store.selectedProvince = $event"
          @toggle-theme="setDarkTheme(!isDarkTheme)"
          @crawl="handleCrawl"
          @custom="showCustomDialog = true"
          @install="openInstallDialog"
        />

        <div class="content-grid">
          <StationTable
            :stations="store.filteredStations"
            :selected-station-ids="store.selectedStationIds"
            :selected-station-count="store.selectedStationCount"
            :total-station-count="store.allStations.length"
            :current-station-id="currentStation?.id ?? null"
            :is-playing="isPlayerPlaying"
            :server-running="store.serverStatus.running"
            :is-loading="store.isLoading"
            @toggle="handleToggleStationSelection"
            @toggle-all="handleToggleAllFiltered"
            @play="handlePlay"
            @pause="handlePauseStation"
            @copy="handleCopyStationUrl"
            @delete="handleDeleteStation"
          />

          <InstallQueuePanel
            :status="store.serverStatus"
            :station-count="store.allStations.length"
            :selected-stations="store.selectedStations"
            :selected-station-count="store.selectedStationCount"
            :ffmpeg-status="store.ffmpegStatus"
            :log-count="store.diagnosticLogs.length"
            :error-log-count="store.diagnosticErrorCount"
            :is-crawling="store.isCrawling"
            :is-installing="isInstalling"
            @start="handleStartServer()"
            @stop="handleStopServer"
            @crawl="handleCrawl"
            @install="handleInstall"
            @logs="handleOpenLogs"
            @manage="openInstallDialog"
            @clear="handleClearQueue"
            @remove="handleRemoveFromQueue"
          />
        </div>
      </div>

      <AudioPlayer
        ref="playerRef"
        :key="playerKey"
        :station="currentStation"
        :stream-url="currentStreamUrl"
        :stations="store.filteredStations"
        :current-station-id="currentStation?.id ?? null"
        :collapsed="isPlayerCollapsed"
        @previous="handlePlayAdjacent(-1)"
        @next="handlePlayAdjacent(1)"
        @toggle-collapse="isPlayerCollapsed = !isPlayerCollapsed"
        @close="handleClosePlayer"
        @playing-change="handlePlayerPlayingChange"
      />

      <LogPanel
        :visible="showLogPanel"
        :logs="store.diagnosticLogs"
        @close="showLogPanel = false"
        @clear="store.clearDiagnosticLogs()"
      />

      <Transition name="crawl-fade">
        <CrawlProgress
          v-if="store.isCrawling && store.crawlProgress"
          :progress="store.crawlProgress"
        />
      </Transition>

      <InstallStationsDialog
        :visible="showInstallDialog"
        :stations="store.allStations"
        :provinces="store.provinces"
        :selected-station-ids="store.selectedStationIds"
        :custom-filter-value="CUSTOM_STATION_FILTER"
        :is-installing="isInstalling"
        @close="showInstallDialog = false"
        @confirm="handleConfirmInstall"
      />

      <CustomStationDialog
        :visible="showCustomDialog"
        :loading="isAddingCustom"
        @close="showCustomDialog = false"
        @submit="handleAddCustom"
      />

      <SettingsDialog
        :visible="showSettingsDialog"
        :is-dark-theme="isDarkTheme"
        :is-debug-mode="isDebugMode"
        :auto-start-server="autoStartServer"
        @close="showSettingsDialog = false"
        @update:is-dark-theme="setDarkTheme"
        @update:is-debug-mode="handleToggleDebugMode"
        @update:auto-start-server="setAutoStartServer"
      />

      <AboutDialog
        :visible="showAboutDialog"
        :app-version="appVersion"
        @close="showAboutDialog = false"
      />

      <AppToast :toast="toast" />
    </div>
  </NConfigProvider>
</template>
