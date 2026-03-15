<script setup lang="ts">
import { ref, computed, onMounted, watch } from 'vue'
import type { Connection } from '~/types/connection'
import { CONNECTION_TYPE_INFO } from '~/types/connection'

const route = useRoute()
const router = useRouter()

const projectId = computed(() => route.params.id as string)

const { getProject, loadEnvironments, getEnvironments, currentEnvironmentId, currentProject, createEnvironment } = useProject()
const { getConnections, loadConnections, selectConnection, selectedConnectionId, testConnection, deleteConnection } = useConnection()
const { isProductionEnv, getEnvironmentColor } = useEnvironmentUtils()

const showConnectionForm = ref(false)
const editConnection = ref<Connection | null>(null)
const showNewEnvDialog = ref(false)
const showDeleteConnModal = ref(false)
const deleteConnTarget = ref<Connection | null>(null)
const showDiagnosticsModal = ref(false)
const diagnosticsTarget = ref<Connection | null>(null)
const showCloneModal = ref(false)
const cloneTarget = ref<Connection | null>(null)
const newEnvName = ref('')
const detailMode = ref<'info' | 'query' | 'terminal'>('info')
const searchQuery = ref('')

onMounted(async () => {
  const project = getProject(projectId.value)
  if (project) currentProject.value = project

  await loadEnvironments(projectId.value)

  const envs = getEnvironments(projectId.value)
  if (envs.length && !currentEnvironmentId.value) {
    currentEnvironmentId.value = envs[0].id
  }

  if (currentEnvironmentId.value) {
    await loadConnections(currentEnvironmentId.value)
  }
})

watch(currentEnvironmentId, async (id) => {
  if (id) {
    await loadConnections(id)
    selectConnection(null)
  }
})

const project = computed(() => getProject(projectId.value))
const environments = computed(() => getEnvironments(projectId.value))
const connections = computed(() =>
  currentEnvironmentId.value ? getConnections(currentEnvironmentId.value) : [],
)
const filteredConnections = computed(() => {
  if (!searchQuery.value.trim()) return connections.value
  const q = searchQuery.value.toLowerCase()
  return connections.value.filter(c => {
    const host = String((c.config as Record<string, string>).host ?? '')
    return (
      c.name.toLowerCase().includes(q) ||
      host.toLowerCase().includes(q) ||
      c.connection_type.toLowerCase().includes(q) ||
      c.tags.some(t => t.toLowerCase().includes(q))
    )
  })
})
const selectedConnection = computed(() =>
  connections.value.find(c => c.id === selectedConnectionId.value) ?? null,
)
const currentEnv = computed(() =>
  environments.value.find(e => e.id === currentEnvironmentId.value),
)
const isProduction = computed(() => isProductionEnv(currentEnv.value?.name ?? ''))

async function onAddEnvironment() {
  if (!newEnvName.value.trim()) return
  await createEnvironment({ projectId: projectId.value, name: newEnvName.value.trim() })
  showNewEnvDialog.value = false
  newEnvName.value = ''
}

function onDeleteConnection(conn: Connection) {
  deleteConnTarget.value = conn
  showDeleteConnModal.value = true
}

async function onConfirmDeleteConnection() {
  if (deleteConnTarget.value && currentEnvironmentId.value) {
    await deleteConnection(deleteConnTarget.value.id, currentEnvironmentId.value)
  }
  showDeleteConnModal.value = false
  deleteConnTarget.value = null
}

async function onTestConnection(conn: Connection) {
  await testConnection(conn.id)
}

function onListKeydown(e: KeyboardEvent) {
  const list = filteredConnections.value
  if (!list.length) return
  if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return
  e.preventDefault()
  const idx = selectedConnectionId.value
    ? list.findIndex(c => c.id === selectedConnectionId.value)
    : -1
  const nextIdx = e.key === 'ArrowDown'
    ? (idx < list.length - 1 ? idx + 1 : 0)
    : (idx > 0 ? idx - 1 : list.length - 1)
  selectConnection(list[nextIdx].id)
}

// Keyboard shortcuts for this page
useShortcut({ key: 't', meta: true, shift: true, handler: () => {
  if (selectedConnection.value) onTestConnection(selectedConnection.value)
} })

useShortcut({ key: 'l', meta: true, handler: () => {
  if (selectedConnection.value) router.push(`/connection/${selectedConnection.value.id}`)
} })

