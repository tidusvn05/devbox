import { ref } from 'vue'
import type { ImportResult } from '~/types/import-export'

const showExportDialog = ref(false)
const showImportDialog = ref(false)
const isExporting = ref(false)
const isImporting = ref(false)

export function useImportExport() {
  const tauri = useTauri()
  const toast = useToast()

  async function exportAsDevbox(projectIds: string[], includeCredentials: boolean, password: string): Promise<boolean> {
    isExporting.value = true
    try {
      const data = await tauri.exportProjects(projectIds, includeCredentials, password || undefined)
      // Trigger file download via blob
      const blob = new Blob([new Uint8Array(data)], { type: 'application/octet-stream' })
      downloadBlob(blob, `devbox-export-${Date.now()}.devbox`)
      toast.add({ title: 'Export successful', color: 'success' })
      return true
    } catch (e) {
      toast.add({ title: 'Export failed', description: String(e), color: 'error' })
      return false
    } finally {
      isExporting.value = false
    }
  }

  async function exportAsJson(projectIds: string[]): Promise<boolean> {
    isExporting.value = true
    try {
      const json = await tauri.exportJson(projectIds)
      const blob = new Blob([json], { type: 'application/json' })
      downloadBlob(blob, `devbox-export-${Date.now()}.json`)
      toast.add({ title: 'Export successful', color: 'success' })
      return true
    } catch (e) {
      toast.add({ title: 'Export failed', description: String(e), color: 'error' })
      return false
    } finally {
      isExporting.value = false
    }
  }

  async function exportAsYaml(projectIds: string[]): Promise<boolean> {
    isExporting.value = true
    try {
      const json = await tauri.exportJson(projectIds)
      const yaml = jsonToYaml(JSON.parse(json))
      const blob = new Blob([yaml], { type: 'text/yaml' })
      downloadBlob(blob, `devbox-export-${Date.now()}.yaml`)
      toast.add({ title: 'Export successful', color: 'success' })
      return true
    } catch (e) {
      toast.add({ title: 'Export failed', description: String(e), color: 'error' })
      return false
    } finally {
      isExporting.value = false
    }
  }

  async function exportAsEnv(projectIds: string[]): Promise<boolean> {
    isExporting.value = true
    try {
      const json = await tauri.exportJson(projectIds)
      const data = JSON.parse(json) as Array<{ name: string; environments: Array<{ name: string; connections: Array<{ name: string; connection_type: string; config: Record<string, unknown> }> }> }>
      const lines: string[] = []
      for (const project of data) {
        for (const env of project.environments ?? []) {
          lines.push(`# Project: ${project.name} / Environment: ${env.name}`)
          for (const conn of env.connections ?? []) {
            const prefix = conn.name.toUpperCase().replace(/[^A-Z0-9]/g, '_')
            lines.push(`${prefix}_TYPE=${conn.connection_type}`)
            for (const [k, v] of Object.entries(conn.config ?? {})) {
              if (v !== null && v !== undefined) {
                lines.push(`${prefix}_${k.toUpperCase()}=${v}`)
              }
            }
          }
          lines.push('')
        }
      }
      const blob = new Blob([lines.join('\n')], { type: 'text/plain' })
      downloadBlob(blob, `devbox-export-${Date.now()}.env`)
      toast.add({ title: 'Export successful', color: 'success' })
      return true
    } catch (e) {
      toast.add({ title: 'Export failed', description: String(e), color: 'error' })
      return false
    } finally {
      isExporting.value = false
    }
  }

  function jsonToYaml(value: unknown, indent = 0): string {
    const pad = '  '.repeat(indent)
    if (value === null || value === undefined) return 'null'
    if (typeof value === 'boolean' || typeof value === 'number') return String(value)
    if (typeof value === 'string') {
      if (value.includes('\n') || value.includes(':') || value.includes('#') || value.includes("'") || value === '') {
        return `"${value.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\n/g, '\\n')}"`
      }
      return value
    }
    if (Array.isArray(value)) {
      if (value.length === 0) return '[]'
      return value.map(item => `\n${pad}- ${jsonToYaml(item, indent + 1)}`).join('')
    }
    if (typeof value === 'object') {
      const entries = Object.entries(value as Record<string, unknown>)
      if (entries.length === 0) return '{}'
      return entries.map(([k, v]) => {
        if (typeof v === 'object' && v !== null) {
          return `\n${pad}${k}:${jsonToYaml(v, indent + 1)}`
        }
        return `\n${pad}${k}: ${jsonToYaml(v, indent)}`
      }).join('')
    }
    return String(value)
  }

  async function importFromDevbox(file: File, password?: string): Promise<ImportResult | null> {
    isImporting.value = true
    try {
      const buffer = await file.arrayBuffer()
      const data = Array.from(new Uint8Array(buffer))
      const result = await tauri.importProjects(data, password)
      toast.add({
        title: 'Import complete',
        description: `${result.imported} connections imported`,
        color: 'success',
      })
      return result
    } catch (e) {
      toast.add({ title: 'Import failed', description: String(e), color: 'error' })
      return null
    } finally {
      isImporting.value = false
    }
  }

  async function importFromJson(file: File): Promise<ImportResult | null> {
    isImporting.value = true
    try {
      const text = await file.text()
      const result = await tauri.importJson(text)
      toast.add({
        title: 'Import complete',
        description: `${result.imported} connections imported`,
        color: 'success',
      })
      return result
    } catch (e) {
      toast.add({ title: 'Import failed', description: String(e), color: 'error' })
      return null
    } finally {
      isImporting.value = false
    }
  }

  function downloadBlob(blob: Blob, filename: string) {
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = filename
    a.click()
    URL.revokeObjectURL(url)
  }

  return {
    showExportDialog,
    showImportDialog,
    isExporting,
    isImporting,
    exportAsDevbox,
    exportAsJson,
    exportAsYaml,
    exportAsEnv,
    importFromDevbox,
    importFromJson,
  }
}
