export default defineNuxtConfig({
  modules: ['@nuxt/ui'],
  css: ['~/assets/css/main.css'],
  ssr: false,
  devtools: { enabled: false },
  devServer: {
    port: 3000,
  },
  future: {
    compatibilityVersion: 4,
  },
  compatibilityDate: '2025-01-01',
  vite: {
    clearScreen: false,
    envPrefix: ['VITE_', 'TAURI_'],
    server: {
      strictPort: true,
      hmr: {
        protocol: 'ws',
        host: '0.0.0.0',
        port: 3001,
      },
    },
    optimizeDeps: {
      include: ['monaco-editor/esm/vs/editor/editor.worker?worker'],
    },
    worker: {
      format: 'es',
    },
  },
})
