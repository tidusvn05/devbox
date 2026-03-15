<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch } from 'vue'

const props = defineProps<{
  modelValue: string
  connectionId: string
  connectionType?: string
  isProduction?: boolean
  loading?: boolean
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string]
  execute: [query: string]
}>()

const editorContainer = ref<HTMLDivElement | null>(null)
let monacoEditor: unknown = null

const localValue = ref(props.modelValue)

watch(() => props.modelValue, (v) => {
  if (v !== localValue.value) localValue.value = v
})

onMounted(async () => {
  try {
    // Dynamically import Monaco to avoid SSR issues
    const monaco = await import('monaco-editor')

    if (!editorContainer.value) return

    monacoEditor = monaco.editor.create(editorContainer.value, {
      value: localValue.value,
      language: getSqlLanguage(props.connectionType),
      theme: document.documentElement.classList.contains('dark') ? 'vs-dark' : 'vs',
      minimap: { enabled: false },
      fontSize: 13,
      lineNumbers: 'on',
      scrollBeyondLastLine: false,
      automaticLayout: true,
      padding: { top: 8, bottom: 8 },
      suggest: { showSnippets: true },
      quickSuggestions: true,
    })

    ;(monacoEditor as { onDidChangeModelContent: (cb: () => void) => void })
      .onDidChangeModelContent(() => {
        const value = (monacoEditor as { getValue: () => string }).getValue()
        localValue.value = value
        emit('update:modelValue', value)
      })

    // Cmd/Ctrl+Enter to run
    ;(monacoEditor as {
      addCommand: (key: number, handler: () => void) => void
      KeyMod: Record<string, number>
      KeyCode: Record<string, number>
    })

    const { KeyMod, KeyCode } = monaco
    ;(monacoEditor as { addCommand: (key: number, handler: () => void) => void }).addCommand(
      KeyMod.CtrlCmd | KeyCode.Enter,
      () => emit('execute', localValue.value),
    )
  } catch {
    // Monaco not available - fall back to textarea
  }
})

onUnmounted(() => {
  if (monacoEditor) {
    ;(monacoEditor as { dispose: () => void }).dispose()
    monacoEditor = null
  }
})

function getSqlLanguage(type?: string): string {
  switch (type) {
    case 'postgres':
    case 'mysql':
    case 'sqlite': return 'sql'
    case 'mongodb': return 'javascript'
    default: return 'sql'
  }
}

function onTextareaKeydown(e: KeyboardEvent) {
  if ((e.metaKey || e.ctrlKey) && e.key === 'Enter') {
    e.preventDefault()
    emit('execute', localValue.value)
  }
}
</script>

<template>
  <div class="flex flex-col h-full">
    <!-- Toolbar -->
    <div class="flex items-center justify-between px-3 py-1.5 border-b border-[var(--ui-border)] bg-[var(--ui-bg-elevated)] shrink-0">
      <div class="flex items-center gap-2">
        <span class="text-xs font-medium text-[var(--ui-text-muted)]">Query</span>
        <UBadge
          v-if="isProduction"
          label="PRODUCTION"
          color="error"
          variant="subtle"
          size="xs"
        />
      </div>
      <UButton
        icon="i-lucide-play"
        size="xs"
        :loading="loading"
        @click="emit('execute', localValue)"
      >
        Run
        <template #trailing>
          <kbd class="text-[10px] opacity-60">⌘↵</kbd>
        </template>
      </UButton>
    </div>

    <!-- Monaco editor container -->
    <div ref="editorContainer" class="flex-1 overflow-hidden" style="min-height: 120px;">
      <!-- Fallback textarea if Monaco fails to load -->
      <textarea
        v-if="!editorContainer?.children.length"
        :value="localValue"
        class="w-full h-full resize-none bg-transparent text-sm font-mono text-[var(--ui-text)] p-3 outline-none"
        placeholder="SELECT * FROM ..."
        spellcheck="false"
        @input="(e) => { localValue = (e.target as HTMLTextAreaElement).value; emit('update:modelValue', localValue) }"
        @keydown="onTextareaKeydown"
      />
    </div>
  </div>
</template>
