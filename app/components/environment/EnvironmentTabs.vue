<script setup lang="ts">
import type { Environment } from '~/types/project'

const props = defineProps<{
  environments: Environment[]
  modelValue: string | null
  projectId: string
}>()

const emit = defineEmits<{
  'update:modelValue': [id: string]
  addEnvironment: []
}>()

const { isProductionEnv, getEnvironmentColor } = useEnvironmentUtils()

function selectEnv(id: string) {
  emit('update:modelValue', id)
}

function tabColor(env: Environment): string {
  return env.color ?? getEnvironmentColor(env.name)
}
</script>

<template>
  <div class="flex items-center gap-1 px-3 py-2 border-b border-[var(--ui-border)] bg-[var(--ui-bg)] overflow-x-auto">
    <button
      v-for="env in environments"
      :key="env.id"
      :class="[
        'relative flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-sm font-medium transition-all shrink-0',
        modelValue === env.id
          ? 'bg-[var(--ui-bg-accented)] text-[var(--ui-text-highlighted)]'
          : 'text-[var(--ui-text-muted)] hover:text-[var(--ui-text)] hover:bg-[var(--ui-bg-accented)]',
      ]"
      @click="selectEnv(env.id)"
    >
      <!-- Colored indicator -->
      <UTooltip :text="`${env.name} environment — color indicates safety level`">
        <span
          class="size-2 rounded-full shrink-0"
          :style="{ backgroundColor: tabColor(env) }"
        />
      </UTooltip>
      {{ env.name }}

      <!-- Production badge -->
      <UTooltip v-if="isProductionEnv(env.name)" text="Production environment — changes affect live systems">
        <UBadge
          label="PROD"
          color="error"
          variant="subtle"
          size="xs"
          class="ml-0.5"
        />
      </UTooltip>

      <!-- Active underline -->
      <span
        v-if="modelValue === env.id"
        class="absolute bottom-0 left-2 right-2 h-0.5 rounded-full"
        :style="{ backgroundColor: tabColor(env) }"
      />
    </button>

    <UButton
      icon="i-lucide-plus"
      size="xs"
      variant="ghost"
      color="neutral"
      class="shrink-0 ml-1"
      @click="emit('addEnvironment')"
    />
  </div>
</template>
