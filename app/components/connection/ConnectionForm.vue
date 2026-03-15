<script setup lang="ts">
import { ref, watch, computed } from 'vue'
import type { Connection, ConnectionType, CreateConnection, UpdateConnection, ConnectionConfigValue, TunnelConfig, SslConfig } from '~/types/connection'
import type { Environment } from '~/types/project'
import { CONNECTION_TYPE_INFO } from '~/types/connection'

const props = defineProps<{
  open: boolean
  environmentId: string
  connection?: Connection | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  created: [connection: Connection]
  updated: [connection: Connection]
}>()

const { createConnection, updateConnection, testConnection } = useConnection()
const { getDriverSchema, parseConnectionUri, testConnectionConfig } = useTauri()

const isEdit = computed(() => !!props.connection)
const loading = ref(false)
const testing = ref(false)
const uriParsing = ref(false)
const testResult = ref<{ success: boolean; message: string } | null>(null)
const error = ref<string | null>(null)

const uriInput = ref('')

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
    } catch {
      // Invalid or incomplete URI — ignore silently
    }
    uriParsing.value = false
  }, 500)
})
const showAdvanced = ref(false)
const enableSsl = ref(false)
const enableTunnel = ref(false)
const enableProxy = ref(false)
const enableReadOnly = ref(false)

const selectedType = ref<ConnectionType>('postgres')
const form = ref({
  name: '',
  host: '',
  port: '',
  database: '',
  username: '',
  password: '',
})

const sslForm = ref<SslConfig>({ mode: 'require' })
const tunnelForm = ref<Partial<TunnelConfig>>({
  host: '',
  port: 22,
  username: '',
  auth_type: 'key',
  key_path: '',
  password: '',
})

const connectionTypes = Object.values(CONNECTION_TYPE_INFO)

watch(() => props.connection, (conn) => {
  if (conn) {
    selectedType.value = conn.connection_type
    const cfg = conn.config as Record<string, string>
    form.value = {
      name: conn.name,
      host: cfg.host ?? '',
      port: String(cfg.port ?? ''),
      database: cfg.database ?? '',
      username: cfg.username ?? '',
      password: '',
    }
    if (conn.ssl_config) { enableSsl.value = true; sslForm.value = conn.ssl_config }
    if (conn.tunnel_config) { enableTunnel.value = true; tunnelForm.value = { ...conn.tunnel_config } }
    if (conn.read_only) enableReadOnly.value = true
  }
})

async function onSubmit() {
  if (!form.value.name.trim()) { error.value = 'Name is required'; return }
  loading.value = true; error.value = null

  const config: Record<string, ConnectionConfigValue> = {
    host: form.value.host,
    port: form.value.port ? Number(form.value.port) : null,
    database: form.value.database || null,
    username: form.value.username || null,
  }

  if (isEdit.value && props.connection) {
    const updateArgs: UpdateConnection = {
      name: form.value.name.trim(),
      config,
      sslConfig: enableSsl.value ? sslForm.value : null,
      tunnelConfig: enableTunnel.value ? (tunnelForm.value as TunnelConfig) : null,
      readOnly: enableReadOnly.value,
    }
    const updated = await updateConnection(props.connection.id, props.environmentId, updateArgs)
    if (updated) {
      if (form.value.password) {
        const tauri = useTauri()
        await tauri.storeCredential(updated.id, JSON.stringify({ password: form.value.password }))
      }
      emit('updated', updated)
      emit('update:open', false)
    }
  } else {
    const args: CreateConnection = {
      environmentId: props.environmentId,
      name: form.value.name.trim(),
      connectionType: selectedType.value,
      config,
      sslConfig: enableSsl.value ? sslForm.value : undefined,
      tunnelConfig: enableTunnel.value ? (tunnelForm.value as TunnelConfig) : undefined,
      readOnly: enableReadOnly.value || undefined,
    }
    const created = await createConnection(args)
    if (created) {
      // Store password in keychain if provided
      if (form.value.password) {
        const tauri = useTauri()
        await tauri.storeCredential(created.id, JSON.stringify({ password: form.value.password }))
      }
      emit('created', created)
      emit('update:open', false)
    }
  }
  loading.value = false
}

async function onTest() {
  testing.value = true
  testResult.value = null

  if (isEdit.value && props.connection) {
    const result = await testConnection(props.connection.id)
    if (result) {
      testResult.value = {
        success: result.success,
        message: result.error ?? result.server_version ?? (result.success ? 'Connected successfully' : 'Connection failed'),
      }
    }
  } else {
    // Test without saving using the config directly
    const config: Record<string, unknown> = {
      host: form.value.host || null,
      port: form.value.port ? Number(form.value.port) : null,
      database: form.value.database || null,
      username: form.value.username || null,
      password: form.value.password || null,
    }
    try {
      const result = await testConnectionConfig(selectedType.value, config)
      testResult.value = {
        success: result.success,
        message: result.error ?? result.server_version ?? (result.success ? 'Connected successfully' : 'Connection failed'),
      }
    } catch (e) {
      testResult.value = { success: false, message: String(e) }
    }
  }

  testing.value = false
}

function onSelectType(type: ConnectionType) {
  selectedType.value = type
  const info = CONNECTION_TYPE_INFO[type]
  if (info.defaultPort && !form.value.port) {
    form.value.port = String(info.defaultPort)
  }
}
</script>

