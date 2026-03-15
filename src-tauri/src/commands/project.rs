use crate::db::Database;
use crate::models::*;
use tauri::State;

#[tauri::command]
pub fn create_project(db: State<'_, Database>, name: String, description: Option<String>, color: Option<String>, icon: Option<String>, directory: Option<String>, folder: Option<String>) -> Result<Project, String> {
    let service = crate::services::ProjectService::new(&db);
    service.create_project(CreateProject { name, description, color, icon, directory, folder })
}

#[tauri::command]
pub fn get_project(db: State<'_, Database>, id: String) -> Result<Project, String> {
    let uuid = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let service = crate::services::ProjectService::new(&db);
    service.get_project(uuid)
}

#[tauri::command]
pub fn list_projects(db: State<'_, Database>) -> Result<Vec<Project>, String> {
    let service = crate::services::ProjectService::new(&db);
    service.list_projects()
}

#[tauri::command]
pub fn update_project(db: State<'_, Database>, id: String, name: Option<String>, description: Option<String>, color: Option<String>, icon: Option<String>, directory: Option<String>, sort_order: Option<i32>, folder: Option<String>) -> Result<Project, String> {
    let uuid = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let service = crate::services::ProjectService::new(&db);
    service.update_project(uuid, UpdateProject { name, description, color, icon, directory, sort_order, folder })
}

#[tauri::command]
pub fn delete_project(db: State<'_, Database>, id: String) -> Result<(), String> {
    let uuid = uuid::Uuid::parse_str(&id).map_err(|e| e.to_string())?;
    let service = crate::services::ProjectService::new(&db);
    service.delete_project(uuid)
}
