export interface AppSettings {
  theme: 'light' | 'dark' | 'system'
  autoLockTimeout: number
  clipboardClearTimeout: number
  defaultConnectionTimeout: number
  showConnectionLatency: boolean
  confirmDestructiveQueries: boolean
  queryHistoryLimit: number
  sidebarWidth: number
  rightPanelWidth: number
}

export const DEFAULT_SETTINGS: AppSettings = {
  theme: 'system',
  autoLockTimeout: 0,
  clipboardClearTimeout: 30,
  defaultConnectionTimeout: 10,
  showConnectionLatency: true,
  confirmDestructiveQueries: true,
  queryHistoryLimit: 100,
  sidebarWidth: 240,
  rightPanelWidth: 400,
}
