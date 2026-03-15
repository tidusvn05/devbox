use std::path::Path;

use crate::models::ConnectionType;
use super::{ConfigParser, DetectedConnection, parse_uri};

pub struct DjangoSettingsParser;

impl ConfigParser for DjangoSettingsParser {
    fn name(&self) -> &str { "django-settings" }

    fn can_parse(&self, path: &Path) -> bool {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        name == "settings.py"
    }

    fn parse(&self, path: &Path, content: &str) -> Result<Vec<DetectedConnection>, String> {
        let source = path.to_string_lossy().to_string();
        let env = "default".to_string();
        let mut connections = Vec::new();

        if let Some(databases_block) = extract_python_dict(content, "DATABASES") {
            connections.extend(parse_databases(&databases_block, &source, &env));
        }

        if let Some(caches_block) = extract_python_dict(content, "CACHES") {
            connections.extend(parse_caches(&caches_block, &source, &env));
        }

        Ok(connections)
    }
}

/// Extract a top-level Python dict assignment like `DATABASES = { ... }`
fn extract_python_dict(content: &str, var_name: &str) -> Option<String> {
    let pattern = format!("{} =", var_name);
    let alt_pattern = format!("{}=", var_name);

    let start_pos = content.find(&pattern)
        .or_else(|| content.find(&alt_pattern))?;

    let after_eq = &content[start_pos..];
    let brace_start = after_eq.find('{')?;
    let block = &after_eq[brace_start..];

    let mut depth = 0;
    let mut in_string = false;
    let mut string_char = '"';
    let mut end = 0;

    for (i, ch) in block.char_indices() {
        if in_string {
            if ch == string_char && (i == 0 || !block[..i].ends_with('\\')) {
                in_string = false;
            }
            continue;
        }
        match ch {
            '\'' | '"' => {
                in_string = true;
                string_char = ch;
            }
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = i + 1;
                    break;
                }
            }
            _ => {}
        }
    }

    if end > 0 {
        Some(block[..end].to_string())
    } else {
        None
    }
}

fn parse_databases(block: &str, source: &str, env: &str) -> Vec<DetectedConnection> {
    let mut connections = Vec::new();
    let entries = extract_inner_dicts(block);

    for (name, inner) in entries {
        let engine = extract_string_value(&inner, "ENGINE");
        let has_env_ref = inner.contains("os.environ") || inner.contains("os.getenv");

        let conn_type = match engine.as_deref() {
            Some(e) if e.contains("postgresql") || e.contains("postgres") => ConnectionType::Postgres,
            Some(e) if e.contains("mysql") => ConnectionType::MySQL,
            Some(e) if e.contains("sqlite") => ConnectionType::SQLite,
            Some(e) if e.contains("mongo") => ConnectionType::MongoDB,
            _ => continue,
        };

        let host = extract_string_value(&inner, "HOST");
        let port = extract_string_value(&inner, "PORT").and_then(|p| p.parse::<u16>().ok());
        let database = extract_string_value(&inner, "NAME");
        let username = extract_string_value(&inner, "USER");
        let password = extract_string_value(&inner, "PASSWORD");

        let mut conn = DetectedConnection {
            name: format!("{} (django)", name),
            connection_type: conn_type,
            host,
            port,
            database,
            username,
            password,
            uri: None,
            source_file: source.to_string(),
            environment: env.to_string(),
            confidence: 0,
            cloud_service: None,
            extra: serde_json::json!({
                "framework": "django",
                "has_env_ref": has_env_ref,
            }),
        };
        conn.calculate_confidence();
        if has_env_ref {
            conn.confidence = conn.confidence.saturating_sub(15).max(30);
        }
        connections.push(conn);
    }

    connections
}

