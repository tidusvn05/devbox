// Mock for Nuxt's #imports alias used in Vitest
// Re-exports Vue primitives that Nuxt auto-imports via the #imports virtual module
export {
  ref,
  computed,
  reactive,
  watch,
  watchEffect,
  nextTick,
  onMounted,
  onUnmounted,
  onBeforeMount,
  onBeforeUnmount,
  toRef,
  toRefs,
} from 'vue'
