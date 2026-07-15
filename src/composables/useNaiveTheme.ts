import { computed, type Ref } from 'vue'
import { darkTheme, type GlobalThemeOverrides } from 'naive-ui'

export function useNaiveTheme(isDarkTheme: Ref<boolean>) {
  const currentNaiveTheme = computed(() => (isDarkTheme.value ? darkTheme : null))
  const themeToggleLabel = computed(() =>
    isDarkTheme.value ? '切换到浅色主题' : '切换到暗色主题'
  )

  const naiveThemeOverrides = computed<GlobalThemeOverrides>(() => {
    const isDark = isDarkTheme.value
    const border = isDark ? '#303744' : '#e1e5eb'
    const borderHover = isDark ? '#3d4655' : '#d4dbe4'
    const borderFocus = isDark ? '#4b5a6d' : '#c8d2df'
    const surface = isDark ? '#181c23' : '#ffffff'
    const surfaceSoft = isDark ? '#20252e' : '#fbfcfd'
    const text = isDark ? '#e7ebf2' : '#202633'
    const textMuted = isDark ? '#aab2c0' : '#4f5968'
    const tableHover = isDark ? '#1d2b22' : '#f7faf8'
    const accentFocus = isDark ? 'rgba(85, 199, 122, 0.18)' : 'rgba(47, 158, 85, 0.08)'

    return {
      common: {
        primaryColor: isDark ? '#55c77a' : '#2f9e55',
        primaryColorHover: isDark ? '#6fdc91' : '#268646',
        primaryColorPressed: isDark ? '#39a85f' : '#1f6f3a',
        primaryColorSuppl: isDark ? '#55c77a' : '#2f9e55',
        borderRadius: '8px',
        borderRadiusSmall: '6px',
      },
      Button: {
        heightLarge: '40px',
        heightMedium: '34px',
        borderRadiusLarge: '6px',
        borderRadiusMedium: '6px',
        textColor: text,
        textColorHover: isDark ? '#7bd996' : '#1f6f3a',
        border: `1px solid ${border}`,
        borderHover: `1px solid ${borderHover}`,
      },
      Input: {
        heightLarge: '42px',
        borderRadius: '6px',
        border: `1px solid ${border}`,
        borderHover: `1px solid ${borderHover}`,
        borderFocus: `1px solid ${borderFocus}`,
        boxShadowFocus: `0 0 0 3px ${accentFocus}`,
        color: surface,
        textColor: text,
        placeholderColor: isDark ? '#7f8897' : '#a0a7b3',
      },
      Select: {
        peers: {
          InternalSelection: {
            heightLarge: '42px',
            borderRadius: '6px',
            border: `1px solid ${border}`,
            borderHover: `1px solid ${borderHover}`,
            borderFocus: `1px solid ${borderFocus}`,
            boxShadowFocus: `0 0 0 3px ${accentFocus}`,
            color: surface,
            textColor: text,
          },
        },
      },
      Tag: {
        borderRadius: '999px',
      },
      DataTable: {
        thColor: surfaceSoft,
        thTextColor: textMuted,
        tdColor: surface,
        tdColorHover: tableHover,
        borderColor: isDark ? '#303744' : '#e4e8ef',
        thFontWeight: '700',
        thPaddingMedium: '9px 12px',
        tdPaddingMedium: '8px 12px',
      },
    }
  })

  return {
    currentNaiveTheme,
    themeToggleLabel,
    naiveThemeOverrides,
  }
}
