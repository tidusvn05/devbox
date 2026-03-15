import { onMounted, onUnmounted } from 'vue'

type ShortcutHandler = () => void

interface ShortcutRegistration {
  key: string
  meta?: boolean
  ctrl?: boolean
  shift?: boolean
  handler: ShortcutHandler
}

const globalShortcuts: ShortcutRegistration[] = []

function matchesShortcut(e: KeyboardEvent, shortcut: ShortcutRegistration): boolean {
  return (
    e.key.toLowerCase() === shortcut.key.toLowerCase() &&
    (shortcut.meta ? (e.metaKey || e.ctrlKey) : !(e.metaKey || e.ctrlKey)) &&
    e.shiftKey === !!shortcut.shift
  )
}

function handleGlobalKeydown(e: KeyboardEvent) {
  for (const shortcut of globalShortcuts) {
    if (matchesShortcut(e, shortcut)) {
      e.preventDefault()
      shortcut.handler()
      return
    }
  }
}

let listenerAttached = false

export function useKeyboard() {
  function registerShortcut(registration: ShortcutRegistration) {
    globalShortcuts.push(registration)
    return () => {
      const idx = globalShortcuts.indexOf(registration)
      if (idx !== -1) globalShortcuts.splice(idx, 1)
    }
  }

  function setupGlobalShortcuts() {
    if (listenerAttached) return
    document.addEventListener('keydown', handleGlobalKeydown)
    listenerAttached = true
  }

  function teardownGlobalShortcuts() {
    document.removeEventListener('keydown', handleGlobalKeydown)
    listenerAttached = false
    globalShortcuts.length = 0
  }

  return {
    registerShortcut,
    setupGlobalShortcuts,
    teardownGlobalShortcuts,
  }
}

// Hook for use in components to register a shortcut for the component lifetime
export function useShortcut(registration: ShortcutRegistration) {
  const keyboard = useKeyboard()

  onMounted(() => {
    keyboard.setupGlobalShortcuts()
    const unregister = keyboard.registerShortcut(registration)
    onUnmounted(unregister)
  })
}
