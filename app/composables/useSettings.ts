import { ref } from 'vue'
import type { AppSettings } from '~/types/settings'
import { DEFAULT_SETTINGS } from '~/types/settings'

// Module-level singleton
const settings = ref<AppSettings>({ ...DEFAULT_SETTINGS })
const loaded = ref(false)

export function useSettings() {
  const tauri = useTauri()
  const colorMode = useColorMode()

  async function loadSettings() {
    try {
      const raw = await tauri.getAllSettings()
      const parsed: Partial<AppSettings> = {}
      for (const [key, value] of Object.entries(raw)) {
        try {
          ;(parsed as Record<string, unknown>)[key] = JSON.parse(value)
        } catch {
          ;(parsed as Record<string, unknown>)[key] = value
        }
      }
      settings.value = { ...DEFAULT_SETTINGS, ...parsed }
      applyTheme(settings.value.theme)
      loaded.value = true
    } catch {
      // Use defaults on error
      loaded.value = true
    }
  }

  async function setSetting<K extends keyof AppSettings>(key: K, value: AppSettings[K]) {
    settings.value[key] = value
    await tauri.setSetting(key, JSON.stringify(value))
    if (key === 'theme') applyTheme(value as AppSettings['theme'])
  }

  function applyTheme(theme: AppSettings['theme']) {
    colorMode.preference = theme
  }

  return {
    settings,
    loaded,
    loadSettings,
    setSetting,
  }
}
