import { invoke } from '@tauri-apps/api/core'
import type { Project, CreateProject, UpdateProject, Environment, CreateEnvironment, UpdateEnvironment } from '~/types/project'
import type { Connection, CreateConnection, UpdateConnection, ConnectionTestResult, ConfigField, ConnectionType } from '~/types/connection'
import type { QueryResult, QueryHistory, SavedQuery, CreateSavedQuery, DiagnosticStep } from '~/types/query'
import type { ScanResult, DetectedConnectionInfo } from '~/types/scanner'
import type { ImportResult } from '~/types/import-export'

export function useTauri() {
  // Projects
  const listProjects = () => invoke<Project[]>('list_projects')
  const getProject = (id: string) => invoke<Project>('get_project', { id })
  const createProject = (args: CreateProject) => invoke<Project>('create_project', args)
  const updateProject = (id: string, args: UpdateProject) => invoke<Project>('update_project', { id, ...args })
  const deleteProject = (id: string) => invoke<void>('delete_project', { id })

  // Environments
  const listEnvironments = (projectId: string) => invoke<Environment[]>('list_environments', { projectId })
  const createEnvironment = (args: CreateEnvironment) => invoke<Environment>('create_environment', args)
  const updateEnvironment = (id: string, args: UpdateEnvironment) => invoke<Environment>('update_environment', { id, ...args })
  const deleteEnvironment = (id: string) => invoke<void>('delete_environment', { id })

  // Connections
  const listConnections = (environmentId: string) => invoke<Connection[]>('list_connections', { environmentId })
  const getConnection = (id: string) => invoke<Connection>('get_connection', { id })
  const createConnection = (args: CreateConnection) => invoke<Connection>('create_connection', args)
  const updateConnection = (id: string, args: UpdateConnection) => invoke<Connection>('update_connection', { id, ...args })
  const deleteConnection = (id: string) => invoke<void>('delete_connection', { id })
  const testConnection = (id: string) => invoke<ConnectionTestResult>('test_connection', { id })
  const testConnectionConfig = (connectionType: ConnectionType, config: Record<string, unknown>) =>
    invoke<ConnectionTestResult>('test_connection_config', { connectionType, config })
  const searchConnections = (query: string, projectId?: string) =>
    invoke<Connection[]>('search_connections', { query, projectId: projectId ?? null })
  const cloneConnection = (connectionId: string, targetEnvironmentId: string, newName?: string) =>
    invoke<Connection>('clone_connection', { connectionId, targetEnvironmentId, newName: newName ?? null })
  const diagnoseConnection = (connectionId: string) =>
    invoke<DiagnosticStep[]>('diagnose_connection', { connectionId })
  const quickConnect = (connectionType: ConnectionType, config: Record<string, unknown>, name?: string) =>
    invoke<{ connection_id: string; project_id: string; environment_id: string }>('quick_connect', {
      connectionType,
      config,
      name: name ?? null,
    })
  const storeCredential = (connectionId: string, secret: string) =>
    invoke<void>('store_credential', { connectionId, secret })
  const getDriverSchema = (driverType: string) => invoke<ConfigField[]>('get_driver_schema', { driverType })

  // Queries
  const executeQuery = (connectionId: string, query: string) =>
    invoke<QueryResult>('execute_query', { connectionId, query })
  const getQueryHistory = (connectionId: string, limit?: number) =>
    invoke<QueryHistory[]>('get_query_history', { connectionId, limit })
  const createSavedQuery = (args: CreateSavedQuery) => invoke<SavedQuery>('create_saved_query', args)
  const listSavedQueries = (projectId: string) => invoke<SavedQuery[]>('list_saved_queries', { projectId })
  const deleteSavedQuery = (id: string) => invoke<void>('delete_saved_query', { id })

  // Tunnels
  const startTunnel = (connectionId: string) => invoke<void>('start_tunnel', { connectionId })
  const stopTunnel = (connectionId: string) => invoke<void>('stop_tunnel', { connectionId })
  const getTunnelStatus = (connectionId: string) => invoke<Record<string, unknown>>('get_tunnel_status', { connectionId })
  const listTunnels = () => invoke<Record<string, unknown>[]>('list_tunnels')

  // Scan
  const scanDirectory = (path: string) => invoke<ScanResult>('scan_directory', { path })
  const scanFile = (path: string) => invoke<ScanResult>('scan_file', { path })
  const parseConnectionUri = (uri: string) => invoke<DetectedConnectionInfo>('parse_connection_uri', { uri })

  // Settings
  const getSetting = (key: string) => invoke<string | null>('get_setting', { key })
  const setSetting = (key: string, value: string) => invoke<void>('set_setting', { key, value })
  const getAllSettings = () => invoke<Record<string, string>>('get_all_settings')

  // Import / Export
  const exportProjects = (projectIds: string[], includeCredentials: boolean, password?: string) =>
    invoke<number[]>('export_projects', { projectIds, includeCredentials, password })
  const importProjects = (data: number[], password?: string) =>
    invoke<ImportResult>('import_projects', { data, password })
  const exportJson = (projectIds: string[]) => invoke<string>('export_json', { projectIds })
  const importJson = (json: string) => invoke<ImportResult>('import_json', { json })

  return {
    listProjects,
    getProject,
    createProject,
    updateProject,
    deleteProject,
    listEnvironments,
    createEnvironment,
    updateEnvironment,
    deleteEnvironment,
    listConnections,
    getConnection,
    createConnection,
    updateConnection,
    deleteConnection,
    testConnection,
    testConnectionConfig,
    searchConnections,
    cloneConnection,
    diagnoseConnection,
    quickConnect,
    storeCredential,
    getDriverSchema,
    executeQuery,
    getQueryHistory,
    createSavedQuery,
    listSavedQueries,
    deleteSavedQuery,
    scanDirectory,
    scanFile,
    parseConnectionUri,
    getSetting,
    setSetting,
    getAllSettings,
    exportProjects,
    importProjects,
    exportJson,
    importJson,
    startTunnel,
    stopTunnel,
    getTunnelStatus,
    listTunnels,
  }
}