// Cmd+1-9: switch environments by index
for (let i = 1; i <= 9; i++) {
  useShortcut({ key: String(i), meta: true, handler: () => {
    const env = environments.value[i - 1]
    if (env) currentEnvironmentId.value = env.id
  } })
}

async function onCopyUri(conn: Connection) {
  const host = (conn.config as Record<string, string>).host ?? 'localhost'
  const port = (conn.config as Record<string, string>).port
  const db = (conn.config as Record<string, string>).database
  const user = (conn.config as Record<string, string>).username
  const uri = `${conn.connection_type}://${user ? user + '@' : ''}${host}${port ? ':' + port : ''}${db ? '/' + db : ''}`
  await navigator.clipboard.writeText(uri)
}

function onCloneConnection(conn: Connection) {
  cloneTarget.value = conn
  showCloneModal.value = true
}

function onDiagnoseConnection(conn: Connection) {
  diagnosticsTarget.value = conn
  showDiagnosticsModal.value = true
}

const cloneTargetEnvId = ref('')
const { cloneConnection } = useTauri()
const toast = useToast()

async function onConfirmClone() {
  if (!cloneTarget.value || !cloneTargetEnvId.value) return
  try {
    const cloned = await cloneConnection(cloneTarget.value.id, cloneTargetEnvId.value)
    await loadConnections(cloneTargetEnvId.value)
    toast.add({ title: 'Connection cloned', description: `"${cloned.name}" created`, color: 'success' })
  } catch (e) {
    toast.add({ title: 'Clone failed', description: String(e), color: 'error' })
  }
  showCloneModal.value = false
  cloneTarget.value = null
  cloneTargetEnvId.value = ''
}
</script>