fn parse_caches(block: &str, source: &str, env: &str) -> Vec<DetectedConnection> {
    let mut connections = Vec::new();
    let entries = extract_inner_dicts(block);

    for (name, inner) in entries {
        let backend = extract_string_value(&inner, "BACKEND");
        let location = extract_string_value(&inner, "LOCATION");

        if let Some(ref be) = backend {
            if be.contains("RedisCache") || be.contains("redis") {
                if let Some(ref loc) = location {
                    if let Some(components) = parse_uri(loc) {
                        let mut conn = DetectedConnection {
                            name: format!("{} cache (django)", name),
                            connection_type: ConnectionType::Redis,
                            host: components.host,
                            port: components.port,
                            database: components.database,
                            username: components.username,
                            password: components.password,
                            uri: Some(loc.clone()),
                            source_file: source.to_string(),
                            environment: env.to_string(),
                            confidence: 0,
                            cloud_service: None,
                            extra: serde_json::json!({"framework": "django", "cache_name": name}),
                        };
                        conn.calculate_confidence();
                        connections.push(conn);
                    }
                }
            }
        }
    }

    connections
}

/// Extract named inner dicts from a Python dict literal
fn extract_inner_dicts(block: &str) -> Vec<(String, String)> {
    let mut results = Vec::new();
    let chars: Vec<char> = block.chars().collect();
    let mut pos = 0;

    while pos < chars.len() {
        if (chars[pos] == '\'' || chars[pos] == '"') && pos > 0 {
            let quote = chars[pos];
            let key_start = pos + 1;
            pos += 1;
            while pos < chars.len() && chars[pos] != quote {
                pos += 1;
            }
            if pos >= chars.len() { break; }
            let key: String = chars[key_start..pos].iter().collect();
            pos += 1;

            // Skip to colon
            while pos < chars.len() && chars[pos] != ':' && chars[pos] != '{' {
                pos += 1;
            }
            if pos >= chars.len() { break; }
            if chars[pos] == ':' { pos += 1; }

            // Skip whitespace
            while pos < chars.len() && chars[pos].is_whitespace() {
                pos += 1;
            }

            if pos < chars.len() && chars[pos] == '{' {
                let brace_start = pos;
                let mut depth = 0;
                let mut in_str = false;
                let mut str_char = '"';
                let mut end = pos;

                while pos < chars.len() {
                    if in_str {
                        if chars[pos] == str_char && (pos == 0 || chars[pos - 1] != '\\') {
                            in_str = false;
                        }
                        pos += 1;
                        continue;
                    }
                    match chars[pos] {
                        '\'' | '"' => { in_str = true; str_char = chars[pos]; }
                        '{' => depth += 1,
                        '}' => {
                            depth -= 1;
                            if depth == 0 {
                                end = pos + 1;
                                pos += 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                    pos += 1;
                }

                let inner: String = chars[brace_start..end].iter().collect();
                results.push((key, inner));
                continue;
            }
        }
        pos += 1;
    }

    results
}

/// Extract a string value from Python dict text for a given key
fn extract_string_value(block: &str, key: &str) -> Option<String> {
    for quote in &['\'', '"'] {
        let pattern = format!("{q}{key}{q}", q = quote, key = key);
        if let Some(key_pos) = block.find(&pattern) {
            let after_key = &block[key_pos + pattern.len()..];
            let after_colon = after_key.find(':').map(|p| &after_key[p + 1..])?;
            let trimmed = after_colon.trim_start();

            // os.environ reference
            if trimmed.starts_with("os.environ") || trimmed.starts_with("os.getenv") {
                return None;
            }

            // Extract string value
            for vq in &['\'', '"'] {
                if trimmed.starts_with(*vq) {
                    if let Some(end) = trimmed[1..].find(*vq) {
                        return Some(trimmed[1..1 + end].to_string());
                    }
                }
            }

            // Could be a number
            let end = trimmed.find(|c: char| c == ',' || c == '}' || c == '\n').unwrap_or(trimmed.len());
            let val = trimmed[..end].trim();
            if !val.is_empty() && val != "None" {
                return Some(val.to_string());
            }
        }
    }
    None
}
