export interface ColumnInfo {
  name: string
  data_type: string
}

export interface QueryResult {
  columns: ColumnInfo[]
  rows: unknown[][]
  row_count: number
  duration_ms: number
}

export interface QueryHistory {
  id: string
  connection_id: string
  query_text: string
  executed_at: string
  duration_ms: number | null
  row_count: number | null
  status: 'success' | 'error'
}

export interface SavedQuery {
  id: string
  project_id: string
  connection_type: string
  name: string
  query_text: string
  description: string | null
  created_at: string
  updated_at: string
}

export interface CreateSavedQuery {
  projectId: string
  connectionType: string
  name: string
  queryText: string
  description?: string
}

export type DiagnosticStatus = 'pass' | 'fail' | 'skip'

export interface DiagnosticStep {
  name: string
  status: DiagnosticStatus
  detail: string | null
  hint: string | null
}
