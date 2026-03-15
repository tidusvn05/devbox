<script setup lang="ts">
import { ref, watch } from 'vue'
import type { ConnectionType } from '~/types/connection'
import { CONNECTION_TYPE_INFO } from '~/types/connection'

const props = defineProps<{ open: boolean }>()
const emit = defineEmits<{
  'update:open': [value: boolean]
  connected: [connectionId: string, projectId: string]
}>()

const { quickConnect, parseConnectionUri, testConnectionConfig } = useTauri()
const router = useRouter()
const toast = useToast()

const loading = ref(false)
const testing = ref(false)
const uriInput = ref('')
const uriParsing = ref(false)
const testResult = ref<{ success: boolean; message: string } | null>(null)

const selectedType = ref<ConnectionType>('postgres')
const form = ref({ name: '', host: '', port: '', database: '', username: '', password: '' })

const connectionTypes = Object.values(CONNECTION_TYPE_INFO)

let uriDebounceTimer: ReturnType<typeof setTimeout> | null = null
watch(uriInput, (uri) => {
  if (uriDebounceTimer) clearTimeout(uriDebounceTimer)
  if (!uri.trim() || !uri.includes('://')) return
  uriDebounceTimer = setTimeout(async () => {
    uriParsing.value = true
    try {
      const parsed = await parseConnectionUri(uri.trim())
      selectedType.value = parsed.connection_type
      const cfg = parsed.config as Record<string, unknown>
      form.value = {
        name: form.value.name || parsed.name,
        host: cfg.host != null ? String(cfg.host) : '',
        port: cfg.port != null ? String(cfg.port) : '',
        database: cfg.database != null ? String(cfg.database) : '',
        username: cfg.username != null ? String(cfg.username) : '',
        password: cfg.password != null ? String(cfg.password) : '',
      }
      if (!form.value.port) {
        const info = CONNECTION_TYPE_INFO[parsed.connection_type]
        if (info?.defaultPort) form.value.port = String(info.defaultPort)
      }
    } catch { /* invalid URI */ }
    uriParsing.value = false
  }, 500)
})

function onSelectType(type: ConnectionType) {
  selectedType.value = type
  const info = CONNECTION_TYPE_INFO[type]
  if (info.defaultPort && !form.value.port) form.value.port = String(info.defaultPort)
}

function buildConfig(): Record<string, unknown> {
  return {
    host: form.value.host || null,
    port: form.value.port ? Number(form.value.port) : null,
    database: form.value.database || null,
    username: form.value.username || null,
    password: form.value.password || null,
  }
}

async function onTest() {
  testing.value = true
  testResult.value = null
  try {
    const result = await testConnectionConfig(selectedType.value, buildConfig())
    testResult.value = {
      success: result.success,
      message: result.error ?? result.server_version ?? (result.success ? 'Connected successfully' : 'Connection failed'),
    }
  } catch (e) {
    testResult.value = { success: false, message: String(e) }
  }
  testing.value = false
}

async function onConnect() {
  if (!form.value.host && !uriInput.value) {
    toast.add({ title: 'Host required', description: 'Enter a host or paste a connection URI', color: 'warning' })
    return
  }
  loading.value = true
  try {
    const result = await quickConnect(selectedType.value, buildConfig(), form.value.name || undefined)
    toast.add({ title: 'Connected!', description: 'Connection saved to Quick Connections project', color: 'success' })
    emit('connected', result.connection_id, result.project_id)
    emit('update:open', false)
    router.push(`/project/${result.project_id}`)
  } catch (e) {
    toast.add({ title: 'Connection failed', description: String(e), color: 'error' })
  }
  loading.value = false
}

function onClose() {
  uriInput.value = ''
  form.value = { name: '', host: '', port: '', database: '', username: '', password: '' }
  testResult.value = null
  emit('update:open', false)
}
</script>

<template>
  <UModal :open="open" @update:open="onClose" :ui="{ width: 'sm:max-w-lg' }">
    <template #content>
      <div class="p-4 space-y-4">
        <div class="flex items-center justify-between">
          <div>
            <h2 class="text-base font-semibold text-[var(--ui-text-highlighted)]">Quick Connect</h2>
            <p class="text-xs text-[var(--ui-text-muted)] mt-0.5">Connect to a database without setting up a project</p>
          </div>
          <UButton icon="i-lucide-x" variant="ghost" color="neutral" size="xs" @click="onClose" />
        </div>

        <!-- URI paste -->
        <UFormField label="Paste a connection URI" name="uri">
          <UInput
            v-model="uriInput"
            placeholder="postgres://user:pass@host:5432/db"
            icon="i-lucide-link"
            :trailing-icon="uriParsing ? 'i-lucide-loader-circle' : undefined"
          />
        </UFormField>

        <USeparator label="or fill in manually" />

        <!-- Type selector -->
        <div class="flex flex-wrap gap-1.5">
          <button
            v-for="ct in connectionTypes"
            :key="ct.type"
            :class="[
              'flex items-center gap-1.5 px-2 py-1 rounded-lg text-xs font-medium border transition-all',
              selectedType === ct.type
                ? 'border-[var(--ui-primary)] bg-[var(--ui-primary)]/10 text-[var(--ui-primary)]'
                : 'border-[var(--ui-border)] text-[var(--ui-text-muted)] hover:border-[var(--ui-border-accented)]',
            ]"
            @click="onSelectType(ct.type)"
          >
            <UIcon :name="ct.icon" class="size-3" />
            {{ ct.label }}
          </button>
        </div>

        <!-- Form fields -->
        <div class="grid grid-cols-2 gap-3">
          <UFormField label="Name (optional)" name="name" class="col-span-2">
            <UInput v-model="form.name" placeholder="My Database" />
          </UFormField>
          <UFormField label="Host" name="host">
            <UInput v-model="form.host" placeholder="localhost" />
          </UFormField>
          <UFormField label="Port" name="port">
            <UInput v-model="form.port" type="number" :placeholder="String(CONNECTION_TYPE_INFO[selectedType]?.defaultPort ?? '')" />
          </UFormField>
          <UFormField v-if="!['s3', 'smtp'].includes(selectedType)" label="Database" name="database">
            <UInput v-model="form.database" placeholder="mydb" />
          </UFormField>
          <UFormField label="Username" name="username">
            <UInput v-model="form.username" placeholder="user" />
          </UFormField>
          <UFormField label="Password" name="password" class="col-span-2">
            <SharedSecretField v-model="form.password" placeholder="••••••••" :copy-able="false" />
          </UFormField>
        </div>

        <!-- Test result -->
        <UAlert
          v-if="testResult"
          :color="testResult.success ? 'success' : 'error'"
          :title="testResult.success ? 'Connection successful' : 'Connection failed'"
          :description="testResult.message"
        />

        <!-- Actions -->
        <div class="flex items-center justify-between pt-1">
          <UButton variant="outline" color="neutral" :loading="testing" @click="onTest">
            Test Connection
          </UButton>
          <div class="flex gap-2">
            <UButton variant="ghost" color="neutral" @click="onClose">Cancel</UButton>
            <UButton :loading="loading" @click="onConnect">Connect & Save</UButton>
          </div>
        </div>
      </div>
    </template>
  </UModal>
</template>
