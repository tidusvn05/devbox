import type { ConnectionType } from '~/types/connection'

export function getEnvironmentColor(name: string): string {
  const lower = name.toLowerCase()
  if (lower === 'local' || lower === 'development' || lower === 'dev') return '#22c55e'
  if (lower === 'staging' || lower === 'stage') return '#f59e0b'
  if (lower === 'production' || lower === 'prod') return '#ef4444'
  return '#3b82f6'
}

export function isProductionEnv(name: string): boolean {
  return /^prod(uction)?$/i.test(name)
}

export function getEnvironmentLabel(name: string): string {
  return name.charAt(0).toUpperCase() + name.slice(1)
}

export function formatLatency(ms: number | null): string {
  if (ms == null) return '--'
  if (ms < 1000) return `${ms}ms`
  return `${(ms / 1000).toFixed(1)}s`
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`
}

export function formatRelativeTime(dateStr: string): string {
  const date = new Date(dateStr)
  const now = new Date()
  const diff = now.getTime() - date.getTime()
  const minutes = Math.floor(diff / 60000)
  if (minutes < 1) return 'just now'
  if (minutes < 60) return `${minutes}m ago`
  const hours = Math.floor(minutes / 60)
  if (hours < 24) return `${hours}h ago`
  const days = Math.floor(hours / 24)
  return `${days}d ago`
}

export function getConnectionDisplayName(type: ConnectionType): string {
  const names: Record<ConnectionType, string> = {
    postgres: 'PostgreSQL',
    mysql: 'MySQL',
    sqlite: 'SQLite',
    mongodb: 'MongoDB',
    redis: 'Redis',
    elasticsearch: 'Elasticsearch',
    s3: 'S3 / R2',
    amqp: 'RabbitMQ / AMQP',
    kafka: 'Kafka',
    nats: 'NATS',
    smtp: 'SMTP',
    memcached: 'Memcached',
  }
  return names[type] ?? type
}

export function getConnectionIcon(type: ConnectionType): string {
  const icons: Record<ConnectionType, string> = {
    postgres: 'i-lucide-database',
    mysql: 'i-lucide-database',
    sqlite: 'i-lucide-file',
    mongodb: 'i-lucide-leaf',
    redis: 'i-lucide-zap',
    elasticsearch: 'i-lucide-search',
    s3: 'i-lucide-archive',
    amqp: 'i-lucide-rabbit',
    kafka: 'i-lucide-activity',
    nats: 'i-lucide-radio',
    smtp: 'i-lucide-mail',
    memcached: 'i-lucide-server',
  }
  return icons[type] ?? 'i-lucide-plug'
}

export function getConnectionColor(type: ConnectionType): string {
  const colors: Record<ConnectionType, string> = {
    postgres: '#336791',
    mysql: '#4479A1',
    sqlite: '#003B57',
    mongodb: '#47A248',
    redis: '#DC382D',
    elasticsearch: '#FEC514',
    s3: '#FF9900',
    amqp: '#FF6600',
    kafka: '#231F20',
    nats: '#27AAE1',
    smtp: '#4A90D9',
    memcached: '#7B7B7B',
  }
  return colors[type] ?? '#6366f1'
}
