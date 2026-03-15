export type ExportFormat = 'devbox' | 'json' | 'yaml' | 'env'

export interface ExportOptions {
  format: ExportFormat
  projectIds: string[]
  includeCredentials: boolean
  includeSshKeys: boolean
  includeSavedQueries: boolean
  password?: string
}

export interface ImportProjectPreview {
  name: string
  environment_count: number
  connection_count: number
  exists: boolean
}

export interface ImportPreview {
  projects: ImportProjectPreview[]
  total_connections: number
  format: ExportFormat
  has_credentials: boolean
}

export type ConflictResolution = 'skip' | 'overwrite' | 'rename'

export interface ImportResult {
  imported: number
  skipped: number
  errors: string[]
}
