use crate::db::Database;
use crate::db::repository::Repository;
use crate::drivers::DriverRegistry;
use crate::models::*;
use crate::security::KeychainService;
use tauri::State;

/// Validate that a string field is within reasonable bounds.
fn validate_name(name: &str, field: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(format!("{} cannot be empty", field));
    }
    if name.len() > 255 {
        return Err(format!("{} must be 255 characters or less", field));
    }
    Ok(())
}

fn parse_connection_type(s: &str) -> Result<ConnectionType, String> {
    match s {
        "postgres" => Ok(ConnectionType::Postgres),
        "mysql" => Ok(ConnectionType::MySQL),
        "sqlite" => Ok(ConnectionType::SQLite),
        "mongodb" => Ok(ConnectionType::MongoDB),
        "redis" => Ok(ConnectionType::Redis),
        "elasticsearch" => Ok(ConnectionType::Elasticsearch),
        "s3" => Ok(ConnectionType::S3),
        "amqp" => Ok(ConnectionType::Amqp),
        "kafka" => Ok(ConnectionType::Kafka),
        "nats" => Ok(ConnectionType::Nats),
        "smtp" => Ok(ConnectionType::Smtp),
        "memcached" => Ok(ConnectionType::Memcached),
        other => Err(format!("Invalid connection type: {}", other)),
    }
}

#[tauri::command]
pub fn create_connection(
    db: State<'_, Database>,
    _keychain: State<'_, KeychainService>,
    _registry: State<'_, DriverRegistry>,
    environment_id: String,
    name: String,
    connection_type: String,
    config: serde_json::Value,
    credential_ref: Option<String>,
    tunnel_config: Option<serde_json::Value>,
    ssl_config: Option<serde_json::Value>,
    proxy_config: Option<serde_json::Value>,
    tags: Option<Vec<String>>,
    read_only: Option<bool>,
) -> Result<Connection, String> {
    validate_name(&name, "Connection name")?;
    let env_uuid = uuid::Uuid::parse_str(&environment_id).map_err(|e| e.to_string())?;
    let conn_type = parse_connection_type(&connection_type)?;

    let service = crate::services::ConnectionService::new(&db, &_keychain, &_registry);
    service.create_connection(CreateConnection {
        environment_id: env_uuid,
        name,
        connection_type: conn_type,
        config,
        credential_ref,
        tunnel_config,
        ssl_config,
        proxy_config,
        tags,
        read_only,
    })
}

#[tauri::command]
pub fn get_connection(
    db: State<'_, Database>,
    keychain: State<'_, KeychainService>,
    registry: State<'_, DriverRegistry>,
    id: String,
) -> Result<Connection, String> {
    let uuid = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let service = crate::services::ConnectionService::new(&db, &keychain, &registry);
    service.get_connection(uuid)
}

#[tauri::command]
pub fn list_connections(
    db: State<'_, Database>,
    keychain: State<'_, KeychainService>,
    registry: State<'_, DriverRegistry>,
    environment_id: String,
) -> Result<Vec<Connection>, String> {
    let env_uuid = uuid::Uuid::parse_str(&environment_id).map_err(|e| e.to_string())?;
    let service = crate::services::ConnectionService::new(&db, &keychain, &registry);
    service.list_connections(env_uuid)
}

#[tauri::command]
pub fn delete_connection(
    db: State<'_, Database>,
    keychain: State<'_, KeychainService>,
    registry: State<'_, DriverRegistry>,
    id: String,
) -> Result<(), String> {
    let uuid = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let service = crate::services::ConnectionService::new(&db, &keychain, &registry);
    service.delete_connection(uuid)
}

#[tauri::command]
pub async fn test_connection(
    db: State<'_, Database>,
    keychain: State<'_, KeychainService>,
    registry: State<'_, DriverRegistry>,
    id: String,
) -> Result<ConnectionTestResult, String> {
    let uuid = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let service = crate::services::ConnectionService::new(&db, &keychain, &registry);
    service.test_connection(uuid).await
}

