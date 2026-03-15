<script setup lang="ts">
import type { ConnectionStatus } from '~/types/connection'

const props = defineProps<{
  status: ConnectionStatus
  latency?: number | null
  compact?: boolean
}>()

const { formatLatency } = useConnectionUtils()

const icon = computed(() => {
  switch (props.status) {
    case 'connected': return 'i-lucide-circle-check'
    case 'error': return 'i-lucide-circle-x'
    case 'testing': return 'i-lucide-loader-circle'
    default: return 'i-lucide-circle'
  }
})

const colorClass = computed(() => {
  switch (props.status) {
    case 'connected': return 'text-green-500'
    case 'error': return 'text-red-500'
    case 'testing': return 'text-amber-500 animate-spin'
    default: return 'text-[var(--ui-text-dimmed)]'
  }
})

const label = computed(() => {
  if (props.compact) {
    if (props.status === 'connected' && props.latency != null) return formatLatency(props.latency)
    return ''
  }
  switch (props.status) {
    case 'connected': return props.latency != null ? `Connected · ${formatLatency(props.latency)}` : 'Connected'
    case 'error': return 'Error'
    case 'testing': return 'Testing...'
    default: return 'Disconnected'
  }
})

const tooltipText = computed(() => {
  switch (props.status) {
    case 'connected': return props.latency != null ? `Connected · ${formatLatency(props.latency)}` : 'Connected'
    case 'error': return 'Connection error — use Test to retry'
    case 'testing': return 'Testing connection...'
    default: return 'Not connected'
  }
})
</script>

<template>
  <UTooltip :text="tooltipText">
    <div class="flex items-center gap-1 shrink-0">
      <UIcon :name="icon" :class="['size-3.5', colorClass]" />
      <span v-if="label" class="text-xs text-[var(--ui-text-muted)]">{{ label }}</span>
    </div>
  </UTooltip>
</template>
