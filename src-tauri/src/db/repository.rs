use crate::db::Database;
use crate::models::*;
use chrono::Utc;
use rusqlite::params;
use uuid::Uuid;

/// Helper to parse a UUID from a database string, converting errors to rusqlite errors.
fn parse_uuid(s: &str) -> Result<Uuid, rusqlite::Error> {
    Uuid::parse_str(s).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(
            0,
            rusqlite::types::Type::Text,
            Box::new(e),
        )
    })
}

/// Helper to lock the database mutex, converting poison errors to rusqlite errors.
fn lock_db(db: &Database) -> Result<std::sync::MutexGuard<'_, rusqlite::Connection>, rusqlite::Error> {
    db.conn.lock().map_err(|e| {
        rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_LOCKED),
            Some(format!("Database lock poisoned: {}", e)),
        )
    })
}

pub struct Repository<'a> {
    db: &'a Database,
}

impl<'a> Repository<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    // --- Projects ---

    pub fn create_project(&self, input: &CreateProject) -> Result<Project, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();
        let color = input.color.as_deref().unwrap_or("#6366f1");

        conn.execute(
            "INSERT INTO projects (id, name, description, color, icon, directory, folder, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![id.to_string(), input.name, input.description, color, input.icon, input.directory, input.folder, now, now],
        )?;
        drop(conn);
        self.get_project(id)
    }

    pub fn get_project(&self, id: Uuid) -> Result<Project, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        conn.query_row(
            "SELECT id, name, description, color, icon, directory, sort_order, folder, created_at, updated_at, last_accessed_at FROM projects WHERE id = ?1",
            params![id.to_string()],
            |row| {
                Ok(Project {
                    id: parse_uuid(&row.get::<_, String>(0)?)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    color: row.get::<_, String>(3)?,
                    icon: row.get(4)?,
                    directory: row.get(5)?,
                    sort_order: row.get(6)?,
                    folder: row.get(7)?,
                    created_at: row.get::<_, String>(8)?.parse().unwrap_or_default(),
                    updated_at: row.get::<_, String>(9)?.parse().unwrap_or_default(),
                    last_accessed_at: row.get::<_, Option<String>>(10)?.and_then(|s| s.parse().ok()),
                })
            },
        )
    }

    pub fn list_projects(&self) -> Result<Vec<Project>, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let mut stmt = conn.prepare(
            "SELECT id, name, description, color, icon, directory, sort_order, folder, created_at, updated_at, last_accessed_at FROM projects ORDER BY sort_order, name",
        )?;
        let projects = stmt
            .query_map([], |row| {
                Ok(Project {
                    id: parse_uuid(&row.get::<_, String>(0)?)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    color: row.get::<_, String>(3)?,
                    icon: row.get(4)?,
                    directory: row.get(5)?,
                    sort_order: row.get(6)?,
                    folder: row.get(7)?,
                    created_at: row.get::<_, String>(8)?.parse().unwrap_or_default(),
                    updated_at: row.get::<_, String>(9)?.parse().unwrap_or_default(),
                    last_accessed_at: row.get::<_, Option<String>>(10)?.and_then(|s| s.parse().ok()),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(projects)
    }

    pub fn update_project(&self, id: Uuid, input: &UpdateProject) -> Result<Project, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let now = Utc::now().to_rfc3339();
        let id_str = id.to_string();

        // Build a single UPDATE statement with all changed fields
        let mut sets: Vec<String> = Vec::new();
        let mut values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

        if let Some(ref name) = input.name {
            sets.push(format!("name = ?{}", values.len() + 1));
            values.push(Box::new(name.clone()));
        }
        if let Some(ref desc) = input.description {
            sets.push(format!("description = ?{}", values.len() + 1));
            values.push(Box::new(desc.clone()));
        }
        if let Some(ref color) = input.color {
            sets.push(format!("color = ?{}", values.len() + 1));
            values.push(Box::new(color.clone()));
        }
        if let Some(ref icon) = input.icon {
            sets.push(format!("icon = ?{}", values.len() + 1));
            values.push(Box::new(icon.clone()));
        }
        if let Some(ref dir) = input.directory {
            sets.push(format!("directory = ?{}", values.len() + 1));
            values.push(Box::new(dir.clone()));
        }
        if let Some(order) = input.sort_order {
            sets.push(format!("sort_order = ?{}", values.len() + 1));
            values.push(Box::new(order));
        }
        if let Some(ref folder) = input.folder {
            sets.push(format!("folder = ?{}", values.len() + 1));
            values.push(Box::new(folder.clone()));
        }

        if !sets.is_empty() {
            sets.push(format!("updated_at = ?{}", values.len() + 1));
            values.push(Box::new(now));
            let where_idx = values.len() + 1;
            values.push(Box::new(id_str));

            let sql = format!(
                "UPDATE projects SET {} WHERE id = ?{}",
                sets.join(", "),
                where_idx
            );
            let params: Vec<&dyn rusqlite::types::ToSql> = values.iter().map(|v| v.as_ref()).collect();
            conn.execute(&sql, params.as_slice())?;
        }

        drop(conn);
        self.get_project(id)
    }

    pub fn delete_project(&self, id: Uuid) -> Result<(), rusqlite::Error> {
        let conn = lock_db(self.db)?;
        conn.execute("DELETE FROM projects WHERE id = ?1", params![id.to_string()])?;
        Ok(())
    }

    // --- Environments ---

    pub fn create_environment(&self, input: &CreateEnvironment) -> Result<Environment, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO environments (id, project_id, name, color, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id.to_string(), input.project_id.to_string(), input.name, input.color, now, now],
        )?;
        drop(conn);
        self.get_environment(id)
    }

    pub fn get_environment(&self, id: Uuid) -> Result<Environment, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        conn.query_row(
            "SELECT id, project_id, name, color, sort_order, created_at, updated_at FROM environments WHERE id = ?1",
            params![id.to_string()],
            |row| {
                Ok(Environment {
                    id: parse_uuid(&row.get::<_, String>(0)?)?,
                    project_id: parse_uuid(&row.get::<_, String>(1)?)?,
                    name: row.get(2)?,
                    color: row.get(3)?,
                    sort_order: row.get(4)?,
                    created_at: row.get::<_, String>(5)?.parse().unwrap_or_default(),
                    updated_at: row.get::<_, String>(6)?.parse().unwrap_or_default(),
                })
            },
        )
    }

    pub fn list_environments(&self, project_id: Uuid) -> Result<Vec<Environment>, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, name, color, sort_order, created_at, updated_at FROM environments WHERE project_id = ?1 ORDER BY sort_order, name",
        )?;
        let envs = stmt
            .query_map(params![project_id.to_string()], |row| {
                Ok(Environment {
                    id: parse_uuid(&row.get::<_, String>(0)?)?,
                    project_id: parse_uuid(&row.get::<_, String>(1)?)?,
                    name: row.get(2)?,
                    color: row.get(3)?,
                    sort_order: row.get(4)?,
                    created_at: row.get::<_, String>(5)?.parse().unwrap_or_default(),
                    updated_at: row.get::<_, String>(6)?.parse().unwrap_or_default(),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(envs)
    }

    pub fn update_environment(&self, id: Uuid, input: &UpdateEnvironment) -> Result<Environment, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let now = Utc::now().to_rfc3339();
        if let Some(ref name) = input.name {
            conn.execute("UPDATE environments SET name = ?1, updated_at = ?2 WHERE id = ?3", params![name, now, id.to_string()])?;
        }
        if let Some(ref color) = input.color {
            conn.execute("UPDATE environments SET color = ?1, updated_at = ?2 WHERE id = ?3", params![color, now, id.to_string()])?;
        }
        if let Some(order) = input.sort_order {
            conn.execute("UPDATE environments SET sort_order = ?1, updated_at = ?2 WHERE id = ?3", params![order, now, id.to_string()])?;
        }
        drop(conn);
        self.get_environment(id)
    }

    pub fn delete_environment(&self, id: Uuid) -> Result<(), rusqlite::Error> {
        let conn = lock_db(self.db)?;
        conn.execute("DELETE FROM environments WHERE id = ?1", params![id.to_string()])?;
        Ok(())
    }

    // --- Connections ---

    pub fn create_connection(&self, input: &CreateConnection) -> Result<Connection, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();
        let tags_json = serde_json::to_string(&input.tags.as_deref().unwrap_or(&[])).unwrap_or_else(|_| "[]".to_string());
        let config_str = serde_json::to_string(&input.config).unwrap_or_else(|_| "{}".to_string());
        let tunnel_str = input.tunnel_config.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());
        let ssl_str = input.ssl_config.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());
        let proxy_str = input.proxy_config.as_ref().map(|v| serde_json::to_string(v).unwrap_or_default());

        let read_only_int: i32 = if input.read_only.unwrap_or(false) { 1 } else { 0 };
        conn.execute(
            "INSERT INTO connections (id, environment_id, name, connection_type, config, credential_ref, tunnel_config, ssl_config, proxy_config, tags, read_only, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                id.to_string(),
                input.environment_id.to_string(),
                input.name,
                input.connection_type.as_str(),
                config_str,
                input.credential_ref,
                tunnel_str,
                ssl_str,
                proxy_str,
                tags_json,
                read_only_int,
                now,
                now,
            ],
        )?;
        drop(conn);
        self.get_connection(id)
    }

    pub fn get_connection(&self, id: Uuid) -> Result<Connection, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        conn.query_row(
            "SELECT id, environment_id, name, connection_type, config, credential_ref, tunnel_config, ssl_config, proxy_config, tags, sort_order, created_at, updated_at, last_connected_at, read_only, pinned FROM connections WHERE id = ?1",
            params![id.to_string()],
            Self::map_connection_row,
        )
    }

    pub fn list_connections(&self, environment_id: Uuid) -> Result<Vec<Connection>, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let mut stmt = conn.prepare(
            "SELECT id, environment_id, name, connection_type, config, credential_ref, tunnel_config, ssl_config, proxy_config, tags, sort_order, created_at, updated_at, last_connected_at, read_only, pinned FROM connections WHERE environment_id = ?1 ORDER BY pinned DESC, sort_order, name",
        )?;
        let conns = stmt
            .query_map(params![environment_id.to_string()], Self::map_connection_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(conns)
    }

    pub fn update_connection(&self, id: Uuid, input: &UpdateConnection) -> Result<Connection, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let now = Utc::now().to_rfc3339();

        if let Some(ref name) = input.name {
            conn.execute("UPDATE connections SET name = ?1, updated_at = ?2 WHERE id = ?3", params![name, now, id.to_string()])?;
        }
        if let Some(ref config) = input.config {
            let config_str = serde_json::to_string(config).unwrap_or_else(|_| "{}".to_string());
            conn.execute("UPDATE connections SET config = ?1, updated_at = ?2 WHERE id = ?3", params![config_str, now, id.to_string()])?;
        }
        if let Some(ref cred_ref) = input.credential_ref {
            conn.execute("UPDATE connections SET credential_ref = ?1, updated_at = ?2 WHERE id = ?3", params![cred_ref, now, id.to_string()])?;
        }
        if let Some(ref tunnel) = input.tunnel_config {
            let tunnel_str = serde_json::to_string(tunnel).unwrap_or_default();
            conn.execute("UPDATE connections SET tunnel_config = ?1, updated_at = ?2 WHERE id = ?3", params![tunnel_str, now, id.to_string()])?;
        }
        if let Some(ref ssl) = input.ssl_config {
            let ssl_str = serde_json::to_string(ssl).unwrap_or_default();
            conn.execute("UPDATE connections SET ssl_config = ?1, updated_at = ?2 WHERE id = ?3", params![ssl_str, now, id.to_string()])?;
        }
        if let Some(ref proxy) = input.proxy_config {
            let proxy_str = serde_json::to_string(proxy).unwrap_or_default();
            conn.execute("UPDATE connections SET proxy_config = ?1, updated_at = ?2 WHERE id = ?3", params![proxy_str, now, id.to_string()])?;
        }
        if let Some(ref tags) = input.tags {
            let tags_json = serde_json::to_string(tags).unwrap_or_else(|_| "[]".to_string());
            conn.execute("UPDATE connections SET tags = ?1, updated_at = ?2 WHERE id = ?3", params![tags_json, now, id.to_string()])?;
        }
        if let Some(order) = input.sort_order {
            conn.execute("UPDATE connections SET sort_order = ?1, updated_at = ?2 WHERE id = ?3", params![order, now, id.to_string()])?;
        }
        if let Some(read_only) = input.read_only {
            let val: i32 = if read_only { 1 } else { 0 };
            conn.execute("UPDATE connections SET read_only = ?1, updated_at = ?2 WHERE id = ?3", params![val, now, id.to_string()])?;
        }
        if let Some(pinned) = input.pinned {
            let val: i32 = if pinned { 1 } else { 0 };
            conn.execute("UPDATE connections SET pinned = ?1, updated_at = ?2 WHERE id = ?3", params![val, now, id.to_string()])?;
        }

        drop(conn);
        self.get_connection(id)
    }

    pub fn delete_connection(&self, id: Uuid) -> Result<(), rusqlite::Error> {
        let conn = lock_db(self.db)?;
        conn.execute("DELETE FROM connections WHERE id = ?1", params![id.to_string()])?;
        Ok(())
    }

    /// Search connections by query string across name, host (in config), tags, and connection_type.
    /// Optionally scoped to a specific project (via its environments).
    pub fn search_connections(&self, query: &str, project_id: Option<Uuid>) -> Result<Vec<Connection>, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let pattern = format!("%{}%", query);

        let sql = if project_id.is_some() {
            "SELECT c.id, c.environment_id, c.name, c.connection_type, c.config, c.credential_ref, \
             c.tunnel_config, c.ssl_config, c.proxy_config, c.tags, c.sort_order, c.created_at, \
             c.updated_at, c.last_connected_at, c.read_only, c.pinned \
             FROM connections c \
             JOIN environments e ON c.environment_id = e.id \
             WHERE e.project_id = ?1 \
             AND (c.name LIKE ?2 OR c.connection_type LIKE ?2 OR c.tags LIKE ?2 OR c.config LIKE ?2) \
             ORDER BY c.pinned DESC, c.sort_order, c.name"
        } else {
            "SELECT c.id, c.environment_id, c.name, c.connection_type, c.config, c.credential_ref, \
             c.tunnel_config, c.ssl_config, c.proxy_config, c.tags, c.sort_order, c.created_at, \
             c.updated_at, c.last_connected_at, c.read_only, c.pinned \
             FROM connections c \
             WHERE (c.name LIKE ?1 OR c.connection_type LIKE ?1 OR c.tags LIKE ?1 OR c.config LIKE ?1) \
             ORDER BY c.pinned DESC, c.sort_order, c.name"
        };

        let mut stmt = conn.prepare(sql)?;
        let conns = if let Some(pid) = project_id {
            stmt.query_map(params![pid.to_string(), pattern], Self::map_connection_row)?
                .collect::<Result<Vec<_>, _>>()?
        } else {
            stmt.query_map(params![pattern], Self::map_connection_row)?
                .collect::<Result<Vec<_>, _>>()?
        };
        Ok(conns)
    }

    fn map_connection_row(row: &rusqlite::Row<'_>) -> Result<Connection, rusqlite::Error> {
        let conn_type_str: String = row.get(3)?;
        let connection_type: ConnectionType = match conn_type_str.as_str() {
            "postgres" => ConnectionType::Postgres,
            "mysql" => ConnectionType::MySQL,
            "sqlite" => ConnectionType::SQLite,
            "mongodb" => ConnectionType::MongoDB,
            "redis" => ConnectionType::Redis,
            "elasticsearch" => ConnectionType::Elasticsearch,
            "s3" => ConnectionType::S3,
            "amqp" => ConnectionType::Amqp,
            "kafka" => ConnectionType::Kafka,
            "nats" => ConnectionType::Nats,
            "smtp" => ConnectionType::Smtp,
            "memcached" => ConnectionType::Memcached,
            _ => ConnectionType::Postgres,
        };
        let config: serde_json::Value = row.get::<_, String>(4)
            .map(|s| serde_json::from_str(&s).unwrap_or_default())
            .unwrap_or_default();
        let tunnel_config: Option<serde_json::Value> = row.get::<_, Option<String>>(6)?
            .and_then(|s| serde_json::from_str(&s).ok());
        let ssl_config: Option<serde_json::Value> = row.get::<_, Option<String>>(7)?
            .and_then(|s| serde_json::from_str(&s).ok());
        let proxy_config: Option<serde_json::Value> = row.get::<_, Option<String>>(8)?
            .and_then(|s| serde_json::from_str(&s).ok());
        let tags: Vec<String> = row.get::<_, String>(9)
            .map(|s| serde_json::from_str(&s).unwrap_or_default())
            .unwrap_or_default();
        let read_only: bool = row.get::<_, Option<i32>>(14).unwrap_or(Some(0)).unwrap_or(0) != 0;
        let pinned: bool = row.get::<_, Option<i32>>(15).unwrap_or(Some(0)).unwrap_or(0) != 0;

        Ok(Connection {
            id: parse_uuid(&row.get::<_, String>(0)?)?,
            environment_id: parse_uuid(&row.get::<_, String>(1)?)?,
            name: row.get(2)?,
            connection_type,
            config,
            credential_ref: row.get(5)?,
            tunnel_config,
            ssl_config,
            proxy_config,
            tags,
            sort_order: row.get(10)?,
            read_only,
            pinned,
            created_at: row.get::<_, String>(11)?.parse().unwrap_or_default(),
            updated_at: row.get::<_, String>(12)?.parse().unwrap_or_default(),
            last_connected_at: row.get::<_, Option<String>>(13)?.and_then(|s| s.parse().ok()),
        })
    }

    // --- Saved Queries ---

    pub fn create_saved_query(&self, input: &CreateSavedQuery) -> Result<SavedQuery, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO saved_queries (id, project_id, connection_type, name, query_text, description, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![id.to_string(), input.project_id.to_string(), input.connection_type, input.name, input.query_text, input.description, now, now],
        )?;
        drop(conn);

        let conn = lock_db(self.db)?;
        conn.query_row(
            "SELECT id, project_id, connection_type, name, query_text, description, created_at, updated_at FROM saved_queries WHERE id = ?1",
            params![id.to_string()],
            |row| {
                Ok(SavedQuery {
                    id: parse_uuid(&row.get::<_, String>(0)?)?,
                    project_id: parse_uuid(&row.get::<_, String>(1)?)?,
                    connection_type: row.get(2)?,
                    name: row.get(3)?,
                    query_text: row.get(4)?,
                    description: row.get(5)?,
                    created_at: row.get::<_, String>(6)?.parse().unwrap_or_default(),
                    updated_at: row.get::<_, String>(7)?.parse().unwrap_or_default(),
                })
            },
        )
    }

    pub fn list_saved_queries(&self, project_id: Uuid) -> Result<Vec<SavedQuery>, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, connection_type, name, query_text, description, created_at, updated_at FROM saved_queries WHERE project_id = ?1 ORDER BY name",
        )?;
        let queries = stmt
            .query_map(params![project_id.to_string()], |row| {
                Ok(SavedQuery {
                    id: parse_uuid(&row.get::<_, String>(0)?)?,
                    project_id: parse_uuid(&row.get::<_, String>(1)?)?,
                    connection_type: row.get(2)?,
                    name: row.get(3)?,
                    query_text: row.get(4)?,
                    description: row.get(5)?,
                    created_at: row.get::<_, String>(6)?.parse().unwrap_or_default(),
                    updated_at: row.get::<_, String>(7)?.parse().unwrap_or_default(),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(queries)
    }

    pub fn delete_saved_query(&self, id: Uuid) -> Result<(), rusqlite::Error> {
        let conn = lock_db(self.db)?;
        conn.execute("DELETE FROM saved_queries WHERE id = ?1", params![id.to_string()])?;
        Ok(())
    }

    // --- Query History ---

    pub fn add_query_history(&self, connection_id: Uuid, query_text: &str, duration_ms: Option<i64>, row_count: Option<i64>, status: &str) -> Result<(), rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO query_history (id, connection_id, query_text, executed_at, duration_ms, row_count, status) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id.to_string(), connection_id.to_string(), query_text, now, duration_ms, row_count, status],
        )?;
        Ok(())
    }

    pub fn list_query_history(&self, connection_id: Uuid, limit: usize) -> Result<Vec<QueryHistory>, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let mut stmt = conn.prepare(
            "SELECT id, connection_id, query_text, executed_at, duration_ms, row_count, status FROM query_history WHERE connection_id = ?1 ORDER BY executed_at DESC LIMIT ?2",
        )?;
        let history = stmt
            .query_map(params![connection_id.to_string(), limit as i64], |row| {
                Ok(QueryHistory {
                    id: parse_uuid(&row.get::<_, String>(0)?)?,
                    connection_id: parse_uuid(&row.get::<_, String>(1)?)?,
                    query_text: row.get(2)?,
                    executed_at: row.get::<_, String>(3)?.parse().unwrap_or_default(),
                    duration_ms: row.get(4)?,
                    row_count: row.get(5)?,
                    status: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(history)
    }

    // --- Audit Log ---

    pub fn add_audit_log(&self, action: &str, entity_type: Option<&str>, entity_id: Option<&str>, details: Option<&serde_json::Value>) -> Result<(), rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let id = Uuid::new_v4();
        let now = Utc::now().to_rfc3339();
        let details_str = details.map(|v| serde_json::to_string(v).unwrap_or_default());

        conn.execute(
            "INSERT INTO audit_log (id, action, entity_type, entity_id, details, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id.to_string(), action, entity_type, entity_id, details_str, now],
        )?;
        Ok(())
    }

    // --- Settings ---

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, rusqlite::Error> {
        let conn = lock_db(self.db)?;
        let result = conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        );
        match result {
            Ok(value) => Ok(Some(value)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), rusqlite::Error> {
        let conn = lock_db(self.db)?;
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(())
    }
}

// Convenience wrappers for entity-specific repository access (used by tests and services)

pub struct ProjectRepository<'a>(Repository<'a>);

impl<'a> ProjectRepository<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self(Repository::new(db))
    }
    pub fn create(&self, input: CreateProject) -> Result<Project, rusqlite::Error> {
        self.0.create_project(&input)
    }
    pub fn get(&self, id: Uuid) -> Result<Project, rusqlite::Error> {
        self.0.get_project(id)
    }
    pub fn list(&self) -> Result<Vec<Project>, rusqlite::Error> {
        self.0.list_projects()
    }
    pub fn update(&self, id: Uuid, input: UpdateProject) -> Result<Project, rusqlite::Error> {
        self.0.update_project(id, &input)
    }
    pub fn delete(&self, id: Uuid) -> Result<(), rusqlite::Error> {
        self.0.delete_project(id)
    }
}

