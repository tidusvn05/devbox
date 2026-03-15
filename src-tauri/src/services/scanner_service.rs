use crate::parsers::{self, ConfigParser, DetectedConnection, detect_cloud_service};
use crate::parsers::env_parser::{EnvParser, parse_env_content};
use crate::parsers::docker_compose::DockerComposeParser;
use crate::parsers::database_yml::DatabaseYmlParser;
use crate::parsers::django_settings::DjangoSettingsParser;
use crate::parsers::spring_boot::SpringBootParser;
use crate::parsers::dotnet_config::DotNetConfigParser;
use crate::parsers::wrangler_toml::WranglerTomlParser;
use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tracing::{debug, info};

const MAX_FILE_SIZE: u64 = 1_024 * 1_024; // 1 MB
const DEFAULT_MAX_DEPTH: usize = 5;

const EXCLUDED_DIRS: &[&str] = &[
    "node_modules", "vendor", ".git", ".svn", ".hg", "__pycache__",
    ".venv", "venv", "dist", "build", "target", ".next", ".nuxt",
    ".output", "coverage", "tmp", "temp", ".cache",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub detected_connections: Vec<DetectedConnectionInfo>,
    pub scanned_files: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedConnectionInfo {
    pub name: String,
    pub connection_type: String,
    pub config: serde_json::Value,
    pub source_file: String,
    pub environment_hint: Option<String>,
    pub confidence: f32,
}

pub struct ScannerService {
    parsers: Vec<Box<dyn ConfigParser>>,
    max_depth: usize,
}

impl ScannerService {
    pub fn new() -> Self {
        Self {
            parsers: vec![
                Box::new(EnvParser),
                Box::new(DockerComposeParser),
                Box::new(DatabaseYmlParser),
                Box::new(DjangoSettingsParser),
                Box::new(SpringBootParser),
                Box::new(DotNetConfigParser),
                Box::new(WranglerTomlParser),
            ],
            max_depth: DEFAULT_MAX_DEPTH,
        }
    }

    pub fn with_max_depth(mut self, depth: usize) -> Self {
        self.max_depth = depth;
        self
    }

    /// Scan a directory for connection configurations.
    pub async fn scan_directory(&self, path: &str) -> Result<ScanResult, String> {
        let root = PathBuf::from(path);
        if !root.is_dir() {
            return Err(format!("Not a directory: {}", path));
        }

        info!("Scanning directory: {}", path);

        let mut all_connections: Vec<DetectedConnection> = Vec::new();
        let mut scanned_files = 0usize;
        let mut errors = Vec::new();

        // Discover files
        let files = self.discover_files(&root);

        // Also check for monorepo patterns
        let mut monorepo_roots = Vec::new();
        for subdir in &["packages", "apps", "services"] {
            let sub = root.join(subdir);
            if sub.is_dir() {
                if let Ok(entries) = std::fs::read_dir(&sub) {
                    for entry in entries.flatten() {
                        if entry.path().is_dir() {
                            monorepo_roots.push(entry.path());
                        }
                    }
                }
            }
        }

        // Collect files from monorepo sub-projects
        let mut all_files = files;
        for mono_root in &monorepo_roots {
            all_files.extend(self.discover_files(mono_root));
        }

        // Parse each discovered file
        for file_path in &all_files {
            match self.parse_file(file_path) {
                Ok(connections) => {
                    scanned_files += 1;
                    all_connections.extend(connections);
                }
                Err(e) => {
                    errors.push(format!("{}: {}", file_path.display(), e));
                }
            }
        }

        // Group related variables
        let grouped = group_variables(all_connections);

        // Deduplicate
        let deduped = deduplicate(grouped);

        // Convert to output format
        let detected_connections: Vec<DetectedConnectionInfo> = deduped.into_iter().map(|c| to_info(c)).collect();

        info!(
            "Scan complete: {} files scanned, {} connections detected",
            scanned_files,
            detected_connections.len()
        );

        Ok(ScanResult {
            detected_connections,
            scanned_files,
            errors,
        })
    }

    /// Scan a single file for connection configurations.
    pub async fn scan_file(&self, path: &str) -> Result<ScanResult, String> {
        let file_path = PathBuf::from(path);
        if !file_path.is_file() {
            return Err(format!("Not a file: {}", path));
        }

        match self.parse_file(&file_path) {
            Ok(connections) => {
                let grouped = group_variables(connections);
                let deduped = deduplicate(grouped);
                let detected = deduped.into_iter().map(|c| to_info(c)).collect();

                Ok(ScanResult {
                    detected_connections: detected,
                    scanned_files: 1,
                    errors: Vec::new(),
                })
            }
            Err(e) => Err(e.to_string()),
        }
    }

    /// Parse a clipboard/pasted URI.
    pub fn parse_uri(&self, uri: &str) -> Result<DetectedConnectionInfo, String> {
        // Try as URI
        if let Some(components) = parsers::parse_uri(uri) {
            let cloud = components.host.as_deref().and_then(detect_cloud_service);
            let mut conn = DetectedConnection {
                name: format!("{}", components.connection_type),
                connection_type: if let Some((_, ct)) = cloud { ct } else { components.connection_type },
                host: components.host,
                port: components.port,
                database: components.database,
                username: components.username,
                password: components.password,
                uri: Some(uri.to_string()),
                source_file: "clipboard".to_string(),
                environment: "local".to_string(),
                confidence: 0,
                cloud_service: cloud.map(|(name, _)| name.to_string()),
                extra: serde_json::Value::Null,
            };
            conn.calculate_confidence();
            return Ok(to_info(conn));
        }

        // Try as .env content
        let pairs = parse_env_content(uri);
        if !pairs.is_empty() {
            let parser = EnvParser;
            let path = Path::new("clipboard.env");
            if let Ok(connections) = parser.parse(path, uri) {
                if let Some(first) = connections.into_iter().next() {
                    return Ok(to_info(first));
                }
            }
        }

        // Try as JSON
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(uri) {
            if json.get("ConnectionStrings").is_some() {
                let parser = DotNetConfigParser;
                let path = Path::new("clipboard.json");
                if let Ok(connections) = parser.parse(path, uri) {
                    if let Some(first) = connections.into_iter().next() {
                        return Ok(to_info(first));
                    }
                }
            }
        }

        Err("Could not detect any connection from the provided input".to_string())
    }

    /// Discover parseable files in a directory
    fn discover_files(&self, root: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();

        let walker = WalkBuilder::new(root)
            .max_depth(Some(self.max_depth))
            .hidden(false) // .env files are hidden
            .git_ignore(true)
            .git_global(false)
            .git_exclude(false)
            .build();

        for entry in walker.flatten() {
            let path = entry.path();

            // Skip entries inside excluded directories by checking relative path components.
            // We strip the root prefix first so that root path segments like "tmp" or "build"
            // in the system path don't trigger false exclusions.
            if let Ok(relative) = path.strip_prefix(root) {
                if relative.components().any(|c| {
                    c.as_os_str().to_str().map_or(false, |s| EXCLUDED_DIRS.contains(&s))
                }) {
                    continue;
                }
            }

            if path.is_dir() {
                continue;
            }

            if !path.is_file() {
                continue;
            }

            // Check file size
            if let Ok(meta) = std::fs::metadata(path) {
                if meta.len() > MAX_FILE_SIZE {
                    debug!("Skipping large file: {}", path.display());
                    continue;
                }
            }

            // Check if any parser can handle this file
            if self.parsers.iter().any(|p| p.can_parse(path)) {
                files.push(path.to_path_buf());
            }
        }

        files
    }

    /// Parse a single file using the appropriate parser
    fn parse_file(&self, path: &Path) -> Result<Vec<DetectedConnection>, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;

        for parser in &self.parsers {
            if parser.can_parse(path) {
                debug!("Parsing {} with {}", path.display(), parser.name());
                return parser.parse(path, &content)
                    .map_err(|e| format!("{}: {}", parser.name(), e));
            }
        }

        Ok(Vec::new())
    }
}

