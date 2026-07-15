import { ref } from 'vue'

const DEBUG_MODE_STORAGE_KEY = 'ouka2-debug-mode'
const THEME_STORAGE_KEY = 'ouka2-theme'
const AUTO_START_SERVER_STORAGE_KEY = 'ouka2-auto-start-server'

const readBool = (key: string, defaultValue: boolean) => {
  const raw = localStorage.getItem(key)
  if (raw === null) return defaultValue
  return raw === 'true'
}

export function useAppSettings() {
  const isDebugMode = ref(readBool(DEBUG_MODE_STORAGE_KEY, false))
  const isDarkTheme = ref(localStorage.getItem(THEME_STORAGE_KEY) === 'dark')
  // 默认开启：本地键不存在时视为 true
  const autoStartServer = ref(readBool(AUTO_START_SERVER_STORAGE_KEY, true))

  const applyDocumentTheme = (isDark: boolean) => {
    document.documentElement.dataset.theme = isDark ? 'dark' : 'light'
    document.documentElement.style.colorScheme = isDark ? 'dark' : 'light'
  }

  applyDocumentTheme(isDarkTheme.value)

  const setDebugMode = (value: boolean) => {
    isDebugMode.value = value
    localStorage.setItem(DEBUG_MODE_STORAGE_KEY, String(value))
  }

  const setDarkTheme = (value: boolean) => {
    isDarkTheme.value = value
    localStorage.setItem(THEME_STORAGE_KEY, value ? 'dark' : 'light')
    applyDocumentTheme(value)
  }

  const setAutoStartServer = (value: boolean) => {
    autoStartServer.value = value
    localStorage.setItem(AUTO_START_SERVER_STORAGE_KEY, String(value))
  }

  return {
    isDebugMode,
    isDarkTheme,
    autoStartServer,
    setDebugMode,
    setDarkTheme,
    setAutoStartServer,
  }
}
