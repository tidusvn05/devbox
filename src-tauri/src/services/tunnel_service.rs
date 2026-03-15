use crate::tunnel::manager::TunnelManager;
use crate::tunnel::{TunnelConfig, TunnelStatus};
use uuid::Uuid;

pub struct TunnelService {
    manager: TunnelManager,
}

impl TunnelService {
    pub fn new() -> Self {
        Self {
            manager: TunnelManager::new(),
        }
    }

    pub async fn start_tunnel(&self, connection_id: Uuid, config: TunnelConfig) -> Result<u16, String> {
        self.manager
            .start_tunnel(connection_id, config)
            .await
            .map_err(|e| e.to_string())
    }

    pub async fn stop_tunnel(&self, connection_id: Uuid) -> Result<(), String> {
        self.manager
            .stop_tunnel(connection_id)
            .await
            .map_err(|e| e.to_string())
    }

    pub async fn get_tunnel_status(&self, connection_id: Uuid) -> Option<TunnelStatus> {
        self.manager.get_status(connection_id).await
    }

    pub async fn list_tunnels(&self) -> Vec<(Uuid, TunnelStatus, u16)> {
        self.manager.list_tunnels().await
    }
}

impl Default for TunnelService {
    fn default() -> Self {
        Self::new()
    }
}
