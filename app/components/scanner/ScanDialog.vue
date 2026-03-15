<script setup lang="ts">
import { ref } from 'vue'

const { scanResult, isScanning, showScanDialog, scanDirectory, closeScanDialog } = useScanner()
const { createConnection } = useConnection()
const { currentProject, currentEnvironmentId, environments, loadEnvironments } = useProject()
const toast = useToast()

const directoryPath = ref('')
const projectName = ref('')

async function onScan() {
  if (!directoryPath.value.trim()) return
  await scanDirectory(directoryPath.value.trim())
  if (currentProject.value) {
    projectName.value = currentProject.value.name
  }
}

async function onImportSelected() {
  if (!scanResult.value) return
  if (!currentProject.value) {
    toast.add({ title: 'No project selected', description: 'Please select or create a project first', color: 'warning' })
    return
  }

  const { createEnvironment } = useProject()
  let imported = 0

  for (const env of scanResult.value.environments) {
    const selectedConns = env.connections.filter(c => (c as { selected?: boolean }).selected !== false)
    if (!selectedConns.length) continue

    // Find or create environment
    const projectId = currentProject.value.id
    await loadEnvironments(projectId)
    let envId = environments.value[projectId]?.find(e => e.name === env.name)?.id
    if (!envId) {
      const newEnv = await createEnvironment({ projectId, name: env.name })
      if (newEnv) envId = newEnv.id
    }
    if (!envId) continue

    for (const conn of selectedConns) {
      const created = await createConnection({
        environmentId: envId,
        name: conn.name,
        connectionType: conn.connection_type,
        config: conn.config,
      })
      if (created) imported++
    }
  }

  toast.add({ title: 'Import complete', description: `${imported} connections imported`, color: 'success' })
  closeScanDialog()
}

function toggleAll(selected: boolean) {
  if (!scanResult.value) return
  for (const env of scanResult.value.environments) {
    for (const conn of env.connections) {
      ;(conn as { selected: boolean }).selected = selected
    }
  }
}
</script>

<template>
  <UModal :open="showScanDialog" @update:open="showScanDialog = $event" :ui="{ width: 'sm:max-w-2xl' }">
    <template #content>
      <div class="p-4 space-y-4">
        <h2 class="text-base font-semibold text-[var(--ui-text-highlighted)]">Scan Directory</h2>

        <!-- Directory input -->
        <div class="flex gap-2">
          <UInput
            v-model="directoryPath"
            placeholder="/path/to/your/project"
            icon="i-lucide-folder"
            class="flex-1"
            @keydown.enter="onScan"
          />
          <UButton :loading="isScanning" icon="i-lucide-search" @click="onScan">
            Scan
          </UButton>
        </div>

        <!-- Results -->
        <div v-if="scanResult" class="space-y-3">
          <div class="flex items-center justify-between">
            <p class="text-sm text-[var(--ui-text-muted)]">
              Found {{ scanResult.environments.length }} environments, {{ scanResult.total_connections }} connections
            </p>
            <div class="flex gap-2">
              <UButton size="xs" variant="ghost" color="neutral" @click="toggleAll(true)">Select all</UButton>
              <UButton size="xs" variant="ghost" color="neutral" @click="toggleAll(false)">Deselect all</UButton>
            </div>
          </div>

          <ScannerDetectedConnections :scan-result="scanResult" />

          <!-- Project name -->
          <UFormField label="Import into project">
            <UInput v-model="projectName" :placeholder="currentProject?.name ?? 'Select project first'" disabled />
          </UFormField>
        </div>

        <!-- Empty scan state -->
        <div v-else-if="!isScanning" class="py-8 text-center">
          <UIcon name="i-lucide-folder-search" class="size-10 text-[var(--ui-text-dimmed)] mx-auto mb-3" />
          <p class="text-sm text-[var(--ui-text-muted)]">Enter a directory path and click Scan</p>
          <p class="text-xs text-[var(--ui-text-dimmed)] mt-1">Detects .env files, docker-compose.yml, and more</p>
        </div>

        <div class="flex justify-end gap-2">
          <UButton variant="ghost" color="neutral" @click="closeScanDialog">Cancel</UButton>
          <UButton v-if="scanResult" @click="onImportSelected">Import Selected</UButton>
        </div>
      </div>
    </template>
  </UModal>
</template>
