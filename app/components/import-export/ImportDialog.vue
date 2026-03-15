<script setup lang="ts">
import { ref } from 'vue'

const { showImportDialog, importFromDevbox, importFromJson, isImporting } = useImportExport()
const { loadProjects } = useProject()

const dragOver = ref(false)
const selectedFile = ref<File | null>(null)
const password = ref('')
const fileInput = ref<HTMLInputElement | null>(null)

function onDrop(e: DragEvent) {
  e.preventDefault()
  dragOver.value = false
  const file = e.dataTransfer?.files[0]
  if (file) selectedFile.value = file
}

function onFileChange(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0]
  if (file) selectedFile.value = file
}

function isDevboxFile(file: File | null): boolean {
  return !!file?.name.endsWith('.devbox')
}

async function onImport() {
  if (!selectedFile.value) return

  const file = selectedFile.value

  if (file.name.endsWith('.devbox')) {
    await importFromDevbox(file, password.value || undefined)
  } else if (file.name.endsWith('.json')) {
    await importFromJson(file)
  } else {
    return
  }

  await loadProjects()
  showImportDialog.value = false
  selectedFile.value = null
  password.value = ''
}

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}
</script>

<template>
  <UModal :open="showImportDialog" @update:open="showImportDialog = $event" :ui="{ width: 'sm:max-w-md' }">
    <template #content>
      <div class="p-4 space-y-4">
        <h2 class="text-base font-semibold text-[var(--ui-text-highlighted)]">Import Configuration</h2>

        <!-- Drop zone -->
        <div
          :class="[
            'border-2 border-dashed rounded-xl p-8 text-center transition-colors cursor-pointer',
            dragOver
              ? 'border-[var(--ui-primary)] bg-[var(--ui-primary)]/5'
              : selectedFile
                ? 'border-green-500 bg-green-500/5'
                : 'border-[var(--ui-border)] hover:border-[var(--ui-border-accented)]',
          ]"
          @dragover.prevent="dragOver = true"
          @dragleave="dragOver = false"
          @drop="onDrop"
          @click="fileInput?.click()"
        >
          <template v-if="selectedFile">
            <UIcon name="i-lucide-file-check" class="size-8 text-green-500 mx-auto mb-2" />
            <p class="text-sm font-medium text-[var(--ui-text-highlighted)]">{{ selectedFile.name }}</p>
            <p class="text-xs text-[var(--ui-text-muted)]">{{ formatSize(selectedFile.size) }}</p>
            <UButton
              size="xs"
              variant="ghost"
              color="neutral"
              class="mt-2"
              @click.stop="selectedFile = null"
            >
              Remove
            </UButton>
          </template>
          <template v-else>
            <UIcon name="i-lucide-upload-cloud" class="size-8 text-[var(--ui-text-dimmed)] mx-auto mb-2" />
            <p class="text-sm text-[var(--ui-text)]">Drop a file here or click to browse</p>
            <p class="text-xs text-[var(--ui-text-muted)] mt-1">.devbox, .json, .yaml, .env</p>
          </template>
        </div>

        <input
          ref="fileInput"
          type="file"
          accept=".devbox,.json,.yaml,.yml,.env"
          class="hidden"
          @change="onFileChange"
        />

        <!-- Password for .devbox files -->
        <UFormField
          v-if="isDevboxFile(selectedFile)"
          label="Decryption password"
          name="password"
        >
          <SharedSecretField v-model="password" placeholder="••••••••" :copyable="false" />
        </UFormField>

        <div class="flex justify-end gap-2">
          <UButton variant="ghost" color="neutral" @click="showImportDialog = false">Cancel</UButton>
          <UButton
            :loading="isImporting"
            :disabled="!selectedFile"
            icon="i-lucide-download"
            @click="onImport"
          >
            Import
          </UButton>
        </div>
      </div>
    </template>
  </UModal>
</template>
