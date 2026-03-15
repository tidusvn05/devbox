import { ref, computed } from 'vue'
import type { Connection, CreateConnection, UpdateConnection, ConnectionStatus, ConnectionTestResult } from '~/types/connection'

// Module-level singletons
const connections = ref<Record<string, Connection[]>>({}) // keyed by environmentId
const connectionStatuses = ref<Record<string, ConnectionStatus>>({}) // keyed by connectionId
const connectionLatencies = ref<Record<string, number>>({}) // ms
const selectedConnectionId = ref<string | null>(null)
const loadedEnvironments = ref<Set<string>>(new Set())

export function useConnection() {
  const tauri = useTauri()
  const toast = useToast()

  async function loadConnections(environmentId: string) {
    try {
      connections.value[environmentId] = await tauri.listConnections(environmentId)
      loadedEnvironments.value.add(environmentId)
    } catch (e) {
      toast.add({ title: 'Error loading connections', description: String(e), color: 'error' })
    }
  }

  async function createConnection(args: CreateConnection): Promise<Connection | null> {
    try {
      const conn = await tauri.createConnection(args)
      if (!connections.value[args.environmentId]) connections.value[args.environmentId] = []
      connections.value[args.environmentId].push(conn)
      connectionStatuses.value[conn.id] = 'disconnected'
      return conn
    } catch (e) {
      toast.add({ title: 'Error creating connection', description: String(e), color: 'error' })
      return null
    }
  }

  async function updateConnection(id: string, environmentId: string, args: UpdateConnection): Promise<Connection | null> {
    try {
      const conn = await tauri.updateConnection(id, args)
      if (connections.value[environmentId]) {
        const idx = connections.value[environmentId].findIndex(c => c.id === id)
        if (idx !== -1) connections.value[environmentId][idx] = conn
      }
      return conn
    } catch (e) {
      toast.add({ title: 'Error updating connection', description: String(e), color: 'error' })
      return null
    }
  }

  async function deleteConnection(id: string, environmentId: string): Promise<boolean> {
    try {
      await tauri.deleteConnection(id)
      if (connections.value[environmentId]) {
        connections.value[environmentId] = connections.value[environmentId].filter(c => c.id !== id)
      }
      delete connectionStatuses.value[id]
      delete connectionLatencies.value[id]
      if (selectedConnectionId.value === id) selectedConnectionId.value = null
      return true
    } catch (e) {
      toast.add({ title: 'Error deleting connection', description: String(e), color: 'error' })
      return false
    }
  }

  async function testConnection(id: string): Promise<ConnectionTestResult | null> {
    connectionStatuses.value[id] = 'testing'
    try {
      const result = await tauri.testConnection(id)
      connectionStatuses.value[id] = result.success ? 'connected' : 'error'
      if (result.latency_ms != null) connectionLatencies.value[id] = result.latency_ms
      return result
    } catch (e) {
      connectionStatuses.value[id] = 'error'
      toast.add({ title: 'Connection test failed', description: String(e), color: 'error' })
      return null
    }
  }

  function getConnections(environmentId: string): Connection[] {
    return connections.value[environmentId] ?? []
  }

  function getStatus(connectionId: string): ConnectionStatus {
    return connectionStatuses.value[connectionId] ?? 'disconnected'
  }

  function getLatency(connectionId: string): number | null {
    return connectionLatencies.value[connectionId] ?? null
  }

  function selectConnection(id: string | null) {
    selectedConnectionId.value = id
  }

  function getSelectedConnection(environmentId: string): Connection | null {
    if (!selectedConnectionId.value) return null
    return connections.value[environmentId]?.find(c => c.id === selectedConnectionId.value) ?? null
  }

  const activeConnectionCount = computed(() => {
    return Object.values(connectionStatuses.value).filter(s => s === 'connected').length
  })

  return {
    connections,
    connectionStatuses,
    connectionLatencies,
    selectedConnectionId,
    activeConnectionCount,
    loadConnections,
    createConnection,
    updateConnection,
    deleteConnection,
    testConnection,
    getConnections,
    getStatus,
    getLatency,
    selectConnection,
    getSelectedConnection,
  }
}
