<script setup lang="ts">
import type { Connection } from '~/types/connection'

const props = defineProps<{
  connection: Connection
  selected?: boolean
  isProduction?: boolean
}>()

const emit = defineEmits<{
  select: [connection: Connection]
  test: [connection: Connection]
  delete: [connection: Connection]
  edit: [connection: Connection]
  clone: [connection: Connection]
  openQuery: [connection: Connection]
  openTerminal: [connection: Connection]
  copyUri: [connection: Connection]
}>()

const { getStatus, getLatency } = useConnection()
const { getConnectionIcon, getConnectionColor, getConnectionDisplayName, formatLatency } = useConnectionUtils()

const status = computed(() => getStatus(props.connection.id))
const latency = computed(() => getLatency(props.connection.id))

const statusColor = computed(() => {
  switch (status.value) {
    case 'connected': return 'text-green-500'
    case 'error': return 'text-red-500'
    case 'testing': return 'text-amber-500'
    default: return 'text-[var(--ui-text-dimmed)]'
  }
})

const statusLabel = computed(() => {
  switch (status.value) {
    case 'connected': return latency.value ? `Connected · ${formatLatency(latency.value)}` : 'Connected'
    case 'error': return 'Error'
    case 'testing': return 'Testing...'
    default: return 'Disconnected'
  }
})

const contextMenu = [
  [
    { label: 'Test Connection', icon: 'i-lucide-zap', onSelect: () => emit('test', props.connection) },
    { label: 'Open Query Editor', icon: 'i-lucide-terminal-square', onSelect: () => emit('openQuery', props.connection) },
    { label: 'Open Terminal', icon: 'i-lucide-terminal', onSelect: () => emit('openTerminal', props.connection) },
  ],
  [
    { label: 'Copy Connection URI', icon: 'i-lucide-copy', onSelect: () => emit('copyUri', props.connection) },
    { label: 'Edit', icon: 'i-lucide-pencil', onSelect: () => emit('edit', props.connection) },
    { label: 'Clone to...', icon: 'i-lucide-copy-plus', onSelect: () => emit('clone', props.connection) },
  ],
  [
    {
      label: 'Delete',
      icon: 'i-lucide-trash-2',
      color: 'error' as const,
      onSelect: () => emit('delete', props.connection),
    },
  ],
]
</script>

<template>
  <UDropdownMenu :items="contextMenu" :content="{ align: 'start' }">
    <template #default>
      <div
        :class="[
          'group flex items-center gap-3 px-3 py-2.5 cursor-pointer transition-colors border-b border-[var(--ui-border)] last:border-0',
          selected
            ? 'bg-[var(--ui-bg-accented)]'
            : 'hover:bg-[var(--ui-bg-accented)]',
          isProduction ? 'border-l-2 border-l-red-500' : '',
        ]"
        @click="emit('select', connection)"
        @contextmenu.prevent
      >
        <!-- Type icon -->
        <div
          class="size-8 rounded-lg flex items-center justify-center shrink-0"
          :style="{ backgroundColor: getConnectionColor(connection.connection_type) + '22' }"
        >
          <UIcon
            :name="getConnectionIcon(connection.connection_type)"
            class="size-4"
            :style="{ color: getConnectionColor(connection.connection_type) }"
          />
        </div>

        <!-- Info -->
        <div class="flex-1 min-w-0">
          <div class="flex items-center gap-1.5">
            <span class="text-sm font-medium text-[var(--ui-text-highlighted)] truncate">
              {{ connection.name }}
            </span>
            <UTooltip v-if="isProduction" text="Production environment — be careful">
              <UIcon name="i-lucide-shield" class="size-3 text-red-500 shrink-0" />
            </UTooltip>
            <UTooltip v-if="connection.tunnel_config" :text="`SSH tunnel via ${connection.tunnel_config.host}`">
              <UIcon name="i-lucide-network" class="size-3 text-[var(--ui-text-muted)] shrink-0" />
            </UTooltip>
            <UTooltip v-if="connection.read_only" text="Read-only — write queries are blocked">
              <UIcon name="i-lucide-lock" class="size-3 text-amber-500 shrink-0" />
            </UTooltip>
          </div>
          <div class="text-xs text-[var(--ui-text-muted)] truncate">
            {{ (connection.config as Record<string, string>).host ?? getConnectionDisplayName(connection.connection_type) }}
            <template v-if="(connection.config as Record<string, string>).port">
              :{{ (connection.config as Record<string, string>).port }}
            </template>
          </div>
        </div>

        <!-- Status -->
        <ConnectionConnectionStatus :status="status" :latency="latency" compact />
      </div>
    </template>
  </UDropdownMenu>
</template>
