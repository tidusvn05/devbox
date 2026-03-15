use crate::services::scanner_service::{DetectedConnectionInfo, ScanResult, ScannerService};

#[tauri::command]
pub async fn scan_directory(path: String) -> Result<ScanResult, String> {
    let scanner = ScannerService::new();
    scanner.scan_directory(&path).await
}

#[tauri::command]
pub async fn scan_file(path: String) -> Result<ScanResult, String> {
    let scanner = ScannerService::new();
    scanner.scan_file(&path).await
}

#[tauri::command]
pub fn parse_connection_uri(uri: String) -> Result<DetectedConnectionInfo, String> {
    let scanner = ScannerService::new();
    scanner.parse_uri(&uri)
}
