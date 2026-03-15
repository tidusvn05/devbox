<script setup lang="ts">
import type { Project, Environment } from '~/types/project'

const props = defineProps<{
  project: Project
  environments?: Environment[]
  connectionCount?: number
}>()

const emit = defineEmits<{
  open: [project: Project]
  delete: [project: Project]
  edit: [project: Project]
}>()

const { formatRelativeTime } = useUtils()
const { showScanDialog } = useScanner()
const { showExportDialog } = useImportExport()

const contextMenuItems = [
  [
    { label: 'Open', icon: 'i-lucide-arrow-right', onSelect: () => emit('open', props.project) },
    { label: 'Edit', icon: 'i-lucide-pencil', onSelect: () => emit('edit', props.project) },
  ],
  [
    { label: 'Scan Directory', icon: 'i-lucide-folder-search', onSelect: () => { showScanDialog.value = true } },
    { label: 'Export Project', icon: 'i-lucide-upload', onSelect: () => { showExportDialog.value = true } },
  ],
  [
    {
      label: 'Delete Project',
      icon: 'i-lucide-trash-2',
      color: 'error' as const,
      onSelect: () => emit('delete', props.project),
    },
  ],
]

const totalConnections = computed(() => props.connectionCount ?? 0)
</script>

<template>
  <UDropdownMenu :items="contextMenuItems" :content="{ align: 'start' }">
    <template #default>
      <div
        class="group relative bg-[var(--ui-bg-elevated)] border border-[var(--ui-border)] rounded-xl p-4 cursor-pointer hover:border-[var(--ui-border-accented)] hover:shadow-md transition-all"
        @click="emit('open', project)"
        @contextmenu.prevent
      >
        <!-- Color bar -->
        <div class="absolute top-0 left-0 right-0 h-1 rounded-t-xl" :style="{ backgroundColor: project.color }" />

        <div class="flex items-start justify-between gap-2 mt-1">
          <div class="flex-1 min-w-0">
            <h3 class="font-semibold text-sm text-[var(--ui-text-highlighted)] truncate">{{ project.name }}</h3>
            <p v-if="project.description" class="text-xs text-[var(--ui-text-muted)] truncate mt-0.5">
              {{ project.description }}
            </p>
            <p v-if="project.directory" class="text-xs text-[var(--ui-text-dimmed)] truncate mt-0.5 font-mono">
              {{ project.directory }}
            </p>
          </div>

          <UBadge
            :label="String(totalConnections)"
            color="neutral"
            variant="soft"
            size="xs"
          />
        </div>

        <!-- Environments -->
        <div v-if="environments?.length" class="flex flex-wrap gap-1 mt-3">
          <span
            v-for="env in environments.slice(0, 4)"
            :key="env.id"
            class="inline-flex items-center gap-1 text-[10px] px-1.5 py-0.5 rounded font-medium"
            :style="{
              backgroundColor: (env.color ?? '#6366f1') + '22',
              color: env.color ?? '#6366f1',
            }"
          >
            {{ env.name }}
          </span>
          <span
            v-if="environments.length > 4"
            class="text-[10px] text-[var(--ui-text-muted)] px-1.5 py-0.5"
          >+{{ environments.length - 4 }}</span>
        </div>

        <!-- Footer -->
        <div class="flex items-center justify-between mt-3 pt-3 border-t border-[var(--ui-border)]">
          <span class="text-[11px] text-[var(--ui-text-muted)]">
            {{ project.last_accessed_at ? `Accessed ${formatRelativeTime(project.last_accessed_at)}` : 'Never accessed' }}
          </span>
          <UIcon
            name="i-lucide-arrow-right"
            class="size-3.5 text-[var(--ui-text-dimmed)] opacity-0 group-hover:opacity-100 transition-opacity"
          />
        </div>
      </div>
    </template>
  </UDropdownMenu>
</template>
