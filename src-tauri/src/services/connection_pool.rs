use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::RwLock;
use uuid::Uuid;

use crate::drivers::{ActiveConnection, DriverRegistry};
use crate::models::ConnectionConfig;
use crate::security::KeychainService;

/// Manages a pool of active database connections indexed by connection UUID.
pub struct ConnectionPool {
    connections: Arc<RwLock<HashMap<Uuid, Arc<dyn ActiveConnection>>>>,
}

impl ConnectionPool {
    pub fn new() -> Self {
        Self {
            connections: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Get an existing connection or establish a new one.
    /// Uses a single write lock scope to avoid TOCTOU race conditions.
    pub async fn get_or_connect(
        &self,
        connection_id: Uuid,
        db_conn: &crate::models::Connection,
        registry: &DriverRegistry,
        keychain: &KeychainService,
    ) -> Result<Arc<dyn ActiveConnection>, String> {
        // Use a single write lock to check and create atomically
        let mut pool = self.connections.write().await;

        // Check if we have a live connection
        if let Some(conn) = pool.get(&connection_id) {
            if conn.is_alive().await {
                return Ok(Arc::clone(conn));
            }
        }

        // Build config (fetching credentials from keychain)
        let config = self.build_config(db_conn, keychain)?;

        // Get driver
        let driver = registry
            .get(db_conn.connection_type.as_str())
            .ok_or_else(|| format!("No driver for type: {}", db_conn.connection_type))?;

        // Connect
        let active_conn = driver
            .connect(&config)
            .await
            .map_err(|e| e.to_string())?;

        let conn_arc: Arc<dyn ActiveConnection> = Arc::from(active_conn);

        // Store
        pool.insert(connection_id, Arc::clone(&conn_arc));

        Ok(conn_arc)
    }

    /// Remove a connection from the pool (e.g., after deletion).
    pub async fn remove(&self, connection_id: Uuid) {
        let mut pool = self.connections.write().await;
        if let Some(conn) = pool.remove(&connection_id) {
            let _ = conn.close().await;
        }
    }

    /// Close all connections and clear the pool.
    pub async fn close_all(&self) {
        let mut pool = self.connections.write().await;
        for (_, conn) in pool.drain() {
            let _ = conn.close().await;
        }
    }

    fn build_config(
        &self,
        conn: &crate::models::Connection,
        keychain: &KeychainService,
    ) -> Result<ConnectionConfig, String> {
        let mut config: ConnectionConfig = serde_json::from_value(conn.config.clone())
            .map_err(|e| format!("Invalid connection config: {}", e))?;

        // Resolve credentials from keychain
        if let Some(ref cred_ref) = conn.credential_ref {
            if let Ok(secret) = keychain.get_credential(cred_ref) {
                // The secret is a JSON object with optional fields
                if let Ok(creds) = serde_json::from_str::<serde_json::Value>(&secret) {
                    if let Some(pw) = creds.get("password").and_then(|v| v.as_str()) {
                        config.password = Some(pw.to_string());
                    }
                    // Merge other credential fields into extra
                    if let Some(obj) = creds.as_object() {
                        for (k, v) in obj {
                            if k != "password" {
                                config.extra[k] = v.clone();
                            }
                        }
                    }
                } else {
                    // Raw password string
                    config.password = Some(secret);
                }
            }
        }

        Ok(config)
    }
}

impl Default for ConnectionPool {
    fn default() -> Self {
        Self::new()
    }
}
