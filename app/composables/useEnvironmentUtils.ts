import { getEnvironmentColor, isProductionEnv } from '~/utils/connections'

export function useEnvironmentUtils() {
  return { getEnvironmentColor, isProductionEnv }
}
