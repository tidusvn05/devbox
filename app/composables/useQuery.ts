import { ref } from 'vue'
import type { QueryResult, QueryHistory, SavedQuery, CreateSavedQuery } from '~/types/query'

// Module-level singletons
const queryHistory = ref<Record<string, QueryHistory[]>>({}) // keyed by connectionId
const savedQueries = ref<Record<string, SavedQuery[]>>({}) // keyed by projectId
const currentResult = ref<QueryResult | null>(null)
const isExecuting = ref(false)

export function useQuery() {
  const tauri = useTauri()
  const toast = useToast()

  async function executeQuery(
    connectionId: string,
    query: string,
  ): Promise<QueryResult | null> {
    isExecuting.value = true
    currentResult.value = null
    try {
      const result = await tauri.executeQuery(connectionId, query)
      currentResult.value = result
      // Prepend to history
      const entry: QueryHistory = {
        id: crypto.randomUUID(),
        connection_id: connectionId,
        query_text: query,
        executed_at: new Date().toISOString(),
        duration_ms: result.duration_ms,
        row_count: result.row_count,
        status: 'success',
      }
      if (!queryHistory.value[connectionId]) queryHistory.value[connectionId] = []
      queryHistory.value[connectionId].unshift(entry)
      return result
    } catch (e) {
      const entry: QueryHistory = {
        id: crypto.randomUUID(),
        connection_id: connectionId,
        query_text: query,
        executed_at: new Date().toISOString(),
        duration_ms: null,
        row_count: null,
        status: 'error',
      }
      if (!queryHistory.value[connectionId]) queryHistory.value[connectionId] = []
      queryHistory.value[connectionId].unshift(entry)
      toast.add({ title: 'Query error', description: String(e), color: 'error' })
      return null
    } finally {
      isExecuting.value = false
    }
  }

  async function loadHistory(connectionId: string) {
    try {
      queryHistory.value[connectionId] = await tauri.getQueryHistory(connectionId, 100)
    } catch {
      // silent
    }
  }

  async function loadSavedQueries(projectId: string) {
    try {
      savedQueries.value[projectId] = await tauri.listSavedQueries(projectId)
    } catch {
      // silent
    }
  }

  async function saveQuery(args: CreateSavedQuery): Promise<SavedQuery | null> {
    try {
      const q = await tauri.createSavedQuery(args)
      if (!savedQueries.value[args.projectId]) savedQueries.value[args.projectId] = []
      savedQueries.value[args.projectId].push(q)
      return q
    } catch (e) {
      toast.add({ title: 'Error saving query', description: String(e), color: 'error' })
      return null
    }
  }

  async function deleteSavedQuery(id: string, projectId: string) {
    try {
      await tauri.deleteSavedQuery(id)
      if (savedQueries.value[projectId]) {
        savedQueries.value[projectId] = savedQueries.value[projectId].filter(q => q.id !== id)
      }
    } catch (e) {
      toast.add({ title: 'Error deleting saved query', description: String(e), color: 'error' })
    }
  }

  return {
    queryHistory,
    savedQueries,
    currentResult,
    isExecuting,
    executeQuery,
    loadHistory,
    loadSavedQueries,
    saveQuery,
    deleteSavedQuery,
  }
}
