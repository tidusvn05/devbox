<script setup lang="ts">
import { ref } from 'vue'
import type { ExportFormat } from '~/types/import-export'

const { showExportDialog, exportAsDevbox, exportAsJson, exportAsYaml, exportAsEnv, isExporting } = useImportExport()
const { projects } = useProject()

const format = ref<ExportFormat>('devbox')
const selectedProjectIds = ref<string[]>([])
const includeCredentials = ref(true)
const includeSshKeys = ref(false)
const includeSavedQueries = ref(true)
const password = ref('')
const confirmPassword = ref('')
const passwordError = ref('')

function toggleProject(id: string) {
  const idx = selectedProjectIds.value.indexOf(id)
  if (idx === -1) selectedProjectIds.value.push(id)
  else selectedProjectIds.value.splice(idx, 1)
}

function toggleAll() {
  if (selectedProjectIds.value.length === projects.value.length) {
    selectedProjectIds.value = []
  } else {
    selectedProjectIds.value = projects.value.map(p => p.id)
  }
}

async function onExport() {
  if (!selectedProjectIds.value.length) return

  if (format.value === 'devbox') {
    if (password.value !== confirmPassword.value) {
      passwordError.value = 'Passwords do not match'
      return
    }
    await exportAsDevbox(selectedProjectIds.value, includeCredentials.value, password.value)
  } else if (format.value === 'json') {
    await exportAsJson(selectedProjectIds.value)
  } else if (format.value === 'yaml') {
    await exportAsYaml(selectedProjectIds.value)
  } else if (format.value === 'env') {
    await exportAsEnv(selectedProjectIds.value)
  }

  showExportDialog.value = false
}

const formatOptions = [
  { value: 'devbox', label: 'DevBox Encrypted (.devbox)', description: 'Includes credentials (encrypted)' },
  { value: 'json', label: 'JSON (.json)', description: 'No credentials' },
  { value: 'yaml', label: 'YAML (.yaml)', description: 'No credentials' },
  { value: 'env', label: 'Env files (.env)', description: 'Per environment' },
] as const
</script>

<template>
  <UModal :open="showExportDialog" @update:open="showExportDialog = $event" :ui="{ width: 'sm:max-w-lg' }">
    <template #content>
      <div class="p-4 space-y-4">
        <h2 class="text-base font-semibold text-[var(--ui-text-highlighted)]">Export Configuration</h2>

        <!-- Format -->
        <UFormField label="Format">
          <div class="space-y-2">
            <label
              v-for="opt in formatOptions"
              :key="opt.value"
              class="flex items-start gap-2.5 p-2 rounded-lg border cursor-pointer transition-colors"
              :class="format === opt.value ? 'border-[var(--ui-primary)] bg-[var(--ui-primary)]/5' : 'border-[var(--ui-border)] hover:border-[var(--ui-border-accented)]'"
            >
              <input type="radio" :value="opt.value" v-model="format" class="mt-0.5" />
              <div>
                <p class="text-sm font-medium text-[var(--ui-text)]">{{ opt.label }}</p>
                <p class="text-xs text-[var(--ui-text-muted)]">{{ opt.description }}</p>
              </div>
            </label>
          </div>
        </UFormField>

        <!-- Project selection -->
        <UFormField label="Select projects">
          <div class="border border-[var(--ui-border)] rounded-lg overflow-hidden">
            <label class="flex items-center gap-2 px-3 py-2 bg-[var(--ui-bg-elevated)] cursor-pointer border-b border-[var(--ui-border)]">
              <UCheckbox
                :model-value="selectedProjectIds.length === projects.length"
                :indeterminate="selectedProjectIds.length > 0 && selectedProjectIds.length < projects.length"
                @update:model-value="toggleAll"
              />
              <span class="text-xs font-medium text-[var(--ui-text-muted)]">All projects</span>
            </label>
            <div class="max-h-48 overflow-y-auto divide-y divide-[var(--ui-border)]">
              <label
                v-for="project in projects"
                :key="project.id"
                class="flex items-center gap-2 px-3 py-2 cursor-pointer hover:bg-[var(--ui-bg-accented)]"
              >
                <UCheckbox
                  :model-value="selectedProjectIds.includes(project.id)"
                  @update:model-value="toggleProject(project.id)"
                />
                <span class="size-2 rounded-full" :style="{ backgroundColor: project.color }" />
                <span class="text-sm text-[var(--ui-text)]">{{ project.name }}</span>
              </label>
            </div>
          </div>
        </UFormField>

        <!-- Options -->
        <div class="space-y-2">
          <label class="flex items-center gap-2 text-sm cursor-pointer">
            <UCheckbox v-model="includeCredentials" :disabled="format !== 'devbox'" />
            <span :class="format !== 'devbox' ? 'text-[var(--ui-text-dimmed)]' : ''">Include credentials (encrypted only)</span>
          </label>
          <label class="flex items-center gap-2 text-sm cursor-pointer">
            <UCheckbox v-model="includeSshKeys" :disabled="format !== 'devbox'" />
            <span :class="format !== 'devbox' ? 'text-[var(--ui-text-dimmed)]' : ''">Include SSH keys</span>
          </label>
          <label class="flex items-center gap-2 text-sm cursor-pointer">
            <UCheckbox v-model="includeSavedQueries" />
            <span>Include saved queries</span>
          </label>
        </div>

        <!-- Password (devbox format only) -->
        <div v-if="format === 'devbox'" class="space-y-2">
          <UFormField label="Encryption password" name="password">
            <SharedSecretField v-model="password" placeholder="••••••••" :copyable="false" />
          </UFormField>
          <UFormField label="Confirm password" name="confirmPassword" :error="passwordError || undefined">
            <SharedSecretField v-model="confirmPassword" placeholder="••••••••" :copyable="false" />
          </UFormField>
        </div>

        <div class="flex justify-end gap-2">
          <UButton variant="ghost" color="neutral" @click="showExportDialog = false">Cancel</UButton>
          <UButton
            :loading="isExporting"
            :disabled="!selectedProjectIds.length"
            icon="i-lucide-upload"
            @click="onExport"
          >
            Export
          </UButton>
        </div>
      </div>
    </template>
  </UModal>
</template>