#[tauri::command]
pub fn store_credential(
    keychain: State<'_, KeychainService>,
    connection_id: String,
    secret: String,
) -> Result<(), String> {
    keychain.store_credential(&connection_id, &secret).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_driver_schema(
    registry: State<'_, DriverRegistry>,
    driver_type: String,
) -> Result<Vec<crate::drivers::ConfigField>, String> {
    let driver = registry.get(&driver_type)
        .ok_or_else(|| format!("Unknown driver type: {}", driver_type))?;
    Ok(driver.config_schema())
}

// --- New P0/P1/P2 commands ---

/// [P0] Search connections across name, host, tags, and connection_type.
#[tauri::command]
pub fn search_connections(
    db: State<'_, Database>,
    query: String,
    project_id: Option<String>,
) -> Result<Vec<Connection>, String> {
    let project_uuid = project_id
        .map(|id| uuid::Uuid::parse_str(&id).map_err(|e| e.to_string()))
        .transpose()?;
    let repo = Repository::new(&db);
    repo.search_connections(&query, project_uuid).map_err(|e| e.to_string())
}

/// [P1] Test a connection by config (without saving first).
#[tauri::command]
pub async fn test_connection_config(
    registry: State<'_, DriverRegistry>,
    connection_type: String,
    config: serde_json::Value,
) -> Result<ConnectionTestResult, String> {
    let conn_type = parse_connection_type(&connection_type)?;
    let driver = registry.get(conn_type.as_str())
        .ok_or_else(|| format!("No driver found for type: {}", conn_type))?;

    let conn_config: ConnectionConfig = serde_json::from_value(config)
        .map_err(|e| format!("Invalid connection config: {}", e))?;

    driver.test_connection(&conn_config).await.map_err(|e| e.to_string())
}

/// [P1] Clone a connection to a target environment.
#[tauri::command]
pub fn clone_connection(
    db: State<'_, Database>,
    keychain: State<'_, KeychainService>,
    registry: State<'_, DriverRegistry>,
    connection_id: String,
    target_environment_id: String,
    new_name: Option<String>,
) -> Result<Connection, String> {
    let conn_uuid = uuid::Uuid::parse_str(&connection_id).map_err(|e| e.to_string())?;
    let target_env_uuid = uuid::Uuid::parse_str(&target_environment_id).map_err(|e| e.to_string())?;

    let service = crate::services::ConnectionService::new(&db, &keychain, &registry);
    let source = service.get_connection(conn_uuid)?;

    let name = new_name.unwrap_or_else(|| format!("{} (copy)", source.name));
    validate_name(&name, "Connection name")?;

    service.create_connection(CreateConnection {
        environment_id: target_env_uuid,
        name,
        connection_type: source.connection_type,
        config: source.config,
        credential_ref: source.credential_ref,
        tunnel_config: source.tunnel_config,
        ssl_config: source.ssl_config,
        proxy_config: source.proxy_config,
        tags: Some(source.tags),
        read_only: Some(source.read_only),
    })
}

/// [P1] Run connection diagnostics: DNS → port → TLS → auth.
#[tauri::command]
pub async fn diagnose_connection(
    db: State<'_, Database>,
    keychain: State<'_, KeychainService>,
    registry: State<'_, DriverRegistry>,
    connection_id: String,
) -> Result<Vec<DiagnosticStep>, String> {
    let conn_uuid = uuid::Uuid::parse_str(&connection_id).map_err(|e| e.to_string())?;
    let service = crate::services::ConnectionService::new(&db, &keychain, &registry);
    service.diagnose_connection(conn_uuid).await
}

/// [P1] Quick connect: create project + environment + connection in one step.
#[tauri::command]
pub fn quick_connect(
    db: State<'_, Database>,
    keychain: State<'_, KeychainService>,
    registry: State<'_, DriverRegistry>,
    connection_type: String,
    config: serde_json::Value,
    name: Option<String>,
) -> Result<serde_json::Value, String> {
    let conn_type = parse_connection_type(&connection_type)?;
    let conn_name = name.unwrap_or_else(|| format!("{} connection", connection_type));
    validate_name(&conn_name, "Connection name")?;

    let repo = Repository::new(&db);

    // Find or create "Quick Connections" project
    let projects = repo.list_projects().map_err(|e| e.to_string())?;
    let project = if let Some(p) = projects.iter().find(|p| p.name == "Quick Connections") {
        p.clone()
    } else {
        repo.create_project(&CreateProject {
            name: "Quick Connections".to_string(),
            description: Some("Auto-created for quick connections".to_string()),
            color: Some("#6366f1".to_string()),
            icon: Some("zap".to_string()),
            directory: None,
            folder: None,
        }).map_err(|e| e.to_string())?
    };

    // Find or create "Default" environment
    let envs = repo.list_environments(project.id).map_err(|e| e.to_string())?;
    let env = if let Some(e) = envs.iter().find(|e| e.name == "Default") {
        e.clone()
    } else {
        repo.create_environment(&CreateEnvironment {
            project_id: project.id,
            name: "Default".to_string(),
            color: Some("#22c55e".to_string()),
        }).map_err(|e| e.to_string())?
    };

    // Create the connection
    let service = crate::services::ConnectionService::new(&db, &keychain, &registry);
    let connection = service.create_connection(CreateConnection {
        environment_id: env.id,
        name: conn_name,
        connection_type: conn_type,
        config,
        credential_ref: None,
        tunnel_config: None,
        ssl_config: None,
        proxy_config: None,
        tags: None,
        read_only: None,
    })?;

    Ok(serde_json::json!({
        "connection_id": connection.id,
        "project_id": project.id,
        "environment_id": env.id,
    }))
}

/// [P1] Update connection (for read_only toggle, pinning, etc.)
#[tauri::command]
pub fn update_connection(
    db: State<'_, Database>,
    id: String,
    name: Option<String>,
    config: Option<serde_json::Value>,
    credential_ref: Option<String>,
    tunnel_config: Option<serde_json::Value>,
    ssl_config: Option<serde_json::Value>,
    proxy_config: Option<serde_json::Value>,
    tags: Option<Vec<String>>,
    sort_order: Option<i32>,
    read_only: Option<bool>,
    pinned: Option<bool>,
) -> Result<Connection, String> {
    let uuid = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let repo = Repository::new(&db);
    repo.update_connection(uuid, &UpdateConnection {
        name,
        config,
        credential_ref,
        tunnel_config,
        ssl_config,
        proxy_config,
        tags,
        sort_order,
        read_only,
        pinned,
    }).map_err(|e| e.to_string())
}
