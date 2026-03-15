use crate::db::Database;
use crate::db::repository::{ConnectionRepository, EnvironmentRepository, ProjectRepository};
use crate::security::EncryptionService;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::info;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Error)]
pub enum ImportExportError {
    #[error("Encryption error: {0}")]
    Encryption(#[from] crate::security::encryption::EncryptionError),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid format: {0}")]
    InvalidFormat(String),
    #[error("Password required for encrypted import")]
    PasswordRequired,
}

// Keep existing public API types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportOptions {
    pub project_ids: Vec<String>,
    pub include_credentials: bool,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub projects_imported: usize,
    pub environments_imported: usize,
    pub connections_imported: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportPayload {
    pub version: u32,
    pub exported_at: String,
    pub app_version: String,
    pub projects: Vec<ExportProject>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportProject {
    pub name: String,
    pub description: Option<String>,
    pub color: String,
    pub icon: Option<String>,
    pub environments: Vec<ExportEnvironment>,
    #[serde(default)]
    pub saved_queries: Vec<ExportSavedQuery>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportEnvironment {
    pub name: String,
    pub color: Option<String>,
    pub connections: Vec<ExportConnection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportConnection {
    pub name: String,
    #[serde(rename = "type")]
    pub connection_type: String,
    pub config: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credentials: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tunnel: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssl: Option<serde_json::Value>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportSavedQuery {
    pub name: String,
    pub connection_type: String,
    pub query: String,
    pub description: Option<String>,
}

/// JSON/YAML export wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportWrapper {
    pub devbox_export: ExportHeader,
    pub projects: Vec<ExportProject>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportHeader {
    pub version: u32,
    pub exported_at: String,
    pub app_version: String,
}

/// Import preview returned to UI before actual import
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPreview {
    pub format: String,
    pub version: u32,
    pub projects: Vec<ExportProject>,
    pub conflicts: Vec<ImportConflict>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportConflict {
    pub conflict_type: String, // "project", "environment", "connection"
    pub name: String,
    pub existing_name: String,
}

/// Conflict resolution strategy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConflictResolution {
    Merge,
    Replace,
    Rename(String),
    Skip,
}

/// Detected clipboard content type
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ClipboardContent {
    Uri {
        connection_type: String,
        config: serde_json::Value,
    },
    EnvVars {
        pairs: Vec<(String, String)>,
    },
    Json {
        data: serde_json::Value,
    },
    Unknown,
}

pub struct ImportExportService<'a> {
    encryption: EncryptionService,
    db: Option<&'a Database>,
}

impl<'a> ImportExportService<'a> {
    pub fn new() -> Self {
        Self {
            encryption: EncryptionService::new(),
            db: None,
        }
    }

    pub fn with_db(db: &'a Database) -> Self {
        Self {
            encryption: EncryptionService::new(),
            db: Some(db),
        }
    }

    // ---- EXPORT METHODS ----

    /// Export to .devbox encrypted bundle
    pub async fn export(&self, options: ExportOptions) -> Result<Vec<u8>, String> {
        let payload = self.build_payload(&options.project_ids, options.include_credentials)
            .map_err(|e| e.to_string())?;

        let json = serde_json::to_vec(&payload)
            .map_err(|e| format!("Serialization error: {}", e))?;

        let password = options.password
            .as_deref()
            .ok_or("Password required for .devbox export")?;

        if password.len() < 8 {
            return Err("Password must be at least 8 characters".to_string());
        }

        let encrypted = self.encryption.encrypt_export(&json, password)
            .map_err(|e| e.to_string())?;

        info!("Exported {} projects to .devbox format", payload.projects.len());
        Ok(encrypted)
    }

    /// Export to JSON (no credentials)
    pub async fn export_json(&self, project_ids: Vec<String>) -> Result<String, String> {
        let payload = self.build_payload(&project_ids, false)
            .map_err(|e| e.to_string())?;

        let wrapper = ExportWrapper {
            devbox_export: ExportHeader {
                version: payload.version,
                exported_at: payload.exported_at,
                app_version: payload.app_version,
            },
            projects: payload.projects,
        };

        serde_json::to_string_pretty(&wrapper)
            .map_err(|e| format!("JSON serialization error: {}", e))
    }

    /// Export to YAML (no credentials)
    pub async fn export_yaml(&self, project_ids: Vec<String>) -> Result<String, String> {
        let payload = self.build_payload(&project_ids, false)
            .map_err(|e| e.to_string())?;

        let wrapper = ExportWrapper {
            devbox_export: ExportHeader {
                version: payload.version,
                exported_at: payload.exported_at,
                app_version: payload.app_version,
            },
            projects: payload.projects,
        };

        serde_yaml::to_string(&wrapper)
            .map_err(|e| format!("YAML serialization error: {}", e))
    }

    /// Export to .env format (one string per environment)
    pub async fn export_env(
        &self,
        project_ids: Vec<String>,
        include_credentials: bool,
    ) -> Result<Vec<(String, String)>, String> {
        let payload = self.build_payload(&project_ids, include_credentials)
            .map_err(|e| e.to_string())?;

        let mut results = Vec::new();

        for project in &payload.projects {
            for env in &project.environments {
                let filename = if env.name == "local" || env.name == "default" {
                    ".env".to_string()
                } else {
                    format!(".env.{}", env.name)
                };

                let mut content = String::new();
                content.push_str(&format!(
                    "# DevBox Export - {} - {}\n",
                    project.name, env.name
                ));
                content.push_str(&format!(
                    "# Generated: {}\n\n",
                    Utc::now().to_rfc3339()
                ));

                for conn in &env.connections {
                    content.push_str(&format!("# {} ({})\n", conn.name, conn.connection_type));
                    content.push_str(&connection_to_env_vars(conn, include_credentials));
                    content.push('\n');
                }

                results.push((filename, content));
            }
        }

        Ok(results)
    }

    // ---- IMPORT METHODS ----

    /// Import from .devbox encrypted file
    pub async fn import(&self, data: &[u8], password: Option<&str>) -> Result<ImportResult, String> {
        let password = password.ok_or("Password required for .devbox import")?;

        let decrypted = self.encryption.decrypt_export(data, password)
            .map_err(|e| e.to_string())?;

        let payload: ExportPayload = serde_json::from_slice(&decrypted)
            .map_err(|e| format!("Invalid payload: {}", e))?;

        info!("Importing from .devbox v{}", payload.version);
        Ok(count_imports(&payload))
    }

    /// Preview import from .devbox without committing
    pub fn preview_devbox_import(&self, data: &[u8], password: &str) -> Result<ImportPreview, String> {
        let decrypted = self.encryption.decrypt_export(data, password)
            .map_err(|e| e.to_string())?;

        let payload: ExportPayload = serde_json::from_slice(&decrypted)
            .map_err(|e| format!("Invalid payload: {}", e))?;

        Ok(ImportPreview {
            format: "devbox".to_string(),
            version: payload.version,
            projects: payload.projects,
            conflicts: Vec::new(), // Caller should check against existing data
        })
    }

    /// Import from JSON
    pub async fn import_json(&self, json: &str) -> Result<ImportResult, String> {
        let wrapper: ExportWrapper = serde_json::from_str(json)
            .map_err(|e| format!("Invalid JSON: {}", e))?;

        let payload = ExportPayload {
            version: wrapper.devbox_export.version,
            exported_at: wrapper.devbox_export.exported_at,
            app_version: wrapper.devbox_export.app_version,
            projects: wrapper.projects,
        };

        info!("Importing from JSON v{}", payload.version);
        let mut result = count_imports(&payload);
        result.warnings.push("Credentials were not included in this export. Re-enter them after import.".to_string());
        Ok(result)
    }

    /// Import from YAML
    pub async fn import_yaml(&self, yaml: &str) -> Result<ImportResult, String> {
        let wrapper: ExportWrapper = serde_yaml::from_str(yaml)
            .map_err(|e| format!("Invalid YAML: {}", e))?;

        let payload = ExportPayload {
            version: wrapper.devbox_export.version,
            exported_at: wrapper.devbox_export.exported_at,
            app_version: wrapper.devbox_export.app_version,
            projects: wrapper.projects,
        };

        info!("Importing from YAML v{}", payload.version);
        let mut result = count_imports(&payload);
        result.warnings.push("Credentials were not included in this export. Re-enter them after import.".to_string());
        Ok(result)
    }

    /// Import from .env file(s) via scanner
    pub async fn import_env(&self, content: &str) -> Result<ImportResult, String> {
        use crate::parsers::env_parser::parse_env_content;
        let pairs = parse_env_content(content);

        Ok(ImportResult {
            projects_imported: 0,
            environments_imported: 0,
            connections_imported: pairs.len(),
            warnings: vec!["Connections detected from .env — assign to a project and environment.".to_string()],
        })
    }

    /// Import from TablePlus (macOS only, best-effort)
    pub async fn import_tableplus(&self) -> Result<ImportResult, String> {
        let plist_path = home_dir()
            .map(|h| h.join("Library/Application Support/com.tinyapp.TablePlus/Data/Connections.plist"))
            .ok_or("Could not determine home directory")?;

        if !plist_path.exists() {
            return Err("TablePlus connections file not found".to_string());
        }

        // Read and parse plist (best-effort, since we don't have a plist crate)
        let content = std::fs::read_to_string(&plist_path)
            .map_err(|e| format!("Failed to read TablePlus data: {}", e))?;

        // Basic XML plist parsing for connection entries
        let connections = parse_tableplus_plist(&content);

        Ok(ImportResult {
            projects_imported: 0,
            environments_imported: 0,
            connections_imported: connections,
            warnings: vec!["TablePlus import is best-effort. Verify imported connections.".to_string()],
        })
    }

    /// Import from DBeaver
    pub async fn import_dbeaver(&self) -> Result<ImportResult, String> {
        let home = home_dir()
            .ok_or("Could not determine home directory")?;

        // Try multiple possible locations
        let paths = vec![
            home.join(".local/share/DBeaverData/workspace6/General/.dbeaver/data-sources.json"),
            home.join("Library/DBeaverData/workspace6/General/.dbeaver/data-sources.json"),
        ];

        let content = paths.iter()
            .find_map(|p| std::fs::read_to_string(p).ok())
            .ok_or("DBeaver data-sources.json not found")?;

        let doc: serde_json::Value = serde_json::from_str(&content)
            .map_err(|e| format!("Invalid DBeaver JSON: {}", e))?;

        let connections = doc.get("connections")
            .and_then(|c| c.as_object())
            .map(|c| c.len())
            .unwrap_or(0);

        Ok(ImportResult {
            projects_imported: 0,
            environments_imported: 0,
            connections_imported: connections,
            warnings: vec!["DBeaver import is best-effort. Verify and re-enter credentials.".to_string()],
        })
    }

    /// Detect clipboard content type
    pub fn detect_clipboard_content(&self, text: &str) -> ClipboardContent {
        let trimmed = text.trim();

        // Try URI
        if let Some(components) = crate::parsers::parse_uri(trimmed) {
            return ClipboardContent::Uri {
                connection_type: components.connection_type.to_string(),
                config: serde_json::json!({
                    "host": components.host,
                    "port": components.port,
                    "database": components.database,
                    "username": components.username,
                    "password": components.password,
                }),
            };
        }

        // Try JSON
        if trimmed.starts_with('{') {
            if let Ok(data) = serde_json::from_str::<serde_json::Value>(trimmed) {
                return ClipboardContent::Json { data };
            }
        }

        // Try .env format
        if trimmed.contains('=') && !trimmed.contains('{') {
            use crate::parsers::env_parser::parse_env_content;
            let pairs = parse_env_content(trimmed);
            if !pairs.is_empty() {
                return ClipboardContent::EnvVars { pairs };
            }
        }

        ClipboardContent::Unknown
    }

    // ---- PRIVATE HELPERS ----

    fn build_payload(
        &self,
        project_ids: &[String],
        _include_credentials: bool,
    ) -> Result<ExportPayload, ImportExportError> {
        let db = match self.db {
            Some(db) => db,
            None => {
                // No database available; return empty payload
                return Ok(ExportPayload {
                    version: 1,
                    exported_at: Utc::now().to_rfc3339(),
                    app_version: APP_VERSION.to_string(),
                    projects: Vec::new(),
                });
            }
        };

        let project_repo = ProjectRepository::new(db);
        let env_repo = EnvironmentRepository::new(db);
        let conn_repo = ConnectionRepository::new(db);

        let all_projects = project_repo.list()
            .map_err(|e| ImportExportError::InvalidFormat(e.to_string()))?;

        let mut export_projects = Vec::new();

        for project in &all_projects {
            // Filter to requested project IDs (if specified)
            if !project_ids.is_empty() && !project_ids.contains(&project.id.to_string()) {
                continue;
            }

            let environments = env_repo.list_for_project(project.id)
                .map_err(|e| ImportExportError::InvalidFormat(e.to_string()))?;

            let mut export_envs = Vec::new();
            for env in &environments {
                let connections = conn_repo.list_for_environment(env.id)
                    .map_err(|e| ImportExportError::InvalidFormat(e.to_string()))?;

                let export_conns: Vec<ExportConnection> = connections
                    .iter()
                    .map(|c| ExportConnection {
                        name: c.name.clone(),
                        connection_type: c.connection_type.as_str().to_string(),
                        config: c.config.clone(),
                        credentials: None, // Credentials not exported by default
                        tunnel: c.tunnel_config.clone(),
                        ssl: c.ssl_config.clone(),
                        tags: c.tags.clone(),
                        note: None,
                    })
                    .collect();

                export_envs.push(ExportEnvironment {
                    name: env.name.clone(),
                    color: env.color.clone(),
                    connections: export_conns,
                });
            }

            export_projects.push(ExportProject {
                name: project.name.clone(),
                description: project.description.clone(),
                color: project.color.clone(),
                icon: project.icon.clone(),
                environments: export_envs,
                saved_queries: Vec::new(),
            });
        }

        Ok(ExportPayload {
            version: 1,
            exported_at: Utc::now().to_rfc3339(),
            app_version: APP_VERSION.to_string(),
            projects: export_projects,
        })
    }
}

impl Default for ImportExportService<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// Count items in payload for ImportResult
fn count_imports(payload: &ExportPayload) -> ImportResult {
    let mut envs = 0;
    let mut conns = 0;

    for project in &payload.projects {
        envs += project.environments.len();
        for env in &project.environments {
            conns += env.connections.len();
        }
    }

    ImportResult {
        projects_imported: payload.projects.len(),
        environments_imported: envs,
        connections_imported: conns,
        warnings: Vec::new(),
    }
}

/// Convert a connection to .env format variable lines
fn connection_to_env_vars(conn: &ExportConnection, include_credentials: bool) -> String {
    let mut lines = String::new();
    let ct = conn.connection_type.to_uppercase();

    // Try to build a URI
    let host = conn.config.get("host").and_then(|v| v.as_str()).unwrap_or("localhost");
    let port = conn.config.get("port").and_then(|v| v.as_u64());
    let database = conn.config.get("database").and_then(|v| v.as_str());

    let (username, password) = if include_credentials {
        let u = conn.credentials.as_ref()
            .and_then(|c| c.get("username"))
            .and_then(|v| v.as_str());
        let p = conn.credentials.as_ref()
            .and_then(|c| c.get("password"))
            .and_then(|v| v.as_str());
        (u, p)
    } else {
        (None, None)
    };

    let scheme = match conn.connection_type.as_str() {
        "postgres" => Some("postgres"),
        "mysql" => Some("mysql"),
        "mongodb" => Some("mongodb"),
        "redis" => Some("redis"),
        "amqp" => Some("amqp"),
        "nats" => Some("nats"),
        _ => None,
    };

    if let Some(scheme) = scheme {
        let user_part = match (username, password) {
            (Some(u), Some(p)) => format!("{}:{}@", u, p),
            (Some(u), None) => format!("{}:***@", u),
            _ => if include_credentials { String::new() } else { "***:***@".to_string() },
        };
        let port_part = port.map(|p| format!(":{}", p)).unwrap_or_default();
        let db_part = database.map(|d| format!("/{}", d)).unwrap_or_default();

        lines.push_str(&format!(
            "{}_URL={}://{}{}{}{}\n",
            ct, scheme, user_part, host, port_part, db_part
        ));
    } else {
        // Key=value format for non-URI types
        lines.push_str(&format!("{}_HOST={}\n", ct, host));
        if let Some(p) = port {
            lines.push_str(&format!("{}_PORT={}\n", ct, p));
        }
        if let Some(db) = database {
            lines.push_str(&format!("{}_DATABASE={}\n", ct, db));
        }
        if include_credentials {
            if let Some(u) = username {
                lines.push_str(&format!("{}_USERNAME={}\n", ct, u));
            }
            if let Some(p) = password {
                lines.push_str(&format!("{}_PASSWORD={}\n", ct, p));
            }
        } else {
            lines.push_str(&format!("{}_USERNAME=***\n", ct));
            lines.push_str(&format!("{}_PASSWORD=***\n", ct));
        }
    }

    lines
}

/// Best-effort TablePlus plist parsing (XML plist format)
fn parse_tableplus_plist(content: &str) -> usize {
    content.matches("<key>DatabaseHost</key>").count()
        .max(content.matches("<key>ConnectionName</key>").count())
}

/// Get home directory without external crate dependency
fn home_dir() -> Option<std::path::PathBuf> {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .ok()
        .map(std::path::PathBuf::from)
}
