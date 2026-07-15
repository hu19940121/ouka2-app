<script setup lang="ts">
import type { ToastMessage } from '../composables/useToast'

defineProps<{
  toast: ToastMessage | null
}>()
</script>

<template>
  <Transition name="toast">
    <div v-if="toast" :class="['toast', `toast-${toast.type}`]">
      {{ toast.message }}
    </div>
  </Transition>
</template>
