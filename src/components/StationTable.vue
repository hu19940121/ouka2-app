<script setup lang="ts">
import { computed, h } from 'vue'
import { NCheckbox, NDataTable, NTag, type DataTableColumns } from 'naive-ui'
import { Copy, Pause, Play, RadioTower, Trash2 } from 'lucide-vue-next'
import type { Station } from '../types'

const props = defineProps<{
  stations: Station[]
  selectedStationIds: string[]
  selectedStationCount: number
  totalStationCount: number
  currentStationId: string | null
  /** 底部播放器是否正在出声 */
  isPlaying: boolean
  serverRunning: boolean
  isLoading: boolean
}>()

const emit = defineEmits<{
  toggle: [station: Station]
  'toggle-all': []
  play: [station: Station]
  pause: [station: Station]
  copy: [station: Station]
  delete: [station: Station]
}>()

const selectedStationIdSet = computed(() => new Set(props.selectedStationIds))
const filteredStationIds = computed(() => props.stations.map((station) => station.id))
const allFilteredSelected = computed(() =>
  filteredStationIds.value.length > 0 &&
  filteredStationIds.value.every((id) => selectedStationIdSet.value.has(id))
)
const someFilteredSelected = computed(() =>
  filteredStationIds.value.some((id) => selectedStationIdSet.value.has(id))
)

const isStationSelected = (station: Station) => selectedStationIdSet.value.has(station.id)

const isCurrentPlaying = (station: Station) =>
  props.currentStationId === station.id && props.isPlaying

const isCurrentStation = (station: Station) => props.currentStationId === station.id

const stationTableColumns = computed<DataTableColumns<Station>>(() => [
  {
    title: () => h(NCheckbox, {
      checked: allFilteredSelected.value,
      indeterminate: someFilteredSelected.value && !allFilteredSelected.value,
      disabled: props.stations.length === 0,
      'onUpdate:checked': () => emit('toggle-all'),
    }),
    key: 'selection',
    width: 48,
    fixed: 'left',
    render: (station) => h(NCheckbox, {
      checked: isStationSelected(station),
      'onUpdate:checked': () => emit('toggle', station),
    }),
  },
  {
    title: '电台名称',
    key: 'name',
    minWidth: 300,
    render: (station) => h('div', { class: 'station-name-cell' }, [
      h('div', { class: 'station-title-line' }, [
        h('span', { class: 'station-title' }, station.name),
        isCurrentPlaying(station)
          ? h('span', { class: 'playing-badge' }, [
              h(RadioTower, { size: 14 }),
              '正在播放',
            ])
          : isCurrentStation(station)
            ? h('span', { class: 'playing-badge is-paused' }, '已暂停')
            : null,
      ]),
      h(
        'div',
        { class: 'station-subtitle' },
        station.subtitle || (station.is_custom ? '自定义电台' : '可用')
      ),
    ]),
  },
  {
    title: '地区',
    key: 'province',
    width: 96,
    ellipsis: { tooltip: true },
  },
  {
    title: '操作',
    key: 'actions',
    width: 92,
    align: 'right',
    render: (station) => {
      const playing = isCurrentPlaying(station)
      const playTitle = !props.serverRunning
        ? '请先启动服务器'
        : playing
          ? '暂停'
          : isCurrentStation(station)
            ? '继续播放'
            : '播放'

      return h('div', { class: 'station-actions-cell' }, [
        h('button', {
          class: ['table-icon-button', 'primary', { 'is-playing': playing }],
          type: 'button',
          disabled: !props.serverRunning,
          title: playTitle,
          onClick: () => {
            if (playing) {
              emit('pause', station)
            } else {
              emit('play', station)
            }
          },
        }, playing
          ? h(Pause, { size: 16, fill: 'currentColor' })
          : h(Play, { size: 16, fill: 'currentColor' })),
        h('button', {
          class: 'table-icon-button',
          type: 'button',
          title: '复制地址',
          onClick: () => emit('copy', station),
        }, h(Copy, { size: 17 })),
        station.is_custom
          ? h('button', {
              class: 'table-icon-button danger',
              type: 'button',
              title: '删除自定义电台',
              onClick: () => emit('delete', station),
            }, h(Trash2, { size: 16 }))
          : null,
      ])
    },
  },
])
</script>

<template>
  <section class="station-panel">
    <div class="station-panel-header">
      <div>
        <h2>电台列表</h2>
        <p>显示 {{ stations.length }} / {{ totalStationCount }} 个电台</p>
      </div>
      <NTag round>{{ selectedStationCount }} 个待安装</NTag>
    </div>

    <NDataTable
      class="station-data-table"
      :columns="stationTableColumns"
      :data="stations"
      :loading="isLoading"
      :row-key="(station: Station) => station.id"
      :row-class-name="(station: Station) => currentStationId === station.id ? 'is-current-row' : ''"
      :bordered="false"
      :single-line="true"
      :scroll-x="620"
      max-height="100%"
      flex-height
      virtual-scroll
    />
  </section>
</template>
