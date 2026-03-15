import { ref } from 'vue'
import type { ScanResult } from '~/types/scanner'

const scanResult = ref<ScanResult | null>(null)
const isScanning = ref(false)
const showScanDialog = ref(false)

export function useScanner() {
  const tauri = useTauri()
  const toast = useToast()

  async function scanDirectory(path: string): Promise<ScanResult | null> {
    isScanning.value = true
    scanResult.value = null
    try {
      const result = await tauri.scanDirectory(path)
      scanResult.value = result
      // Mark all connections as selected by default
      for (const env of result.environments) {
        for (const conn of env.connections) {
          ;(conn as typeof conn & { selected: boolean }).selected = true
        }
      }
      return result
    } catch (e) {
      toast.add({ title: 'Scan failed', description: String(e), color: 'error' })
      return null
    } finally {
      isScanning.value = false
    }
  }

  async function scanFile(path: string): Promise<ScanResult | null> {
    isScanning.value = true
    try {
      const result = await tauri.scanFile(path)
      scanResult.value = result
      return result
    } catch (e) {
      toast.add({ title: 'File scan failed', description: String(e), color: 'error' })
      return null
    } finally {
      isScanning.value = false
    }
  }

  async function parseUri(uri: string) {
    try {
      return await tauri.parseConnectionUri(uri)
    } catch {
      return null
    }
  }

  function openScanDialog() {
    showScanDialog.value = true
  }

  function closeScanDialog() {
    showScanDialog.value = false
    scanResult.value = null
  }

  function clearScanResult() {
    scanResult.value = null
  }

  return {
    scanResult,
    isScanning,
    showScanDialog,
    scanDirectory,
    scanFile,
    parseUri,
    openScanDialog,
    closeScanDialog,
    clearScanResult,
  }
}
