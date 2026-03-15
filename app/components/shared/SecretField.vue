<script setup lang="ts">
import { ref } from 'vue'

const props = defineProps<{
  modelValue: string
  placeholder?: string
  disabled?: boolean
  label?: string
  copyable?: boolean
  clearTimeout?: number // seconds, 0 = disable
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

const revealed = ref(false)
const copied = ref(false)
let clearTimer: ReturnType<typeof setTimeout> | null = null

function toggleReveal() {
  revealed.value = !revealed.value
}

async function copyToClipboard() {
  if (!props.modelValue) return
  await navigator.clipboard.writeText(props.modelValue)
  copied.value = true

  const timeout = props.clearTimeout ?? 30
  if (timeout > 0) {
    if (clearTimer) clearTimeout(clearTimer)
    clearTimer = setTimeout(async () => {
      await navigator.clipboard.writeText('')
      copied.value = false
    }, timeout * 1000)
  } else {
    setTimeout(() => { copied.value = false }, 2000)
  }
}

onUnmounted(() => {
  if (clearTimer) clearTimeout(clearTimer)
})
</script>

<template>
  <div class="relative">
    <UInput
      :model-value="modelValue"
      :type="revealed ? 'text' : 'password'"
      :placeholder="placeholder"
      :disabled="disabled"
      class="pr-20"
      @update:model-value="emit('update:modelValue', $event)"
    >
      <template #trailing>
        <div class="flex items-center gap-0.5">
          <UButton
            v-if="copyable !== false && modelValue"
            :icon="copied ? 'i-lucide-check' : 'i-lucide-copy'"
            variant="ghost"
            color="neutral"
            size="xs"
            @click="copyToClipboard"
          />
          <UButton
            :icon="revealed ? 'i-lucide-eye-off' : 'i-lucide-eye'"
            variant="ghost"
            color="neutral"
            size="xs"
            @click="toggleReveal"
          />
        </div>
      </template>
    </UInput>
  </div>
</template>