impl Default for ScannerService {
    fn default() -> Self {
        Self::new()
    }
}

/// Group related variables into single connections
/// e.g., DB_HOST + DB_PORT + DB_USER + DB_PASS -> one connection
fn group_variables(connections: Vec<DetectedConnection>) -> Vec<DetectedConnection> {
    let mut uri_connections: Vec<DetectedConnection> = Vec::new();
    let mut field_connections: Vec<DetectedConnection> = Vec::new();

    for conn in connections {
        if conn.uri.is_some() {
            uri_connections.push(conn);
        } else {
            field_connections.push(conn);
        }
    }

    // Group field-based connections by (connection_type, environment, source_file prefix)
    let mut groups: HashMap<String, Vec<DetectedConnection>> = HashMap::new();

    for conn in field_connections {
        // Try to extract a group prefix from the extra.key field
        let key = conn.extra.get("key")
            .and_then(|k| k.as_str())
            .unwrap_or("");

        let prefix = extract_var_prefix(key);
        let group_key = format!("{}:{}:{}:{}", conn.connection_type, conn.environment, conn.source_file, prefix);
        groups.entry(group_key).or_default().push(conn);
    }

    // Merge each group into a single connection
    for (_group_key, group) in groups {
        if group.is_empty() { continue; }

        let first = &group[0];
        let mut merged = DetectedConnection {
            name: first.connection_type.to_string(),
            connection_type: first.connection_type,
            host: None,
            port: None,
            database: None,
            username: None,
            password: None,
            uri: None,
            source_file: first.source_file.clone(),
            environment: first.environment.clone(),
            confidence: 0,
            cloud_service: None,
            extra: serde_json::Value::Null,
        };

        for conn in &group {
            let field = conn.extra.get("field")
                .and_then(|f| f.as_str())
                .unwrap_or("extra");

            match field {
                "host" => merged.host = merged.host.clone().or(conn.host.clone()),
                "port" => merged.port = merged.port.or(conn.port),
                "database" => merged.database = merged.database.clone().or(conn.database.clone()),
                "username" => merged.username = merged.username.clone().or(conn.username.clone()),
                "password" => merged.password = merged.password.clone().or(conn.password.clone()),
                _ => {}
            }
        }

        // Check for cloud service
        if let Some(host) = &merged.host {
            if let Some((service, ct)) = detect_cloud_service(host) {
                merged.cloud_service = Some(service.to_string());
                merged.connection_type = ct;
            }
        }

        merged.calculate_confidence();
        // Only include if we have at least a host
        if merged.host.is_some() || merged.port.is_some() {
            uri_connections.push(merged);
        }
    }

    uri_connections
}