pub struct EnvironmentRepository<'a>(Repository<'a>);

impl<'a> EnvironmentRepository<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self(Repository::new(db))
    }
    pub fn create(&self, input: CreateEnvironment) -> Result<Environment, rusqlite::Error> {
        self.0.create_environment(&input)
    }
    pub fn get(&self, id: Uuid) -> Result<Environment, rusqlite::Error> {
        self.0.get_environment(id)
    }
    pub fn list_for_project(&self, project_id: Uuid) -> Result<Vec<Environment>, rusqlite::Error> {
        self.0.list_environments(project_id)
    }
    pub fn update(&self, id: Uuid, input: UpdateEnvironment) -> Result<Environment, rusqlite::Error> {
        self.0.update_environment(id, &input)
    }
    pub fn delete(&self, id: Uuid) -> Result<(), rusqlite::Error> {
        self.0.delete_environment(id)
    }
}

pub struct ConnectionRepository<'a>(Repository<'a>);

impl<'a> ConnectionRepository<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self(Repository::new(db))
    }
    pub fn create(&self, input: CreateConnection) -> Result<Connection, rusqlite::Error> {
        self.0.create_connection(&input)
    }
    pub fn get(&self, id: Uuid) -> Result<Connection, rusqlite::Error> {
        self.0.get_connection(id)
    }
    pub fn list_for_environment(&self, environment_id: Uuid) -> Result<Vec<Connection>, rusqlite::Error> {
        self.0.list_connections(environment_id)
    }
    pub fn update(&self, id: Uuid, input: UpdateConnection) -> Result<Connection, rusqlite::Error> {
        self.0.update_connection(id, &input)
    }
    pub fn delete(&self, id: Uuid) -> Result<(), rusqlite::Error> {
        self.0.delete_connection(id)
    }
}
