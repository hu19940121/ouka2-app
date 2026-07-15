<script setup lang="ts">
import { ref, watch } from 'vue'
import { NButton, NInput } from 'naive-ui'

const props = defineProps<{
  visible: boolean
  loading?: boolean
}>()

const emit = defineEmits<{
  close: []
  submit: [payload: { name: string; url: string }]
}>()

const customName = ref('')
const customUrl = ref('')

watch(
  () => props.visible,
  (visible) => {
    if (visible) {
      customName.value = ''
      customUrl.value = ''
    }
  }
)

const handleSubmit = () => {
  emit('submit', {
    name: customName.value.trim(),
    url: customUrl.value.trim(),
  })
}
</script>

<template>
  <Transition name="modal">
    <div v-if="visible" class="modal-overlay" @click.self="emit('close')">
      <div class="modal-content custom-station-dialog">
        <div class="modal-header">
          <div>
            <h2>添加自定义电台</h2>
            <p>支持 m3u8 / mp3 / 其他 FFmpeg 可识别的流地址（保存前会探测可达性）</p>
          </div>
        </div>

        <div class="modal-body">
          <label class="form-group">
            <span>电台名称</span>
            <NInput
              v-model:value="customName"
              placeholder="例如：我的电台"
              :disabled="loading"
              @keyup.enter="handleSubmit"
            />
          </label>

          <label class="form-group">
            <span>流地址</span>
            <NInput
              v-model:value="customUrl"
              placeholder="https://example.com/live.m3u8"
              :disabled="loading"
              @keyup.enter="handleSubmit"
            />
          </label>
          <p class="form-hint">地址须以 http:// 或 https:// 开头，添加时会用 FFmpeg 探测约 2 秒。</p>
        </div>

        <div class="modal-footer">
          <NButton :disabled="loading" @click="emit('close')">取消</NButton>
          <NButton
            type="primary"
            :loading="loading"
            :disabled="!customName.trim() || !customUrl.trim()"
            @click="handleSubmit"
          >
            {{ loading ? '探测中…' : '添加电台' }}
          </NButton>
        </div>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.form-hint {
  margin: -4px 0 0;
  color: var(--text-muted);
  font-size: 0.8rem;
  line-height: 1.45;
}
</style>
