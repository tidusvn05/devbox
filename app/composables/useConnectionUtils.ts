import {
  getConnectionIcon,
  getConnectionColor,
  getConnectionDisplayName,
  formatLatency,
} from '~/utils/connections'

export function useConnectionUtils() {
  return { getConnectionIcon, getConnectionColor, getConnectionDisplayName, formatLatency }
}
