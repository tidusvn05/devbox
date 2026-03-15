<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'

const route = useRoute()
const router = useRouter()

const connectionId = computed(() => route.params.id as string)
const activeTab = ref((route.query.tab as string) ?? 'query')

// Page-level keyboard shortcuts
useShortcut({ key: 'w', meta: true, handler: () => router.back() })
useShortcut({ key: 't', meta: true, handler: () => { activeTab.value = activeTab.value === 'query' ? 'terminal' : 'query' } })

const tauri = useTauri()
const { executeQuery, queryHistory, currentResult, isExecuting, loadHistory } = useQuery()
const { getStatus } = useConnection()
const { isProductionEnv } = useEnvironmentUtils()

const connection = ref<import('~/types/connection').Connection | null>(null)
const environment = ref<import('~/types/project').Environment | null>(null)
const project = ref<import('~/types/project').Project | null>(null)

const queryText = ref('')
const showConfirmDialog = ref(false)
const confirmDbName = ref('')
const pendingQuery = ref('')

onMounted(async () => {
  try {
    connection.value = await tauri.getConnection(connectionId.value)
    await loadHistory(connectionId.value)
  } catch (e) {
    // Connection not found
  }
})

const status = computed(() => getStatus(connectionId.value))
const history = computed(() => queryHistory.value[connectionId.value] ?? [])
const isProduction = computed(() => isProductionEnv(environment.value?.name ?? ''))

const DESTRUCTIVE = /^\s*(DROP|DELETE\s+FROM|TRUNCATE|ALTER\s+TABLE)\b/i

async function onExecute(query: string) {
  if (!query.trim() || !connection.value) return

  if (isProduction.value && DESTRUCTIVE.test(query)) {
    pendingQuery.value = query
    showConfirmDialog.value = true
    return
  }

  await executeQuery(connectionId.value, query)
}

async function onConfirmDestructive() {
  const dbName = (connection.value?.config as Record<string, string>)?.database ?? ''
  if (confirmDbName.value !== dbName) return
  showConfirmDialog.value = false
  confirmDbName.value = ''
  await executeQuery(connectionId.value, pendingQuery.value)
  pendingQuery.value = ''
}

const tabs = [
  { label: 'Query', value: 'query', icon: 'i-lucide-terminal-square' },
  { label: 'Terminal', value: 'terminal', icon: 'i-lucide-terminal' },
]

const breadcrumb = computed(() => {
  const parts: string[] = []
  if (project.value) parts.push(project.value.name)
  if (environment.value) parts.push(environment.value.name)
  if (connection.value) parts.push(connection.value.name)
  return parts
})
</script>

<template>
  <div class="flex flex-col h-full overflow-hidden">
    <!-- Breadcrumb -->
    <div class="flex items-center gap-1 px-4 py-2 border-b border-[var(--ui-border)] bg-[var(--ui-bg-elevated)] shrink-0">
      <button class="text-xs text-[var(--ui-text-muted)] hover:text-[var(--ui-text)]" @click="router.back()">
        <UIcon name="i-lucide-arrow-left" class="size-3.5" />
      </button>
      <template v-for="(part, i) in breadcrumb" :key="i">
        <UIcon v-if="i > 0" name="i-lucide-chevron-right" class="size-3 text-[var(--ui-text-dimmed)]" />
        <span class="text-xs" :class="i === breadcrumb.length - 1 ? 'text-[var(--ui-text-highlighted)] font-medium' : 'text-[var(--ui-text-muted)]'">
          {{ part }}
        </span>
      </template>

      <div class="ml-auto flex items-center gap-2">
        <ConnectionConnectionStatus :status="status" />
        <UBadge v-if="isProduction" label="PRODUCTION" color="error" variant="subtle" size="xs" />
      </div>
    </div>

    <!-- Not found -->
    <div v-if="!connection" class="flex-1 flex items-center justify-center">
      <div class="text-center">
        <UIcon name="i-lucide-plug-zap" class="size-10 text-[var(--ui-text-dimmed)] mx-auto mb-3" />
        <p class="text-[var(--ui-text-muted)]">Connection not found</p>
      </div>
    </div>

    <template v-else>
      <!-- Tabs -->
      <div class="flex items-center border-b border-[var(--ui-border)] px-2 pt-1 bg-[var(--ui-bg-elevated)] shrink-0">
        <button
          v-for="tab in tabs"
          :key="tab.value"
          :class="[
            'flex items-center gap-1.5 px-3 py-1.5 text-sm font-medium rounded-t-lg transition-colors border-b-2 -mb-px',
            activeTab === tab.value
              ? 'border-[var(--ui-primary)] text-[var(--ui-primary)]'
              : 'border-transparent text-[var(--ui-text-muted)] hover:text-[var(--ui-text)]',
          ]"
          @click="activeTab = tab.value"
        >
          <UIcon :name="tab.icon" class="size-3.5" />
          {{ tab.label }}
        </button>
      </div>

      <!-- Query tab -->
      <div v-if="activeTab === 'query'" class="flex-1 flex flex-col overflow-hidden">
        <!-- Query editor (40%) -->
        <div class="shrink-0" style="height: 40%">
          <QueryQueryEditor
            v-model="queryText"
            :connection-id="connectionId"
            :connection-type="connection.connection_type"
            :is-production="isProduction"
            :loading="isExecuting"
            @execute="onExecute"
          />
        </div>

        <!-- Results (40%) -->
        <div class="border-t border-[var(--ui-border)]" style="height: 35%">
          <QueryQueryResults :result="currentResult" :loading="isExecuting" />
        </div>

        <!-- History (20%) -->
        <div class="border-t border-[var(--ui-border)]" style="height: 25%">
          <QueryQueryHistory
            :history="history"
            :connection-id="connectionId"
            @rerun="(q) => { queryText = q; onExecute(q) }"
          />
        </div>
      </div>

      <!-- Terminal tab -->
      <div v-else-if="activeTab === 'terminal'" class="flex-1 overflow-hidden">
        <TerminalEmbeddedTerminal :connection-id="connectionId" />
      </div>
    </template>

    <!-- Destructive query confirmation dialog -->
    <UModal v-model:open="showConfirmDialog">
      <template #content>
        <div class="p-4 space-y-4">
          <div class="flex items-start gap-3">
            <UIcon name="i-lucide-shield-alert" class="size-5 text-red-500 shrink-0 mt-0.5" />
            <div>
              <h3 class="font-semibold text-[var(--ui-text-highlighted)]">Destructive query on PRODUCTION</h3>
              <p class="text-sm text-[var(--ui-text-muted)] mt-1">
                You are about to execute a destructive query on a PRODUCTION database.
                Type the database name to confirm.
              </p>
            </div>
          </div>

          <div class="bg-[var(--ui-bg-elevated)] rounded-lg p-3 font-mono text-xs text-[var(--ui-text)] max-h-24 overflow-auto">
            {{ pendingQuery }}
          </div>

          <UFormField :label="`Type database name to confirm: ${(connection?.config as Record<string, string>)?.database ?? ''}`">
            <UInput v-model="confirmDbName" :placeholder="(connection?.config as Record<string, string>)?.database ?? 'database'" />
          </UFormField>

          <div class="flex justify-end gap-2">
            <UButton variant="ghost" color="neutral" @click="showConfirmDialog = false; pendingQuery = ''">Cancel</UButton>
            <UButton
              color="error"
              :disabled="confirmDbName !== ((connection?.config as Record<string, string>)?.database ?? '')"
              @click="onConfirmDestructive"
            >
              Execute anyway
            </UButton>
          </div>
        </div>
      </template>
    </UModal>
  </div>
</template>
