<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import { detectPasteContent, PasteContentType } from '~/utils/clipboard'

const props = defineProps<{ open: boolean }>()
const emit = defineEmits<{ 'update:open': [value: boolean] }>()

const { projects } = useProject()
const router = useRouter()

async function pasteConnectionString() {
  close()
  try {
    const text = await navigator.clipboard.readText()
    if (!text) return
    const result = detectPasteContent(text)
    if (result.type === PasteContentType.ConnectionUri) {
      router.push('/?new-conn=1&uri=' + encodeURIComponent(text))
    } else if (result.type === PasteContentType.EnvContent) {
      useScanner().openScanDialog()
    } else {
      router.push('/?new-conn=1')
    }
  } catch {
    router.push('/?new-conn=1')
  }
}

const query = ref('')

interface PaletteItem {
  id: string
  label: string
  description?: string
  icon: string
  shortcut?: string
  action: () => void
}

const actions: PaletteItem[] = [
  {
    id: 'new-project',
    label: 'New Project',
    icon: 'i-lucide-folder-plus',
    shortcut: '⌘⇧N',
    action: () => { router.push('/?new=1'); close() },
  },
  {
    id: 'new-connection',
    label: 'New Connection',
    icon: 'i-lucide-plus-circle',
    shortcut: '⌘N',
    action: () => { router.push('/?new-conn=1'); close() },
  },
  {
    id: 'paste-connection',
    label: 'Paste Connection String',
    description: 'Read connection URI or .env from clipboard',
    icon: 'i-lucide-clipboard',
    action: pasteConnectionString,
  },
  {
    id: 'scan',
    label: 'Scan Directory',
    icon: 'i-lucide-folder-search',
    shortcut: '⌘⇧S',
    action: () => { useScanner().openScanDialog(); close() },
  },
  {
    id: 'import',
    label: 'Import...',
    icon: 'i-lucide-download',
    shortcut: '⌘⇧I',
    action: () => { useImportExport().showImportDialog.value = true; close() },
  },
  {
    id: 'export',
    label: 'Export...',
    icon: 'i-lucide-upload',
    shortcut: '⌘⇧E',
    action: () => { useImportExport().showExportDialog.value = true; close() },
  },
  {
    id: 'settings',
    label: 'Settings',
    icon: 'i-lucide-settings',
    shortcut: '⌘,',
    action: () => { router.push('/settings'); close() },
  },
]

const projectItems = computed<PaletteItem[]>(() =>
  projects.value.map(p => ({
    id: p.id,
    label: p.name,
    description: p.directory ?? undefined,
    icon: 'i-lucide-folder',
    action: () => { router.push(`/project/${p.id}`); close() },
  })),
)

const filteredResults = computed<PaletteItem[]>(() => {
  const q = query.value.toLowerCase().trim()
  if (!q) return [...projectItems.value.slice(0, 5), ...actions]
  const all = [...projectItems.value, ...actions]
  return all.filter(item =>
    item.label.toLowerCase().includes(q) ||
    item.description?.toLowerCase().includes(q),
  )
})

const selectedIndex = ref(0)

watch(() => props.open, (v) => {
  if (v) {
    query.value = ''
    selectedIndex.value = 0
  }
})

watch(filteredResults, () => {
  selectedIndex.value = 0
})

function close() {
  emit('update:open', false)
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'ArrowDown') {
    e.preventDefault()
    selectedIndex.value = Math.min(selectedIndex.value + 1, filteredResults.value.length - 1)
  } else if (e.key === 'ArrowUp') {
    e.preventDefault()
    selectedIndex.value = Math.max(selectedIndex.value - 1, 0)
  } else if (e.key === 'Enter') {
    e.preventDefault()
    filteredResults.value[selectedIndex.value]?.action()
  } else if (e.key === 'Escape') {
    close()
  }
}
</script>

<template>
  <UModal :open="open" @update:open="emit('update:open', $event)" :ui="{ width: 'sm:max-w-lg' }">
    <template #content>
      <div @keydown="onKeydown">
        <div class="flex items-center gap-2 px-3 py-2 border-b border-[var(--ui-border)]">
          <UIcon name="i-lucide-search" class="size-4 text-[var(--ui-text-muted)] shrink-0" />
          <input
            v-model="query"
            autofocus
            placeholder="Search projects, connections, actions..."
            class="flex-1 bg-transparent text-sm outline-none text-[var(--ui-text)] placeholder-[var(--ui-text-muted)]"
          />
          <kbd class="text-[10px] text-[var(--ui-text-muted)] border border-[var(--ui-border)] rounded px-1">Esc</kbd>
        </div>

        <div class="max-h-80 overflow-y-auto py-1">
          <template v-if="filteredResults.length">
            <button
              v-for="(item, idx) in filteredResults"
              :key="item.id"
              :class="[
                'w-full flex items-center gap-3 px-3 py-2 text-sm transition-colors',
                idx === selectedIndex
                  ? 'bg-[var(--ui-bg-accented)] text-[var(--ui-text-highlighted)]'
                  : 'text-[var(--ui-text)] hover:bg-[var(--ui-bg-accented)]',
              ]"
              @click="item.action"
              @mouseover="selectedIndex = idx"
            >
              <UIcon :name="item.icon" class="size-4 shrink-0 text-[var(--ui-text-muted)]" />
              <div class="flex-1 text-left min-w-0">
                <div class="truncate">{{ item.label }}</div>
                <div v-if="item.description" class="text-xs text-[var(--ui-text-muted)] truncate">{{ item.description }}</div>
              </div>
              <kbd v-if="item.shortcut" class="text-[10px] text-[var(--ui-text-muted)] border border-[var(--ui-border)] rounded px-1 shrink-0">
                {{ item.shortcut }}
              </kbd>
            </button>
          </template>
          <div v-else class="px-3 py-6 text-center text-sm text-[var(--ui-text-muted)]">
            No results for "{{ query }}"
          </div>
        </div>
      </div>
    </template>
  </UModal>
</template>
