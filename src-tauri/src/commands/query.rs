use crate::db::Database;
use crate::db::repository::Repository;
use crate::drivers::DriverRegistry;
use crate::models::*;
use crate::security::KeychainService;
use crate::services::ConnectionPool;
use tauri::State;

#[tauri::command]
pub async fn execute_query(
    db: State<'_, Database>,
    keychain: State<'_, KeychainService>,
    registry: State<'_, DriverRegistry>,
    pool: State<'_, ConnectionPool>,
    connection_id: String,
    query: String,
) -> Result<QueryResult, String> {
    let conn_uuid = uuid::Uuid::parse_str(&connection_id).map_err(|e| e.to_string())?;

    // Fetch connection metadata from DB
    let repo = Repository::new(&db);
    let db_conn = repo.get_connection(conn_uuid).map_err(|e| e.to_string())?;

    // Enforce read-only mode
    if db_conn.read_only {
        let trimmed = query.trim().to_uppercase();
        let is_read_only = trimmed.starts_with("SELECT")
            || trimmed.starts_with("SHOW")
            || trimmed.starts_with("DESCRIBE")
            || trimmed.starts_with("EXPLAIN")
            || trimmed.starts_with("DESC ")
            || trimmed.starts_with("\\D");
        if !is_read_only {
            return Err("This connection is in read-only mode. Only SELECT, SHOW, DESCRIBE, and EXPLAIN queries are allowed.".to_string());
        }
    }

    // Get or establish active connection from pool
    let active_conn = pool
        .get_or_connect(conn_uuid, &db_conn, &registry, &keychain)
        .await?;

    // Execute query
    let start = std::time::Instant::now();
    let result = active_conn.execute_query(&query).await;
    let duration_ms = start.elapsed().as_millis() as i64;

    // Record in query history
    let (status, row_count) = match &result {
        Ok(r) => ("success", Some(r.row_count as i64)),
        Err(_) => ("error", None),
    };
    let _ = repo.add_query_history(conn_uuid, &query, Some(duration_ms), row_count, status);

    result.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_saved_query(
    db: State<'_, Database>,
    project_id: String,
    connection_type: String,
    name: String,
    query_text: String,
    description: Option<String>,
) -> Result<SavedQuery, String> {
    let project_uuid = uuid::Uuid::parse_str(&project_id).map_err(|e| e.to_string())?;
    let repo = Repository::new(&db);
    repo.create_saved_query(&CreateSavedQuery {
        project_id: project_uuid,
        connection_type,
        name,
        query_text,
        description,
    })
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_saved_queries(
    db: State<'_, Database>,
    project_id: String,
) -> Result<Vec<SavedQuery>, String> {
    let project_uuid = uuid::Uuid::parse_str(&project_id).map_err(|e| e.to_string())?;
    let repo = Repository::new(&db);
    repo.list_saved_queries(project_uuid).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_saved_query(db: State<'_, Database>, id: String) -> Result<(), String> {
    let uuid = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let repo = Repository::new(&db);
    repo.delete_saved_query(uuid).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_query_history(
    db: State<'_, Database>,
    connection_id: String,
    limit: Option<usize>,
) -> Result<Vec<QueryHistory>, String> {
    let conn_uuid = uuid::Uuid::parse_str(&connection_id).map_err(|e| e.to_string())?;
    let repo = Repository::new(&db);
    repo.list_query_history(conn_uuid, limit.unwrap_or(100))
        .map_err(|e| e.to_string())
}