<template>
  <div class="flex flex-col h-full overflow-hidden">
    <!-- Project not found -->
    <div v-if="!project" class="flex-1 flex items-center justify-center">
      <div class="text-center">
        <UIcon name="i-lucide-folder-x" class="size-10 text-[var(--ui-text-dimmed)] mx-auto mb-3" />
        <p class="text-[var(--ui-text-muted)]">Project not found</p>
        <UButton class="mt-3" variant="ghost" @click="router.push('/')">Go home</UButton>
      </div>
    </div>

    <template v-else>
      <!-- Environment tabs -->
      <EnvironmentEnvironmentTabs
        v-model="currentEnvironmentId"
        :environments="environments"
        :project-id="projectId"
        @add-environment="showNewEnvDialog = true"
      />

      <!-- Main content: connection list + detail -->
      <div class="flex flex-1 overflow-hidden">
        <!-- Connection list -->
        <div class="w-72 flex flex-col border-r border-[var(--ui-border)] shrink-0 overflow-hidden">
          <!-- List header -->
          <div class="border-b border-[var(--ui-border)] bg-[var(--ui-bg-elevated)]">
            <div class="flex items-center justify-between px-3 py-2">
              <span class="text-xs font-medium text-[var(--ui-text-muted)]">Connections</span>
              <UButton
                icon="i-lucide-plus"
                size="xs"
                variant="ghost"
                color="neutral"
                @click="showConnectionForm = true"
              />
            </div>
            <div class="px-3 pb-2">
              <UInput
                v-model="searchQuery"
                placeholder="Search connections..."
                icon="i-lucide-search"
                size="xs"
              />
            </div>
          </div>

          <!-- Production warning -->
          <div v-if="isProduction" class="px-3 py-2 bg-red-500/10 border-b border-red-500/20 flex items-center gap-2">
            <UIcon name="i-lucide-shield-alert" class="size-3.5 text-red-500 shrink-0" />
            <span class="text-xs text-red-500 font-medium">PRODUCTION environment</span>
          </div>

          <!-- Connection cards -->
          <div
            class="flex-1 overflow-y-auto focus-visible:outline-none"
            tabindex="0"
            @keydown="onListKeydown"
          >
            <div v-if="!connections.length" class="py-8 px-3 text-center">
              <UIcon name="i-lucide-plug" class="size-8 text-[var(--ui-text-dimmed)] mx-auto mb-2" />
              <p class="text-xs font-medium text-[var(--ui-text-muted)]">No connections yet</p>
              <p class="text-xs text-[var(--ui-text-dimmed)] mt-1 mb-3">
                Supports PostgreSQL, MySQL, MongoDB, Redis, and more
              </p>
              <div class="flex items-center justify-center gap-2 mb-3 flex-wrap">
                <UTooltip v-for="db in Object.values(CONNECTION_TYPE_INFO).slice(0, 6)" :key="db.type" :text="db.label">
                  <UIcon :name="db.icon" class="size-4 opacity-50" :style="{ color: db.color }" />
                </UTooltip>
              </div>
              <UButton size="xs" variant="ghost" @click="showConnectionForm = true">
                Add connection
              </UButton>
            </div>

            <div v-else-if="!filteredConnections.length" class="py-8 text-center">
              <UIcon name="i-lucide-search" class="size-8 text-[var(--ui-text-dimmed)] mx-auto mb-2" />
              <p class="text-xs text-[var(--ui-text-muted)]">No matches for "{{ searchQuery }}"</p>
            </div>

            <ConnectionConnectionCard
              v-for="conn in filteredConnections"
              :key="conn.id"
              :connection="conn"
              :selected="selectedConnectionId === conn.id"
              :is-production="isProduction"
              @select="selectConnection(conn.id)"
              @test="onTestConnection"
              @delete="onDeleteConnection"
              @edit="(c) => { editConnection = c; showConnectionForm = true }"
              @clone="onCloneConnection"
              @open-query="router.push(`/connection/${conn.id}`)"
              @open-terminal="router.push(`/connection/${conn.id}?tab=terminal`)"
              @copy-uri="onCopyUri"
            />
          </div>

          <!-- Footer actions -->
          <div class="p-2 border-t border-[var(--ui-border)] flex gap-1">
            <UButton size="xs" variant="ghost" color="neutral" icon="i-lucide-plus" @click="showConnectionForm = true">
              Add
            </UButton>
            <UButton size="xs" variant="ghost" color="neutral" icon="i-lucide-clipboard" @click="() => {}">
              Paste
            </UButton>
            <UButton size="xs" variant="ghost" color="neutral" icon="i-lucide-folder-search" @click="() => {}">
              Scan
            </UButton>
          </div>
        </div>

        <!-- Detail panel -->
        <div class="flex-1 flex flex-col overflow-hidden">
          <div v-if="!selectedConnection" class="flex-1 flex items-center justify-center">
            <div class="text-center">
              <UIcon name="i-lucide-mouse-pointer-click" class="size-10 text-[var(--ui-text-dimmed)] mx-auto mb-3" />
              <p class="text-sm text-[var(--ui-text-muted)]">Select a connection to view details</p>
            </div>
          </div>

          <template v-else>
            <!-- Detail toolbar -->
            <div class="flex items-center justify-between px-4 py-2 border-b border-[var(--ui-border)] bg-[var(--ui-bg-elevated)] shrink-0">
              <div class="flex items-center gap-2">
                <span class="text-sm font-medium text-[var(--ui-text-highlighted)]">{{ selectedConnection.name }}</span>
                <ConnectionConnectionStatus :status="useConnection().getStatus(selectedConnection.id)" />
              </div>
              <div class="flex gap-1">
                <UButton size="xs" variant="outline" color="neutral" icon="i-lucide-zap" @click="onTestConnection(selectedConnection)">
                  Test
                </UButton>
                <UButton size="xs" variant="outline" color="neutral" icon="i-lucide-stethoscope" @click="onDiagnoseConnection(selectedConnection)">
                  Diagnose
                </UButton>
                <UButton size="xs" variant="outline" color="neutral" icon="i-lucide-terminal-square" @click="router.push(`/connection/${selectedConnection.id}`)">
                  Query
                </UButton>
                <UButton size="xs" variant="outline" color="neutral" icon="i-lucide-pencil" @click="editConnection = selectedConnection; showConnectionForm = true">
                  Edit
                </UButton>
              </div>
            </div>

            <!-- Connection details -->
            <div class="flex-1 overflow-y-auto p-4">
              <dl class="space-y-3 text-sm">
                <template v-for="(value, key) in selectedConnection.config" :key="key">
                  <div v-if="value" class="flex gap-3">
                    <dt class="w-24 text-[var(--ui-text-muted)] shrink-0 capitalize">{{ String(key) }}</dt>
                    <dd class="text-[var(--ui-text)] font-mono break-all">{{ String(value) }}</dd>
                  </div>
                </template>

                <div v-if="selectedConnection.ssl_config" class="flex gap-3">
                  <dt class="w-24 text-[var(--ui-text-muted)] shrink-0">SSL</dt>
                  <dd class="text-[var(--ui-text)]">{{ selectedConnection.ssl_config.mode ?? 'Enabled' }}</dd>
                </div>

                <div v-if="selectedConnection.tunnel_config" class="flex gap-3">
                  <dt class="w-24 text-[var(--ui-text-muted)] shrink-0">SSH Tunnel</dt>
                  <dd class="text-[var(--ui-text)]">
                    via {{ selectedConnection.tunnel_config.host }}
                  </dd>
                </div>

                <div v-if="selectedConnection.tags.length" class="flex gap-3">
                  <dt class="w-24 text-[var(--ui-text-muted)] shrink-0">Tags</dt>
                  <dd class="flex flex-wrap gap-1">
                    <UBadge
                      v-for="tag in selectedConnection.tags"
                      :key="tag"
                      :label="tag"
                      color="neutral"
                      variant="soft"
                      size="xs"
                    />
                  </dd>
                </div>

                <div v-if="selectedConnection.read_only" class="flex gap-3">
                  <dt class="w-24 text-[var(--ui-text-muted)] shrink-0">Mode</dt>
                  <dd class="flex items-center gap-1.5">
                    <UIcon name="i-lucide-lock" class="size-3.5 text-amber-500" />
                    <span class="text-amber-600 dark:text-amber-400 text-sm">Read-Only</span>
                  </dd>
                </div>
              </dl>
            </div>
          </template>
        </div>
      </div>
    </template>

    <!-- Connection Form Dialog -->
    <ConnectionConnectionForm
      v-if="currentEnvironmentId"
      v-model:open="showConnectionForm"
      :environment-id="currentEnvironmentId"
      :connection="editConnection"
      @created="(c) => { selectConnection(c.id); editConnection = null }"
      @updated="() => { showConnectionForm = false; editConnection = null }"
    />

    <!-- Delete connection confirmation modal -->
    <UModal v-model:open="showDeleteConnModal">
      <template #content>
        <div class="p-4 space-y-4">
          <div class="flex items-start gap-3">
            <UIcon name="i-lucide-trash-2" class="size-5 text-red-500 shrink-0 mt-0.5" />
            <div>
              <h3 class="font-semibold text-[var(--ui-text-highlighted)]">Delete "{{ deleteConnTarget?.name }}"?</h3>
              <p class="text-sm text-[var(--ui-text-muted)] mt-1">
                This will permanently delete the connection. This action cannot be undone.
              </p>
            </div>
          </div>
          <div class="flex justify-end gap-2">
            <UButton variant="ghost" color="neutral" @click="showDeleteConnModal = false">Cancel</UButton>
            <UButton color="error" @click="onConfirmDeleteConnection">Delete</UButton>
          </div>
        </div>
      </template>
    </UModal>

    <!-- Diagnostics modal -->
    <ConnectionConnectionDiagnostics
      v-if="diagnosticsTarget"
      v-model:open="showDiagnosticsModal"
      :connection-id="diagnosticsTarget.id"
      :connection-name="diagnosticsTarget.name"
    />

    <!-- Clone connection modal -->
    <UModal v-model:open="showCloneModal">
      <template #content>
        <div class="p-4 space-y-4">
          <h3 class="font-semibold text-[var(--ui-text-highlighted)]">Clone "{{ cloneTarget?.name }}" to...</h3>
          <UFormField label="Target environment">
            <USelect
              v-model="cloneTargetEnvId"
              :items="environments.map(e => ({ label: e.name, value: e.id }))"
              placeholder="Select environment"
            />
          </UFormField>
          <div class="flex justify-end gap-2">
            <UButton variant="ghost" color="neutral" @click="showCloneModal = false">Cancel</UButton>
            <UButton :disabled="!cloneTargetEnvId" @click="onConfirmClone">Clone</UButton>
          </div>
        </div>
      </template>
    </UModal>

    <!-- New environment dialog -->
    <UModal v-model:open="showNewEnvDialog">
      <template #content>
        <div class="p-4 space-y-3">
          <h3 class="font-semibold text-[var(--ui-text-highlighted)]">New Environment</h3>
          <UFormField label="Name">
            <UInput v-model="newEnvName" placeholder="staging" autofocus @keydown.enter="onAddEnvironment" />
          </UFormField>
          <div class="flex justify-end gap-2">
            <UButton variant="ghost" color="neutral" @click="showNewEnvDialog = false">Cancel</UButton>
            <UButton @click="onAddEnvironment">Create</UButton>
          </div>
        </div>
      </template>
    </UModal>
  </div>
</template>
