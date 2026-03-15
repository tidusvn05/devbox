use crate::db::Database;
use crate::models::*;
use tauri::State;

#[tauri::command]
pub fn create_environment(db: State<'_, Database>, project_id: String, name: String, color: Option<String>) -> Result<Environment, String> {
    let project_uuid = uuid::Uuid::parse_str(&project_id).map_err(|e| e.to_string())?;
    let service = crate::services::ProjectService::new(&db);
    service.create_environment(CreateEnvironment { project_id: project_uuid, name, color })
}

#[tauri::command]
pub fn list_environments(db: State<'_, Database>, project_id: String) -> Result<Vec<Environment>, String> {
    let project_uuid = uuid::Uuid::parse_str(&project_id).map_err(|e| e.to_string())?;
    let service = crate::services::ProjectService::new(&db);
    service.list_environments(project_uuid)
}

#[tauri::command]
pub fn update_environment(db: State<'_, Database>, id: String, name: Option<String>, color: Option<String>, sort_order: Option<i32>) -> Result<Environment, String> {
    let uuid = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let service = crate::services::ProjectService::new(&db);
    service.update_environment(uuid, UpdateEnvironment { name, color, sort_order })
}

#[tauri::command]
pub fn delete_environment(db: State<'_, Database>, id: String) -> Result<(), String> {
    let uuid = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let service = crate::services::ProjectService::new(&db);
    service.delete_environment(uuid)
}
