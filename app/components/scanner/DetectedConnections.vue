<script setup lang="ts">
import type { ScanResult, DetectedConnectionWithSelection } from '~/types/scanner'
import { getConnectionIcon, getConnectionDisplayName } from '~/utils/connections'

const props = defineProps<{
  scanResult: ScanResult
}>()

function confidenceColor(level: string) {
  switch (level) {
    case 'high': return 'success'
    case 'medium': return 'warning'
    default: return 'neutral'
  }
}

const { isProductionEnv, getEnvironmentColor } = useEnvironmentUtils()
</script>

<template>
  <div class="space-y-3 max-h-80 overflow-y-auto">
    <div
      v-for="env in scanResult.environments"
      :key="env.name"
      class="border border-[var(--ui-border)] rounded-lg overflow-hidden"
    >
      <!-- Environment header -->
      <div
        class="flex items-center gap-2 px-3 py-2 bg-[var(--ui-bg-elevated)]"
        :style="{ borderLeft: `3px solid ${getEnvironmentColor(env.name)}` }"
      >
        <span class="text-sm font-medium text-[var(--ui-text-highlighted)]">{{ env.name }}</span>
        <span class="text-xs text-[var(--ui-text-muted)]">{{ env.file_name }}</span>
        <UBadge v-if="isProductionEnv(env.name)" label="PRODUCTION" color="error" variant="subtle" size="xs" class="ml-auto" />
      </div>

      <!-- Connections -->
      <div class="divide-y divide-[var(--ui-border)]">
        <label
          v-for="conn in (env.connections as DetectedConnectionWithSelection[])"
          :key="conn.name"
          class="flex items-center gap-3 px-3 py-2 cursor-pointer hover:bg-[var(--ui-bg-accented)]"
        >
          <UCheckbox v-model="conn.selected" />
          <UIcon :name="getConnectionIcon(conn.connection_type)" class="size-4 text-[var(--ui-text-muted)] shrink-0" />
          <div class="flex-1 min-w-0">
            <span class="text-sm text-[var(--ui-text-highlighted)]">{{ getConnectionDisplayName(conn.connection_type) }}</span>
            <span class="text-xs text-[var(--ui-text-muted)] ml-2 truncate">
              {{ (conn.config as Record<string, string>).host ?? '' }}
              <template v-if="(conn.config as Record<string, string>).port">:{{ (conn.config as Record<string, string>).port }}</template>
              <template v-if="(conn.config as Record<string, string>).database">/{{ (conn.config as Record<string, string>).database }}</template>
            </span>
          </div>
          <UBadge :label="conn.confidence" :color="confidenceColor(conn.confidence)" variant="subtle" size="xs" />
        </label>
      </div>
    </div>
  </div>
</template>
