use crate::db::Database;
use crate::services::import_export_service::{ExportOptions, ImportExportService, ImportResult};
use tauri::State;

#[tauri::command]
pub async fn export_projects(
    db: State<'_, Database>,
    project_ids: Vec<String>,
    include_credentials: bool,
    password: Option<String>,
) -> Result<Vec<u8>, String> {
    let service = ImportExportService::with_db(&db);
    service
        .export(ExportOptions {
            project_ids,
            include_credentials,
            password,
        })
        .await
}

#[tauri::command]
pub async fn import_projects(
    data: Vec<u8>,
    password: Option<String>,
) -> Result<ImportResult, String> {
    let service = ImportExportService::new();
    service.import(&data, password.as_deref()).await
}

#[tauri::command]
pub async fn export_json(
    db: State<'_, Database>,
    project_ids: Vec<String>,
) -> Result<String, String> {
    let service = ImportExportService::with_db(&db);
    service.export_json(project_ids).await
}

#[tauri::command]
pub async fn import_json(json: String) -> Result<ImportResult, String> {
    let service = ImportExportService::new();
    service.import_json(&json).await
}
