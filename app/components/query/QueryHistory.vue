<script setup lang="ts">
import type { QueryHistory } from '~/types/query'

const props = defineProps<{
  history: QueryHistory[]
  connectionId: string
}>()

const emit = defineEmits<{
  rerun: [query: string]
}>()

const { formatRelativeTime } = useUtils()

function statusColor(status: string) {
  return status === 'success' ? 'text-green-500' : 'text-red-500'
}

function statusIcon(status: string) {
  return status === 'success' ? 'i-lucide-check-circle' : 'i-lucide-x-circle'
}
</script>

<template>
  <div class="flex flex-col h-full overflow-hidden">
    <div class="px-3 py-1.5 border-b border-[var(--ui-border)] bg-[var(--ui-bg-elevated)] shrink-0">
      <span class="text-xs font-medium text-[var(--ui-text-muted)]">History</span>
    </div>

    <div class="flex-1 overflow-y-auto">
      <div v-if="!history.length" class="py-8 text-center">
        <UIcon name="i-lucide-history" class="size-6 text-[var(--ui-text-dimmed)] mx-auto mb-2" />
        <p class="text-xs text-[var(--ui-text-muted)]">No query history yet</p>
      </div>

      <div
        v-for="entry in history"
        :key="entry.id"
        class="group px-3 py-2 border-b border-[var(--ui-border)] last:border-0 hover:bg-[var(--ui-bg-accented)] cursor-pointer"
        @click="emit('rerun', entry.query_text)"
      >
        <div class="flex items-start gap-2">
          <UIcon :name="statusIcon(entry.status)" :class="['size-3.5 mt-0.5 shrink-0', statusColor(entry.status)]" />
          <div class="flex-1 min-w-0">
            <p class="text-xs font-mono text-[var(--ui-text)] truncate">{{ entry.query_text }}</p>
            <div class="flex items-center gap-2 mt-0.5">
              <span class="text-[10px] text-[var(--ui-text-muted)]">{{ formatRelativeTime(entry.executed_at) }}</span>
              <span v-if="entry.duration_ms" class="text-[10px] text-[var(--ui-text-muted)]">{{ entry.duration_ms }}ms</span>
              <span v-if="entry.row_count != null" class="text-[10px] text-[var(--ui-text-muted)]">{{ entry.row_count }} rows</span>
            </div>
          </div>
          <UButton
            icon="i-lucide-play"
            size="xs"
            variant="ghost"
            color="neutral"
            class="opacity-0 group-hover:opacity-100 shrink-0"
            @click.stop="emit('rerun', entry.query_text)"
          />
        </div>
      </div>
    </div>
  </div>
</template>
