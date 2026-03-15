use crate::tunnel::manager::TunnelManager;
use crate::tunnel::{TunnelConfig, TunnelStatus};
use tauri::State;
use uuid::Uuid;

#[tauri::command]
pub async fn start_tunnel(
    manager: State<'_, TunnelManager>,
    connection_id: String,
    config: TunnelConfig,
) -> Result<u16, String> {
    let uuid = Uuid::parse_str(&connection_id).map_err(|e| e.to_string())?;
    manager.start_tunnel(uuid, config).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn stop_tunnel(
    manager: State<'_, TunnelManager>,
    connection_id: String,
) -> Result<(), String> {
    let uuid = Uuid::parse_str(&connection_id).map_err(|e| e.to_string())?;
    manager.stop_tunnel(uuid).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_tunnel_status(
    manager: State<'_, TunnelManager>,
    connection_id: String,
) -> Result<Option<TunnelStatus>, String> {
    let uuid = Uuid::parse_str(&connection_id).map_err(|e| e.to_string())?;
    Ok(manager.get_status(uuid).await)
}

#[tauri::command]
pub async fn list_tunnels(
    manager: State<'_, TunnelManager>,
) -> Result<Vec<(String, TunnelStatus, u16)>, String> {
    let tunnels = manager.list_tunnels().await;
    Ok(tunnels.into_iter().map(|(id, status, port)| (id.to_string(), status, port)).collect())
}
