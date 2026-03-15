import type { ConnectionType } from './connection'

export type ConfidenceLevel = 'high' | 'medium' | 'low'

export interface DetectedConnectionInfo {
  connection_type: ConnectionType
  name: string
  config: Record<string, unknown>
  confidence: ConfidenceLevel
  source_key?: string
}

export interface ScanEnvironment {
  name: string
  file_name: string
  connections: DetectedConnectionWithSelection[]
}

export interface DetectedConnectionWithSelection extends DetectedConnectionInfo {
  selected: boolean
}

export interface ScanResult {
  path: string
  environments: ScanEnvironment[]
  total_connections: number
}
