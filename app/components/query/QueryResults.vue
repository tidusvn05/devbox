<script setup lang="ts">
import { ref, computed } from 'vue'
import type { QueryResult } from '~/types/query'

const props = defineProps<{
  result: QueryResult | null
  loading?: boolean
}>()

const toast = useToast()
const displayLimit = ref(100)

const displayRows = computed(() =>
  props.result ? props.result.rows.slice(0, displayLimit.value) : [],
)

function formatCell(value: unknown): string {
  if (value === null || value === undefined) return 'NULL'
  if (typeof value === 'object') return JSON.stringify(value)
  return String(value)
}

function isTruncated(value: unknown): boolean {
  const s = formatCell(value)
  return s.length > 100
}

function exportCsv() {
  if (!props.result) return
  const cols = props.result.columns.map(c => c.name).join(',')
  const rows = props.result.rows
    .map(row => row.map(cell => `"${String(cell ?? '').replace(/"/g, '""')}"`).join(','))
    .join('\n')
  const csv = `${cols}\n${rows}`
  downloadText(csv, 'query-results.csv', 'text/csv')
}

function exportJson() {
  if (!props.result) return
  const data = props.result.rows.map(row => {
    const obj: Record<string, unknown> = {}
    props.result!.columns.forEach((col, i) => { obj[col.name] = row[i] })
    return obj
  })
  downloadText(JSON.stringify(data, null, 2), 'query-results.json', 'application/json')
}

async function copyAll() {
  if (!props.result) return
  const cols = props.result.columns.map(c => c.name).join('\t')
  const rows = props.result.rows.map(row => row.map(c => String(c ?? '')).join('\t')).join('\n')
  await navigator.clipboard.writeText(`${cols}\n${rows}`)
  toast.add({ title: 'Copied to clipboard', color: 'success' })
}

function downloadText(content: string, filename: string, type: string) {
  const blob = new Blob([content], { type })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url; a.download = filename; a.click()
  URL.revokeObjectURL(url)
}
</script>

<template>
  <div class="flex flex-col h-full overflow-hidden">
    <!-- Header -->
    <div v-if="result || loading" class="flex items-center justify-between px-3 py-1.5 border-b border-[var(--ui-border)] bg-[var(--ui-bg-elevated)] shrink-0">
      <span class="text-xs text-[var(--ui-text-muted)]">
        <template v-if="loading">Running query...</template>
        <template v-else-if="result">
          {{ result.row_count.toLocaleString() }} rows · {{ result.duration_ms }}ms
        </template>
      </span>
      <div v-if="result && !loading" class="flex gap-1">
        <UButton size="xs" variant="ghost" color="neutral" icon="i-lucide-copy" @click="copyAll">Copy</UButton>
        <UButton size="xs" variant="ghost" color="neutral" icon="i-lucide-download" @click="exportCsv">CSV</UButton>
        <UButton size="xs" variant="ghost" color="neutral" icon="i-lucide-braces" @click="exportJson">JSON</UButton>
      </div>
    </div>

    <!-- Loading -->
    <div v-if="loading" class="flex-1 flex items-center justify-center">
      <div class="flex flex-col items-center gap-3">
        <UIcon name="i-lucide-loader-circle" class="size-6 animate-spin text-[var(--ui-primary)]" />
        <span class="text-sm text-[var(--ui-text-muted)]">Executing query...</span>
      </div>
    </div>

    <!-- Empty state -->
    <div v-else-if="!result" class="flex-1 flex items-center justify-center">
      <div class="text-center">
        <UIcon name="i-lucide-table-2" class="size-8 text-[var(--ui-text-dimmed)] mx-auto mb-2" />
        <p class="text-sm text-[var(--ui-text-muted)]">Run a query to see results</p>
      </div>
    </div>

    <!-- Results table -->
    <div v-else class="flex-1 overflow-auto">
      <table class="w-full text-xs border-collapse">
        <thead class="sticky top-0 bg-[var(--ui-bg-elevated)] z-10">
          <tr>
            <th
              v-for="col in result.columns"
              :key="col.name"
              class="px-3 py-1.5 text-left font-semibold text-[var(--ui-text-muted)] border-b border-[var(--ui-border)] whitespace-nowrap"
            >
              {{ col.name }}
              <span class="ml-1 text-[10px] opacity-50 font-normal">{{ col.data_type }}</span>
            </th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="(row, ri) in displayRows"
            :key="ri"
            class="hover:bg-[var(--ui-bg-accented)] border-b border-[var(--ui-border)] last:border-0"
          >
            <td
              v-for="(cell, ci) in row"
              :key="ci"
              :class="[
                'px-3 py-1.5 text-[var(--ui-text)] whitespace-nowrap max-w-xs truncate',
                cell === null ? 'text-[var(--ui-text-dimmed)] italic' : '',
              ]"
              :title="isTruncated(cell) ? formatCell(cell) : undefined"
            >
              {{ formatCell(cell) }}
            </td>
          </tr>
        </tbody>
      </table>

      <!-- Load more -->
      <div
        v-if="result.row_count > displayLimit"
        class="flex justify-center py-3 border-t border-[var(--ui-border)]"
      >
        <UButton size="xs" variant="outline" color="neutral" @click="displayLimit += 100">
          Show more ({{ result.row_count - displayLimit }} remaining)
        </UButton>
      </div>
    </div>
  </div>
</template>
