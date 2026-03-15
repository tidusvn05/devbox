<script setup lang="ts">
import { onMounted } from 'vue'

const { settings, loadSettings, setSetting } = useSettings()
const colorMode = useColorMode()

onMounted(async () => {
  await loadSettings()
})

const themeOptions = [
  { label: 'System', value: 'system', icon: 'i-lucide-monitor' },
  { label: 'Light', value: 'light', icon: 'i-lucide-sun' },
  { label: 'Dark', value: 'dark', icon: 'i-lucide-moon' },
]
</script>

<template>
  <div class="flex-1 overflow-y-auto p-6 max-w-2xl">
    <h1 class="text-lg font-semibold text-[var(--ui-text-highlighted)] mb-6">Settings</h1>

    <div class="space-y-6">
      <!-- Appearance -->
      <section>
        <h2 class="text-sm font-semibold text-[var(--ui-text-muted)] uppercase tracking-wide mb-3">Appearance</h2>
        <div class="bg-[var(--ui-bg-elevated)] border border-[var(--ui-border)] rounded-xl divide-y divide-[var(--ui-border)]">
          <div class="flex items-center justify-between p-4">
            <div>
              <p class="text-sm font-medium text-[var(--ui-text-highlighted)]">Theme</p>
              <p class="text-xs text-[var(--ui-text-muted)]">Choose your color scheme</p>
            </div>
            <div class="flex gap-1">
              <button
                v-for="opt in themeOptions"
                :key="opt.value"
                :class="[
                  'flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium transition-all',
                  settings.theme === opt.value
                    ? 'bg-[var(--ui-primary)] text-white'
                    : 'bg-[var(--ui-bg-accented)] text-[var(--ui-text-muted)] hover:text-[var(--ui-text)]',
                ]"
                @click="setSetting('theme', opt.value as 'light' | 'dark' | 'system')"
              >
                <UIcon :name="opt.icon" class="size-3.5" />
                {{ opt.label }}
              </button>
            </div>
          </div>
        </div>
      </section>

      <!-- Security -->
      <section>
        <h2 class="text-sm font-semibold text-[var(--ui-text-muted)] uppercase tracking-wide mb-3">Security</h2>
        <div class="bg-[var(--ui-bg-elevated)] border border-[var(--ui-border)] rounded-xl divide-y divide-[var(--ui-border)]">
          <div class="flex items-center justify-between p-4">
            <div>
              <p class="text-sm font-medium text-[var(--ui-text-highlighted)]">Clipboard clear timeout</p>
              <p class="text-xs text-[var(--ui-text-muted)]">Auto-clear clipboard after copying secrets (0 = disabled)</p>
            </div>
            <div class="flex items-center gap-2">
              <UInput
                :model-value="String(settings.clipboardClearTimeout)"
                type="number"
                min="0"
                max="300"
                class="w-20"
                size="sm"
                @update:model-value="setSetting('clipboardClearTimeout', Number($event))"
              />
              <span class="text-xs text-[var(--ui-text-muted)]">sec</span>
            </div>
          </div>

          <div class="flex items-center justify-between p-4">
            <div>
              <p class="text-sm font-medium text-[var(--ui-text-highlighted)]">Auto-lock timeout</p>
              <p class="text-xs text-[var(--ui-text-muted)]">Lock app after inactivity (0 = disabled)</p>
            </div>
            <div class="flex items-center gap-2">
              <UInput
                :model-value="String(settings.autoLockTimeout)"
                type="number"
                min="0"
                class="w-20"
                size="sm"
                @update:model-value="setSetting('autoLockTimeout', Number($event))"
              />
              <span class="text-xs text-[var(--ui-text-muted)]">min</span>
            </div>
          </div>

          <div class="flex items-center justify-between p-4">
            <div>
              <p class="text-sm font-medium text-[var(--ui-text-highlighted)]">Confirm destructive queries</p>
              <p class="text-xs text-[var(--ui-text-muted)]">Require confirmation for DROP, DELETE, TRUNCATE on production</p>
            </div>
            <UCheckbox
              :model-value="settings.confirmDestructiveQueries"
              @update:model-value="setSetting('confirmDestructiveQueries', $event)"
            />
          </div>
        </div>
      </section>

      <!-- Connections -->
      <section>
        <h2 class="text-sm font-semibold text-[var(--ui-text-muted)] uppercase tracking-wide mb-3">Connections</h2>
        <div class="bg-[var(--ui-bg-elevated)] border border-[var(--ui-border)] rounded-xl divide-y divide-[var(--ui-border)]">
          <div class="flex items-center justify-between p-4">
            <div>
              <p class="text-sm font-medium text-[var(--ui-text-highlighted)]">Show connection latency</p>
              <p class="text-xs text-[var(--ui-text-muted)]">Display response time on connection cards</p>
            </div>
            <UCheckbox
              :model-value="settings.showConnectionLatency"
              @update:model-value="setSetting('showConnectionLatency', $event)"
            />
          </div>

          <div class="flex items-center justify-between p-4">
            <div>
              <p class="text-sm font-medium text-[var(--ui-text-highlighted)]">Connection timeout</p>
              <p class="text-xs text-[var(--ui-text-muted)]">Default timeout when testing connections</p>
            </div>
            <div class="flex items-center gap-2">
              <UInput
                :model-value="String(settings.defaultConnectionTimeout)"
                type="number"
                min="1"
                max="60"
                class="w-20"
                size="sm"
                @update:model-value="setSetting('defaultConnectionTimeout', Number($event))"
              />
              <span class="text-xs text-[var(--ui-text-muted)]">sec</span>
            </div>
          </div>
        </div>
      </section>

      <!-- Query -->
      <section>
        <h2 class="text-sm font-semibold text-[var(--ui-text-muted)] uppercase tracking-wide mb-3">Query</h2>
        <div class="bg-[var(--ui-bg-elevated)] border border-[var(--ui-border)] rounded-xl divide-y divide-[var(--ui-border)]">
          <div class="flex items-center justify-between p-4">
            <div>
              <p class="text-sm font-medium text-[var(--ui-text-highlighted)]">Query history limit</p>
              <p class="text-xs text-[var(--ui-text-muted)]">Maximum number of entries to retain per connection</p>
            </div>
            <UInput
              :model-value="String(settings.queryHistoryLimit)"
              type="number"
              min="10"
              max="1000"
              class="w-24"
              size="sm"
              @update:model-value="setSetting('queryHistoryLimit', Number($event))"
            />
          </div>
        </div>
      </section>

      <!-- About -->
      <section>
        <h2 class="text-sm font-semibold text-[var(--ui-text-muted)] uppercase tracking-wide mb-3">About</h2>
        <div class="bg-[var(--ui-bg-elevated)] border border-[var(--ui-border)] rounded-xl p-4">
          <div class="flex items-center gap-3">
            <UIcon name="i-lucide-box" class="size-8 text-[var(--ui-primary)]" />
            <div>
              <p class="font-medium text-[var(--ui-text-highlighted)]">DevBox</p>
              <p class="text-xs text-[var(--ui-text-muted)]">Version 0.1.0</p>
            </div>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>
