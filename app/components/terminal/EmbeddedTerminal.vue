<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'

const props = defineProps<{
  connectionId?: string
}>()

const container = ref<HTMLDivElement | null>(null)
let terminal: unknown = null
let fitAddon: unknown = null

onMounted(async () => {
  if (!container.value) return

  try {
    const [{ Terminal }, { FitAddon }] = await Promise.all([
      import('@xterm/xterm'),
      import('@xterm/addon-fit'),
    ])

    const isDark = document.documentElement.classList.contains('dark')

    terminal = new Terminal({
      cursorBlink: true,
      fontSize: 13,
      fontFamily: 'JetBrains Mono, Fira Code, monospace',
      theme: isDark
        ? { background: '#1a1a2e', foreground: '#e2e8f0' }
        : { background: '#f8fafc', foreground: '#1e293b' },
    })

    fitAddon = new FitAddon()
    ;(terminal as { loadAddon: (addon: unknown) => void }).loadAddon(fitAddon)
    ;(terminal as { open: (el: HTMLElement) => void }).open(container.value)
    ;(fitAddon as { fit: () => void }).fit()

    ;(terminal as { writeln: (text: string) => void }).writeln(
      '\x1b[32mDevBox Terminal\x1b[0m — Connection: ' + (props.connectionId ?? 'none'),
    )
    ;(terminal as { writeln: (text: string) => void }).writeln(
      'Terminal integration coming in full release.',
    )
    ;(terminal as { write: (text: string) => void }).write('\r\n$ ')

    const resizeObserver = new ResizeObserver(() => {
      ;(fitAddon as { fit: () => void }).fit()
    })
    resizeObserver.observe(container.value)

    onUnmounted(() => {
      resizeObserver.disconnect()
      ;(terminal as { dispose: () => void }).dispose()
    })
  } catch {
    // xterm not available
    if (container.value) {
      container.value.innerHTML =
        '<div style="padding:16px;font-family:monospace;color:#64748b">Terminal not available. Install @xterm/xterm.</div>'
    }
  }
})
</script>

<template>
  <div class="flex flex-col h-full overflow-hidden bg-[#1a1a2e] dark:bg-[#1a1a2e]">
    <div class="px-3 py-1.5 border-b border-[var(--ui-border)] bg-[var(--ui-bg-elevated)] flex items-center gap-2 shrink-0">
      <UIcon name="i-lucide-terminal" class="size-3.5 text-[var(--ui-text-muted)]" />
      <span class="text-xs font-medium text-[var(--ui-text-muted)]">Terminal</span>
    </div>
    <div ref="container" class="flex-1 overflow-hidden p-1" />
  </div>
</template>
