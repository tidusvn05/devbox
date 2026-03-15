import { formatRelativeTime, formatLatency, formatBytes } from '~/utils/connections'

export function useUtils() {
  return { formatRelativeTime, formatLatency, formatBytes }
}
