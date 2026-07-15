<script setup lang="ts">
import { NButton, NInput, NSelect, NTooltip } from 'naive-ui'
import {
  ListMusic,
  Moon,
  Plus,
  RefreshCw,
  Search,
  Sun,
} from 'lucide-vue-next'

defineProps<{
  searchQuery: string
  selectedProvince: string
  provinceOptions: Array<{ label: string; value: string }>
  isDarkTheme: boolean
  themeToggleLabel: string
  isCrawling: boolean
  selectedStationCount: number
}>()

const emit = defineEmits<{
  'update:searchQuery': [value: string]
  'update:selectedProvince': [value: string]
  'toggle-theme': []
  crawl: []
  custom: []
  install: []
}>()
</script>

<template>
  <header class="topbar">
    <div class="search-control">
      <NInput
        :value="searchQuery"
        clearable
        placeholder="搜索电台..."
        size="large"
        @update:value="emit('update:searchQuery', $event)"
      >
        <template #prefix>
          <Search :size="20" />
        </template>
      </NInput>
    </div>

    <NSelect
      :value="selectedProvince"
      class="province-control"
      :options="provinceOptions"
      size="large"
      @update:value="emit('update:selectedProvince', $event)"
    />

    <NTooltip trigger="hover">
      <template #trigger>
        <NButton
          circle
          secondary
          size="large"
          class="theme-toggle-button"
          :aria-label="themeToggleLabel"
          :title="themeToggleLabel"
          @click="emit('toggle-theme')"
        >
          <template #icon>
            <Sun v-if="isDarkTheme" :size="20" />
            <Moon v-else :size="20" />
          </template>
        </NButton>
      </template>
      {{ themeToggleLabel }}
    </NTooltip>

    <NTooltip trigger="hover">
      <template #trigger>
        <NButton
          secondary
          size="large"
          :loading="isCrawling"
          @click="emit('crawl')"
        >
          <template #icon>
            <RefreshCw :size="19" />
          </template>
          刷新数据
        </NButton>
      </template>
      从云听重新获取最新电台列表
    </NTooltip>

    <NButton type="primary" secondary size="large" @click="emit('custom')">
      <template #icon>
        <Plus :size="20" />
      </template>
      添加自定义电台
    </NButton>

    <NButton secondary size="large" @click="emit('install')">
      <template #icon>
        <ListMusic :size="20" />
      </template>
      安装列表
      <span class="topbar-count">{{ selectedStationCount }}</span>
    </NButton>
  </header>
</template>
