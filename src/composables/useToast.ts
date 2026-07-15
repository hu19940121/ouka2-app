import { ref } from 'vue'

export type ToastType = 'success' | 'error' | 'info'

export interface ToastMessage {
  message: string
  type: ToastType
}

export function useToast(durationMs = 3000) {
  const toast = ref<ToastMessage | null>(null)
  let hideTimer: ReturnType<typeof setTimeout> | null = null

  const showToast = (message: string, type: ToastType = 'info') => {
    if (hideTimer) {
      clearTimeout(hideTimer)
      hideTimer = null
    }

    toast.value = { message, type }
    hideTimer = setTimeout(() => {
      toast.value = null
      hideTimer = null
    }, durationMs)
  }

  return {
    toast,
    showToast,
  }
}
