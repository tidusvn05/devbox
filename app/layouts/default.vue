<script setup lang="ts">
import { onMounted } from 'vue'

const { loadProjects } = useProject()
const { loadSettings } = useSettings()
const { setupGlobalShortcuts } = useKeyboard()
const { showExportDialog, showImportDialog } = useImportExport()
const { showScanDialog } = useScanner()

const router = useRouter()

// Command palette state
const commandPaletteOpen = ref(false)

onMounted(async () => {
  await Promise.all([loadProjects(), loadSettings()])
  setupGlobalShortcuts()
})

// Global shortcuts
useShortcut({ key: 'k', meta: true, handler: () => { commandPaletteOpen.value = true } })
useShortcut({ key: ',', meta: true, handler: () => router.push('/settings') })
useShortcut({ key: 'n', meta: true, handler: () => router.push('/?new-conn=1') })
useShortcut({ key: 'n', meta: true, shift: true, handler: () => router.push('/?new=1') })
useShortcut({ key: 's', meta: true, shift: true, handler: () => { showScanDialog.value = true } })
useShortcut({ key: 'i', meta: true, shift: true, handler: () => { showImportDialog.value = true } })
useShortcut({ key: 'e', meta: true, shift: true, handler: () => { showExportDialog.value = true } })
</script>

<template>
  <div class="h-screen flex flex-col bg-[var(--ui-bg)] overflow-hidden">
    <div class="flex flex-1 overflow-hidden">
      <!-- Left Sidebar -->
      <LayoutSidebar />

      <!-- Main Content -->
      <main class="flex-1 flex flex-col overflow-hidden min-w-0">
        <slot />
      </main>
    </div>

    <!-- Status Bar -->
    <LayoutStatusBar />

    <!-- Global Overlays -->
    <SharedCommandPalette v-model:open="commandPaletteOpen" />
    <SharedDropZone />
    <ScannerScanDialog />
    <ImportExportExportDialog />
    <ImportExportImportDialog />
  </div>
</template>
