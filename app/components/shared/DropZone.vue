<script setup lang="ts">
import { ref } from 'vue'

const isDragging = ref(false)
const { scanDirectory, scanFile, openScanDialog } = useScanner()
const { importFromDevbox, importFromJson } = useImportExport()
const toast = useToast()

const showPasswordModal = ref(false)
const passwordInput = ref('')
const pendingDevboxFile = ref<File | null>(null)

let dragCounter = 0

function onDragEnter(e: DragEvent) {
  e.preventDefault()
  dragCounter++
  isDragging.value = true
}

function onDragLeave() {
  dragCounter--
  if (dragCounter <= 0) {
    dragCounter = 0
    isDragging.value = false
  }
}

function onDragOver(e: DragEvent) {
  e.preventDefault()
}

async function onDrop(e: DragEvent) {
  e.preventDefault()
  isDragging.value = false
  dragCounter = 0

  const items = e.dataTransfer?.items
  if (!items) return

  for (const item of Array.from(items)) {
    if (item.kind === 'file') {
      const file = item.getAsFile()
      if (!file) continue

      if (file.name.endsWith('.devbox')) {
        pendingDevboxFile.value = file
        passwordInput.value = ''
        showPasswordModal.value = true
        return
      }

      if (file.name.endsWith('.json')) {
        await importFromJson(file)
        return
      }

      if (file.name.startsWith('.env') || file.name.includes('.env.')) {
        // In Tauri context, File objects expose the full path via .path
        const filePath = (file as File & { path?: string }).path
        if (!filePath) {
          toast.add({ title: 'Cannot read file path', description: 'Use the Scan button to select files manually.', color: 'warning' })
          openScanDialog()
          return
        }
        await scanFile(filePath)
        openScanDialog()
        return
      }

      toast.add({ title: 'Unknown file type', description: `Cannot import ${file.name}`, color: 'warning' })
    }
  }
}

onMounted(() => {
  document.addEventListener('dragenter', onDragEnter)
  document.addEventListener('dragleave', onDragLeave)
  document.addEventListener('dragover', onDragOver)
  document.addEventListener('drop', onDrop)
})

onUnmounted(() => {
  document.removeEventListener('dragenter', onDragEnter)
  document.removeEventListener('dragleave', onDragLeave)
  document.removeEventListener('dragover', onDragOver)
  document.removeEventListener('drop', onDrop)
})

async function onImportDevbox() {
  if (!pendingDevboxFile.value) return
  await importFromDevbox(pendingDevboxFile.value, passwordInput.value || undefined)
  showPasswordModal.value = false
  pendingDevboxFile.value = null
  passwordInput.value = ''
}
</script>

<template>
  <!-- Password prompt modal for encrypted .devbox imports -->
  <UModal v-model:open="showPasswordModal">
    <template #content>
      <div class="p-4 space-y-4">
        <h3 class="font-semibold text-[var(--ui-text-highlighted)]">Encrypted DevBox File</h3>
        <p class="text-sm text-[var(--ui-text-muted)]">
          Enter the decryption password for <span class="font-mono">{{ pendingDevboxFile?.name }}</span>.
          Leave blank if the file is not password-protected.
        </p>
        <UFormField label="Decryption password">
          <SharedSecretField v-model="passwordInput" placeholder="••••••••" :copyable="false" @keydown.enter="onImportDevbox" />
        </UFormField>
        <div class="flex justify-end gap-2">
          <UButton variant="ghost" color="neutral" @click="showPasswordModal = false">Cancel</UButton>
          <UButton @click="onImportDevbox">Import</UButton>
        </div>
      </div>
    </template>
  </UModal>

  <Transition name="fade">
    <div
      v-if="isDragging"
      class="fixed inset-0 z-50 bg-[var(--ui-bg)]/80 backdrop-blur-sm flex items-center justify-center pointer-events-none"
    >
      <div class="border-2 border-dashed border-[var(--ui-primary)] rounded-2xl p-12 text-center">
        <UIcon name="i-lucide-upload-cloud" class="size-12 text-[var(--ui-primary)] mx-auto mb-3" />
        <p class="text-lg font-semibold text-[var(--ui-text-highlighted)]">Drop to import</p>
        <p class="text-sm text-[var(--ui-text-muted)] mt-1">.devbox, .json, .env, or directory</p>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.15s;
}
.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
