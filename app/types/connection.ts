export type ConnectionType =
  | 'postgres'
  | 'mysql'
  | 'sqlite'
  | 'mongodb'
  | 'redis'
  | 'elasticsearch'
  | 's3'
  | 'amqp'
  | 'kafka'
  | 'nats'
  | 'smtp'
  | 'memcached'

export interface SslConfig {
  mode?: 'disable' | 'require' | 'verify-ca' | 'verify-full'
  ca_cert?: string
  client_cert?: string
  client_key?: string
}

export interface TunnelConfig {
  host: string
  port: number
  username: string
  auth_type: 'key' | 'password' | 'agent'
  key_path?: string
  password?: string
}

export interface ProxyConfig {
  host: string
  port: number
  proxy_type: 'http' | 'socks5'
  username?: string
  password?: string
}

export type ConnectionConfigValue = string | number | boolean | null

export interface Connection {
  id: string
  environment_id: string
  name: string
  connection_type: ConnectionType
  config: Record<string, ConnectionConfigValue>
  credential_ref: string | null
  tunnel_config: TunnelConfig | null
  ssl_config: SslConfig | null
  proxy_config: ProxyConfig | null
  tags: string[]
  sort_order: number
  read_only: boolean
  created_at: string
  updated_at: string
  last_connected_at: string | null
}

export interface CreateConnection {
  environmentId: string
  name: string
  connectionType: ConnectionType
  config: Record<string, ConnectionConfigValue>
  credentialRef?: string
  tunnelConfig?: TunnelConfig
  sslConfig?: SslConfig
  proxyConfig?: ProxyConfig
  tags?: string[]
  readOnly?: boolean
}

export interface UpdateConnection {
  name?: string
  config?: Record<string, ConnectionConfigValue>
  credentialRef?: string
  tunnelConfig?: TunnelConfig | null
  sslConfig?: SslConfig | null
  proxyConfig?: ProxyConfig | null
  tags?: string[]
  sort_order?: number
  readOnly?: boolean
  pinned?: boolean
}

export interface ConnectionTestResult {
  success: boolean
  latency_ms: number | null
  server_version: string | null
  error: string | null
}

export type ConnectionStatus = 'connected' | 'disconnected' | 'testing' | 'error'

export interface ConfigField {
  name: string
  label: string
  field_type: string
  required: boolean
  default?: unknown
  placeholder?: string
  help?: string
}

export interface ConnectionTypeInfo {
  type: ConnectionType
  label: string
  icon: string
  color: string
  defaultPort?: number
}

export const CONNECTION_TYPE_INFO: Record<ConnectionType, ConnectionTypeInfo> = {
  postgres: { type: 'postgres', label: 'PostgreSQL', icon: 'i-lucide-database', color: '#336791', defaultPort: 5432 },
  mysql: { type: 'mysql', label: 'MySQL', icon: 'i-lucide-database', color: '#4479A1', defaultPort: 3306 },
  sqlite: { type: 'sqlite', label: 'SQLite', icon: 'i-lucide-file-database', color: '#003B57' },
  mongodb: { type: 'mongodb', label: 'MongoDB', icon: 'i-lucide-leaf', color: '#47A248', defaultPort: 27017 },
  redis: { type: 'redis', label: 'Redis', icon: 'i-lucide-zap', color: '#DC382D', defaultPort: 6379 },
  elasticsearch: { type: 'elasticsearch', label: 'Elasticsearch', icon: 'i-lucide-search', color: '#FEC514', defaultPort: 9200 },
  s3: { type: 's3', label: 'S3 / R2', icon: 'i-lucide-archive', color: '#FF9900' },
  amqp: { type: 'amqp', label: 'RabbitMQ', icon: 'i-lucide-rabbit', color: '#FF6600', defaultPort: 5672 },
  kafka: { type: 'kafka', label: 'Kafka', icon: 'i-lucide-activity', color: '#231F20', defaultPort: 9092 },
  nats: { type: 'nats', label: 'NATS', icon: 'i-lucide-radio', color: '#27AAE1', defaultPort: 4222 },
  smtp: { type: 'smtp', label: 'SMTP', icon: 'i-lucide-mail', color: '#4A90D9', defaultPort: 587 },
  memcached: { type: 'memcached', label: 'Memcached', icon: 'i-lucide-server', color: '#7B7B7B', defaultPort: 11211 },
}
