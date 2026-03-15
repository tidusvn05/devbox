/**
 * Clipboard paste content detection utility.
 * Identifies what type of content the user pasted so the UI can react accordingly.
 */

export enum PasteContentType {
  ConnectionUri = "connection_uri",
  EnvContent = "env_content",
  JsonConfig = "json_config",
  Unknown = "unknown",
}

export interface PasteDetectionResult {
  type: PasteContentType;
  /** For ConnectionUri: the detected driver type (e.g. "postgres", "redis") */
  connectionType?: string;
}

const URI_SCHEMES: Record<string, string> = {
  postgres: "postgres",
  postgresql: "postgres",
  mysql: "mysql",
  mariadb: "mysql",
  mongodb: "mongodb",
  "mongodb+srv": "mongodb",
  redis: "redis",
  rediss: "redis",
  amqp: "amqp",
  amqps: "amqp",
  nats: "nats",
  kafka: "kafka",
  s3: "s3",
  http: "elasticsearch",
  https: "elasticsearch",
  smtp: "smtp",
  smtps: "smtp",
  sqlite: "sqlite",
  file: "sqlite",
  memcached: "memcached",
};

/** Detect the type of content pasted by the user. */
export function detectPasteContent(text: string): PasteDetectionResult {
  const trimmed = text.trim();

  if (!trimmed) {
    return { type: PasteContentType.Unknown };
  }

  // Check for URI pattern first (scheme://...)
  const uriMatch = trimmed.match(/^([a-z][a-z0-9+\-.]*):\/\//i);
  if (uriMatch) {
    const scheme = uriMatch[1].toLowerCase();
    const connectionType = URI_SCHEMES[scheme];
    if (connectionType) {
      return { type: PasteContentType.ConnectionUri, connectionType };
    }
  }

  // Check for JSON
  if (trimmed.startsWith("{") || trimmed.startsWith("[")) {
    try {
      JSON.parse(trimmed);
      return { type: PasteContentType.JsonConfig };
    } catch {
      // Not valid JSON
    }
  }

  // Check for .env content (KEY=VALUE lines)
  const lines = trimmed.split("\n").filter((l) => l.trim() && !l.startsWith("#"));
  const envLinePattern = /^[A-Z_][A-Z0-9_]*\s*=\s*.+$/i;
  const envLines = lines.filter((l) => envLinePattern.test(l.trim()));

  if (envLines.length > 0 && envLines.length >= lines.length * 0.7) {
    return { type: PasteContentType.EnvContent };
  }

  return { type: PasteContentType.Unknown };
}