<template>
  <UModal :open="open" @update:open="emit('update:open', $event)" :ui="{ width: 'sm:max-w-2xl' }">
    <template #content>
      <div class="p-4 space-y-4">
        <div class="flex items-center justify-between">
          <h2 class="text-base font-semibold text-[var(--ui-text-highlighted)]">
            {{ isEdit ? 'Edit Connection' : 'New Connection' }}
          </h2>
          <UButton icon="i-lucide-x" variant="ghost" color="neutral" size="xs" @click="emit('update:open', false)" />
        </div>

        <!-- Type selector -->
        <div>
          <p class="text-xs font-medium text-[var(--ui-text-muted)] mb-2">Connection Type</p>
          <div class="flex flex-wrap gap-1.5">
            <button
              v-for="ct in connectionTypes"
              :key="ct.type"
              :class="[
                'flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium border transition-all',
                selectedType === ct.type
                  ? 'border-[var(--ui-primary)] bg-[var(--ui-primary)]/10 text-[var(--ui-primary)]'
                  : 'border-[var(--ui-border)] text-[var(--ui-text-muted)] hover:border-[var(--ui-border-accented)]',
              ]"
              @click="onSelectType(ct.type)"
            >
              <UIcon :name="ct.icon" class="size-3.5" />
              {{ ct.label }}
            </button>
          </div>
        </div>

        <!-- URI paste -->
        <UFormField label="Or paste a connection URI" name="uri">
          <UInput
            v-model="uriInput"
            placeholder="postgres://user:pass@host:5432/db"
            icon="i-lucide-link"
            :trailing-icon="uriParsing ? 'i-lucide-loader-circle' : undefined"
            :ui="uriParsing ? { trailingIcon: 'animate-spin text-[var(--ui-text-muted)]' } : {}"
          />
        </UFormField>

        <USeparator label="Connection Details" />

        <!-- Form fields -->
        <div class="grid grid-cols-2 gap-3">
          <UFormField label="Name" name="name" class="col-span-2" :error="error ?? undefined">
            <UInput v-model="form.name" placeholder="Primary Database" autofocus />
          </UFormField>

          <UFormField label="Host" name="host">
            <UInput v-model="form.host" placeholder="localhost" />
          </UFormField>

          <UFormField label="Port" name="port">
            <UInput v-model="form.port" type="number" :placeholder="String(CONNECTION_TYPE_INFO[selectedType]?.defaultPort ?? '')" />
          </UFormField>

          <UFormField v-if="!['s3', 'smtp'].includes(selectedType)" label="Database" name="database">
            <UInput v-model="form.database" placeholder="myapp_production" />
          </UFormField>

          <UFormField label="Username" name="username">
            <UInput v-model="form.username" placeholder="app_user" />
          </UFormField>

          <UFormField label="Password" name="password" class="col-span-2">
            <SharedSecretField v-model="form.password" placeholder="••••••••" :copy-able="false" />
          </UFormField>
        </div>

        <!-- Advanced section -->
        <div class="border border-[var(--ui-border)] rounded-lg">
          <button
            class="w-full flex items-center justify-between px-3 py-2 text-sm font-medium text-[var(--ui-text)]"
            @click="showAdvanced = !showAdvanced"
          >
            <span>Advanced</span>
            <UIcon :name="showAdvanced ? 'i-lucide-chevron-up' : 'i-lucide-chevron-down'" class="size-4" />
          </button>

          <div v-if="showAdvanced" class="px-3 pb-3 space-y-3 border-t border-[var(--ui-border)]">
            <!-- Read-Only mode -->
            <div>
              <label class="flex items-center gap-2 text-sm cursor-pointer">
                <UCheckbox v-model="enableReadOnly" />
                <span>Read-Only mode</span>
                <UTooltip text="Blocks all write queries (INSERT, UPDATE, DELETE, DROP). Safe for production investigation.">
                  <UIcon name="i-lucide-info" class="size-3.5 text-[var(--ui-text-muted)]" />
                </UTooltip>
              </label>
            </div>

            <!-- SSL -->
            <div class="space-y-2">
              <label class="flex items-center gap-2 text-sm cursor-pointer">
                <UCheckbox v-model="enableSsl" />
                <span>SSL/TLS</span>
              </label>
              <div v-if="enableSsl" class="pl-5 space-y-2">
                <UFormField label="SSL Mode" name="sslMode">
                  <USelect
                    v-model="sslForm.mode"
                    :items="['disable', 'require', 'verify-ca', 'verify-full']"
                  />
                </UFormField>
              </div>
            </div>

            <!-- SSH Tunnel -->
            <div class="space-y-2">
              <label class="flex items-center gap-2 text-sm cursor-pointer">
                <UCheckbox v-model="enableTunnel" />
                <span>SSH Tunnel</span>
              </label>
              <div v-if="enableTunnel" class="pl-5 space-y-2">
                <div class="grid grid-cols-2 gap-2">
                  <UFormField label="SSH Host">
                    <UInput v-model="tunnelForm.host" placeholder="bastion.example.com" />
                  </UFormField>
                  <UFormField label="SSH Port">
                    <UInput v-model="tunnelForm.port" type="number" placeholder="22" />
                  </UFormField>
                </div>
                <UFormField label="SSH Username">
                  <UInput v-model="tunnelForm.username" placeholder="ubuntu" />
                </UFormField>
                <UFormField label="Auth Method">
                  <USelect
                    v-model="tunnelForm.auth_type"
                    :items="[
                      { label: 'Key file', value: 'key' },
                      { label: 'Password', value: 'password' },
                      { label: 'SSH Agent', value: 'agent' },
                    ]"
                  />
                </UFormField>
                <UFormField v-if="tunnelForm.auth_type === 'key'" label="Key file path">
                  <UInput v-model="tunnelForm.key_path" placeholder="~/.ssh/id_rsa" />
                </UFormField>
              </div>
            </div>
          </div>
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
            <UButton variant="ghost" color="neutral" @click="emit('update:open', false)">Cancel</UButton>
            <UButton :loading="loading" @click="onSubmit">Save</UButton>
          </div>
        </div>
      </div>
    </template>
  </UModal>
</template>
