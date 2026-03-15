<script setup lang="ts">
const { activeConnectionCount } = useConnection()
const { currentProject } = useProject()
</script>

<template>
  <footer class="h-6 flex items-center px-3 gap-4 border-t border-[var(--ui-border)] bg-[var(--ui-bg-elevated)] text-xs text-[var(--ui-text-muted)] shrink-0">
    <span class="flex items-center gap-1">
      <UIcon name="i-lucide-circle-dot" class="size-3" :class="activeConnectionCount > 0 ? 'text-green-500' : 'text-[var(--ui-text-dimmed)]'" />
      {{ activeConnectionCount }} active
      {{ activeConnectionCount === 1 ? 'connection' : 'connections' }}
    </span>

    <span v-if="currentProject" class="flex items-center gap-1">
      <span
        class="size-2 rounded-full"
        :style="{ backgroundColor: currentProject.color }"
      />
      {{ currentProject.name }}
    </span>

    <span class="ml-auto flex items-center gap-1">
      DevBox
    </span>
  </footer>
</template>
