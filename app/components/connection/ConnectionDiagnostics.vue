<script setup lang="ts">
import { ref } from 'vue'
import type { DiagnosticStep } from '~/types/query'

const props = defineProps<{
  open: boolean
  connectionId: string
  connectionName: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const { diagnoseConnection } = useTauri()

const steps = ref<DiagnosticStep[]>([])
const running = ref(false)
const ran = ref(false)

async function runDiagnostics() {
  running.value = true
  steps.value = []
  ran.value = false
  try {
    steps.value = await diagnoseConnection(props.connectionId)
    ran.value = true
  } catch (e) {
    steps.value = [{ name: 'Diagnostics', status: 'fail', detail: String(e), hint: null }]
    ran.value = true
  }
  running.value = false
}

watch(() => props.open, (open) => {
  if (open) runDiagnostics()
  else { steps.value = []; ran.value = false }
})

const stepIcon = (status: DiagnosticStep['status']) => {
  switch (status) {
    case 'pass': return 'i-lucide-circle-check'
    case 'fail': return 'i-lucide-circle-x'
    default: return 'i-lucide-circle-minus'
  }
}
const stepColor = (status: DiagnosticStep['status']) => {
  switch (status) {
    case 'pass': return 'text-green-500'
    case 'fail': return 'text-red-500'
    default: return 'text-[var(--ui-text-dimmed)]'
  }
}
</script>

<template>
  <UModal :open="open" @update:open="emit('update:open', $event)">
    <template #content>
      <div class="p-4 space-y-4">
        <div class="flex items-center justify-between">
          <h2 class="text-base font-semibold text-[var(--ui-text-highlighted)]">
            Connection Diagnostics
          </h2>
          <UButton icon="i-lucide-x" variant="ghost" color="neutral" size="xs" @click="emit('update:open', false)" />
        </div>

        <p class="text-sm text-[var(--ui-text-muted)]">Diagnosing: <span class="font-medium text-[var(--ui-text)]">{{ connectionName }}</span></p>

        <!-- Running state -->
        <div v-if="running" class="py-6 text-center">
          <UIcon name="i-lucide-loader-circle" class="size-8 animate-spin text-[var(--ui-primary)] mx-auto mb-2" />
          <p class="text-sm text-[var(--ui-text-muted)]">Running diagnostics...</p>
        </div>

        <!-- Results -->
        <div v-else-if="ran" class="space-y-2">
          <div
            v-for="step in steps"
            :key="step.name"
            class="flex items-start gap-3 p-3 rounded-lg bg-[var(--ui-bg-elevated)]"
          >
            <UIcon :name="stepIcon(step.status)" :class="['size-4 mt-0.5 shrink-0', stepColor(step.status)]" />
            <div class="flex-1 min-w-0">
              <div class="flex items-center justify-between gap-2">
                <span class="text-sm font-medium text-[var(--ui-text)]">{{ step.name }}</span>
                <span v-if="step.detail" class="text-xs text-[var(--ui-text-muted)] truncate">{{ step.detail }}</span>
              </div>
              <p v-if="step.hint && step.status === 'fail'" class="text-xs text-[var(--ui-text-muted)] mt-1">
                <UIcon name="i-lucide-lightbulb" class="size-3 inline mr-1 text-amber-500" />
                {{ step.hint }}
              </p>
            </div>
          </div>
        </div>

        <!-- Actions -->
        <div class="flex justify-between pt-1">
          <UButton variant="outline" color="neutral" icon="i-lucide-refresh-cw" :loading="running" @click="runDiagnostics">
            Retry
          </UButton>
          <UButton variant="ghost" color="neutral" @click="emit('update:open', false)">Close</UButton>
        </div>
      </div>
    </template>
  </UModal>
</template>