/// Extract variable name prefix for grouping
/// DB_HOST -> DB, POSTGRES_PASSWORD -> POSTGRES, REDIS_URL -> REDIS
fn extract_var_prefix(key: &str) -> String {
    let suffixes = ["_HOST", "_PORT", "_DATABASE", "_DB", "_NAME", "_DBNAME",
                    "_USER", "_USERNAME", "_PASSWORD", "_PASS", "_URL", "_URI",
                    "_SERVER", "_SSL"];

    for suffix in &suffixes {
        if let Some(prefix) = key.strip_suffix(suffix) {
            return prefix.to_string();
        }
    }

    // Fall back to everything before last underscore
    if let Some(pos) = key.rfind('_') {
        key[..pos].to_string()
    } else {
        key.to_string()
    }
}

/// Deduplicate connections: same host + port + database = same connection
fn deduplicate(connections: Vec<DetectedConnection>) -> Vec<DetectedConnection> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut result: Vec<DetectedConnection> = Vec::new();

    // Priority order: .env > docker-compose > framework config
    let priority = |source: &str| -> u32 {
        let name = Path::new(source)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(source);
        if name.starts_with(".env") { 0 }
        else if name.contains("docker-compose") || name.contains("compose") { 1 }
        else { 2 }
    };

    for conn in connections {
        let dedup_key = format!(
            "{}:{}:{}:{}",
            conn.connection_type,
            conn.host.as_deref().unwrap_or(""),
            conn.port.unwrap_or(0),
            conn.database.as_deref().unwrap_or(""),
        );

        if let Some(existing_idx) = seen.get(&dedup_key) {
            let existing = &result[*existing_idx];
            let existing_priority = priority(&existing.source_file);
            let new_priority = priority(&conn.source_file);

            if new_priority < existing_priority {
                // Replace with higher priority source
                result[*existing_idx] = conn;
            } else {
                // Merge credentials if the existing one is incomplete
                let existing = &mut result[*existing_idx];
                if existing.username.is_none() && conn.username.is_some() {
                    existing.username = conn.username;
                }
                if existing.password.is_none() && conn.password.is_some() {
                    existing.password = conn.password;
                }
                if existing.database.is_none() && conn.database.is_some() {
                    existing.database = conn.database;
                }
                existing.calculate_confidence();
            }
        } else {
            let idx = result.len();
            seen.insert(dedup_key, idx);
            result.push(conn);
        }
    }

    result
}

/// Convert internal DetectedConnection to the public API type
fn to_info(conn: DetectedConnection) -> DetectedConnectionInfo {
    DetectedConnectionInfo {
        name: conn.name,
        connection_type: conn.connection_type.to_string(),
        config: serde_json::json!({
            "host": conn.host,
            "port": conn.port,
            "database": conn.database,
            "username": conn.username,
            "password": conn.password,
            "uri": conn.uri,
            "cloud_service": conn.cloud_service,
        }),
        source_file: conn.source_file,
        environment_hint: Some(conn.environment),
        confidence: conn.confidence as f32 / 100.0,
    }
}
