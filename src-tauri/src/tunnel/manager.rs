use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, Mutex};
use uuid::Uuid;

use russh::client;
use russh::keys::load_secret_key;
use russh::keys::key::PublicKey;

use super::{SshAuthMethod, TunnelConfig, TunnelStatus};
use crate::tunnel::health::{HealthConfig, HealthMonitor};

// ---------------------------------------------------------------------------
// Known hosts store for TOFU (Trust On First Use)
// ---------------------------------------------------------------------------

fn known_hosts_path() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".devbox").join("known_hosts")
}

/// Load the known hosts file as a map of "host:port" -> hex-encoded key fingerprint.
fn load_known_hosts() -> HashMap<String, String> {
    let path = known_hosts_path();
    let mut map = HashMap::new();
    if let Ok(content) = std::fs::read_to_string(&path) {
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((host_port, fingerprint)) = line.split_once(' ') {
                map.insert(host_port.to_string(), fingerprint.to_string());
            }
        }
    }
    map
}

/// Save a host key fingerprint to the known_hosts file.
fn save_known_host(host_port: &str, fingerprint: &str) -> Result<(), std::io::Error> {
    let path = known_hosts_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    writeln!(file, "{} {}", host_port, fingerprint)?;
    Ok(())
}

/// Compute a hex-encoded fingerprint of a public key using its Debug representation.
fn key_fingerprint(key: &PublicKey) -> String {
    let key_data = format!("{:?}", key);
    let hash = {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        key_data.hash(&mut hasher);
        hasher.finish()
    };
    format!("{:016x}", hash)
}

// ---------------------------------------------------------------------------
// SSH client handler (TOFU – Trust On First Use with known_hosts)
// ---------------------------------------------------------------------------

struct SshClientHandler {
    host_port: String,
}

#[async_trait]
impl client::Handler for SshClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_public_key: &PublicKey,
    ) -> Result<bool, Self::Error> {
        let fingerprint = key_fingerprint(server_public_key);
        let known_hosts = load_known_hosts();

        if let Some(stored_fp) = known_hosts.get(&self.host_port) {
            if *stored_fp == fingerprint {
                // Key matches stored fingerprint
                Ok(true)
            } else {
                // Key mismatch — potential MITM
                tracing::error!(
                    host = %self.host_port,
                    expected = %stored_fp,
                    got = %fingerprint,
                    "SSH host key mismatch! Possible man-in-the-middle attack."
                );
                Ok(false)
            }
        } else {
            // First connection (TOFU): store the key and accept
            tracing::info!(
                host = %self.host_port,
                fingerprint = %fingerprint,
                "First connection to host, storing key fingerprint (TOFU)"
            );
            if let Err(e) = save_known_host(&self.host_port, &fingerprint) {
                tracing::warn!("Failed to save known host: {}", e);
            }
            Ok(true)
        }
    }
}

// ---------------------------------------------------------------------------
// TunnelHandle
// ---------------------------------------------------------------------------

pub struct TunnelHandle {
    pub connection_id: Uuid,
    pub config: TunnelConfig,
    pub local_port: u16,
    pub status: TunnelStatus,
    pub shutdown_tx: broadcast::Sender<()>,
}

// ---------------------------------------------------------------------------
// TunnelManager
// ---------------------------------------------------------------------------

pub struct TunnelManager {
    tunnels: Arc<Mutex<HashMap<Uuid, TunnelHandle>>>,
}

impl TunnelManager {
    pub fn new() -> Self {
        Self {
            tunnels: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Start an SSH tunnel for a connection.
    /// Returns the local port that the tunnel is listening on.
    pub async fn start_tunnel(
        &self,
        connection_id: Uuid,
        config: TunnelConfig,
    ) -> Result<u16, TunnelError> {
        // 1. Bind local port (0 = OS auto-assigns a free port).
        let bind_port = config.local_port.unwrap_or(0);
        let listener = TcpListener::bind(format!("127.0.0.1:{}", bind_port))
            .await
            .map_err(|e| TunnelError::PortError(e.to_string()))?;
        let local_port = listener
            .local_addr()
            .map_err(|e| TunnelError::PortError(e.to_string()))?
            .port();

        // 2. Shutdown broadcast channel – sending a message stops the loop.
        let (shutdown_tx, shutdown_rx) = broadcast::channel::<()>(1);

        // 3. Spawn the accept loop in the background.
        let config_clone = config.clone();
        tokio::spawn(run_tunnel_accept_loop(listener, config_clone, shutdown_rx));

        // 4. Store the handle.
        let handle = TunnelHandle {
            connection_id,
            config,
            local_port,
            status: TunnelStatus::Connected,
            shutdown_tx,
        };

        let mut tunnels = self.tunnels.lock().await;
        tunnels.insert(connection_id, handle);

        tracing::info!(
            connection_id = %connection_id,
            local_port,
            "SSH tunnel started"
        );

        // Auto-attach health monitor
        drop(tunnels);
        let health_config = HealthConfig {
            local_port,
            ..HealthConfig::default()
        };
        if let Err(e) = self.with_health_monitor(connection_id, health_config).await {
            tracing::warn!(connection_id = %connection_id, error = %e, "Failed to attach health monitor");
        }

        Ok(local_port)
    }

    /// Stop an active tunnel and all of its forwarded connections.
    pub async fn stop_tunnel(&self, connection_id: Uuid) -> Result<(), TunnelError> {
        let mut tunnels = self.tunnels.lock().await;
        if let Some(handle) = tunnels.remove(&connection_id) {
            // Broadcast the shutdown signal; the accept loop and all per-connection
            // tasks subscribe to this channel.
            let _ = handle.shutdown_tx.send(());
            tracing::info!(connection_id = %connection_id, "SSH tunnel stopped");
            Ok(())
        } else {
            Err(TunnelError::NotFound(connection_id))
        }
    }

    /// Get the status of a tunnel.
    pub async fn get_status(&self, connection_id: Uuid) -> Option<TunnelStatus> {
        let tunnels = self.tunnels.lock().await;
        tunnels.get(&connection_id).map(|h| h.status)
    }

    /// Get all active tunnel statuses.
    pub async fn list_tunnels(&self) -> Vec<(Uuid, TunnelStatus, u16)> {
        let tunnels = self.tunnels.lock().await;
        tunnels
            .iter()
            .map(|(id, h)| (*id, h.status, h.local_port))
            .collect()
    }

    /// Attach a health-monitor background task to an existing tunnel.
    pub async fn with_health_monitor(
        &self,
        connection_id: Uuid,
        health_config: HealthConfig,
    ) -> Result<(), TunnelError> {
        let tunnels = self.tunnels.lock().await;
        let handle = tunnels
            .get(&connection_id)
            .ok_or(TunnelError::NotFound(connection_id))?;

        let shutdown_rx = handle.shutdown_tx.subscribe();
        let monitor = HealthMonitor::new(health_config);
        tokio::spawn(async move {
            monitor.run_health_loop(shutdown_rx).await;
        });

        Ok(())
    }
}

impl Default for TunnelManager {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// Accept loop
// ---------------------------------------------------------------------------

/// Runs on a background task; accepts new TCP connections on `listener` and
/// spawns a forwarding task for each one.  Exits when `shutdown` fires.
async fn run_tunnel_accept_loop(
    listener: TcpListener,
    config: TunnelConfig,
    mut shutdown: broadcast::Receiver<()>,
) {
    loop {
        tokio::select! {
            result = listener.accept() => {
                match result {
                    Ok((stream, peer)) => {
                        tracing::debug!(peer = %peer, "New TCP connection on tunnel");
                        let cfg = config.clone();
                        tokio::spawn(async move {
                            if let Err(e) = handle_tunnel_connection(stream, cfg).await {
                                tracing::error!("Tunnel connection error: {}", e);
                            }
                        });
                    }
                    Err(e) => {
                        tracing::error!("TCP accept error on tunnel: {}", e);
                        break;
                    }
                }
            }
            _ = shutdown.recv() => {
                tracing::info!("Tunnel accept loop received shutdown signal");
                break;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Per-connection forwarding task
// ---------------------------------------------------------------------------

/// For each inbound TCP connection:
///  1. Open (chain of) SSH connection(s) honouring jump hosts.
///  2. Open a `direct-tcpip` channel to the final remote host:port.
///  3. Bidirectionally pipe data between the TCP stream and the SSH channel.
async fn handle_tunnel_connection(
    stream: TcpStream,
    config: TunnelConfig,
) -> Result<(), TunnelError> {
    // 1. Connect SSH (with optional jump-host chaining).
    let session = connect_ssh(&config).await?;

    // 2. Open the forwarding channel.
    let channel = session
        .channel_open_direct_tcpip(
            config.remote_host.as_str(),
            config.remote_port as u32,
            "127.0.0.1",
            0,
        )
        .await
        .map_err(|e| TunnelError::SshError(e.to_string()))?;

    // 3. Convert the SSH channel to an AsyncRead+AsyncWrite stream.
    let mut ssh_stream = channel.into_stream();

    // 4. Bidirectional copy between the TCP stream and the SSH channel stream.
    //    copy_bidirectional requires both sides to implement AsyncRead+AsyncWrite,
    //    so we use the unsplit TcpStream directly.
    let mut tcp_stream = stream;
    tokio::io::copy_bidirectional(&mut tcp_stream, &mut ssh_stream)
        .await
        .map_err(|e| TunnelError::SshError(e.to_string()))?;

    Ok(())
}

// ---------------------------------------------------------------------------
// SSH connection helper
// ---------------------------------------------------------------------------

/// Establishes an SSH session to `config.ssh_host`, chaining through any
/// `config.jump_hosts` first.
///
/// Jump-host chaining works by opening a `direct-tcpip` channel through the
/// previous hop and piping the next SSH handshake over that channel.  russh
/// supports `connect_stream` for this purpose.
async fn connect_ssh(config: &TunnelConfig) -> Result<client::Handle<SshClientHandler>, TunnelError> {
    if config.jump_hosts.is_empty() {
        // Direct connection.
        connect_ssh_direct(&config.ssh_host, config.ssh_port, &config.ssh_user, &config.auth_method).await
    } else {
        // Build a chain: jump[0] -> jump[1] -> … -> final target.
        // Start by connecting to the first jump host directly.
        let first_jump = &config.jump_hosts[0];
        let mut current_session = connect_ssh_direct(
            &first_jump.host,
            first_jump.port,
            &first_jump.user,
            &first_jump.auth_method,
        )
        .await?;

        // Each subsequent jump host is reached via a direct-tcpip channel through
        // the current session.
        for jump in &config.jump_hosts[1..] {
            let channel = current_session
                .channel_open_direct_tcpip(
                    jump.host.as_str(),
                    jump.port as u32,
                    "127.0.0.1",
                    0,
                )
                .await
                .map_err(|e| TunnelError::SshError(e.to_string()))?;

            let stream = channel.into_stream();
            current_session = connect_ssh_over_stream(
                stream,
                &jump.user,
                &jump.auth_method,
            )
            .await?;
        }

        // Final hop: reach the actual target through the last jump session.
        let channel = current_session
            .channel_open_direct_tcpip(
                config.ssh_host.as_str(),
                config.ssh_port as u32,
                "127.0.0.1",
                0,
            )
            .await
            .map_err(|e| TunnelError::SshError(e.to_string()))?;

        let stream = channel.into_stream();
        connect_ssh_over_stream(stream, &config.ssh_user, &config.auth_method).await
    }
}

/// Open an SSH session to `host:port` over a plain TCP connection.
async fn connect_ssh_direct(
    host: &str,
    port: u16,
    user: &str,
    auth_method: &SshAuthMethod,
) -> Result<client::Handle<SshClientHandler>, TunnelError> {
    let ssh_config = Arc::new(client::Config {
        inactivity_timeout: Some(Duration::from_secs(60)),
        ..Default::default()
    });

    let handler = SshClientHandler {
        host_port: format!("{}:{}", host, port),
    };
    let mut session = client::connect(ssh_config, (host, port), handler)
        .await
        .map_err(|e| TunnelError::SshError(format!("connect to {}:{} failed: {}", host, port, e)))?;

    authenticate(&mut session, user, auth_method).await?;
    Ok(session)
}

/// Open an SSH session over an existing stream (used for jump-host hops).
async fn connect_ssh_over_stream<S>(
    stream: S,
    user: &str,
    auth_method: &SshAuthMethod,
) -> Result<client::Handle<SshClientHandler>, TunnelError>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let ssh_config = Arc::new(client::Config {
        inactivity_timeout: Some(Duration::from_secs(60)),
        ..Default::default()
    });

    let handler = SshClientHandler {
        host_port: format!("stream-hop-{}", user),
    };
    let mut session = client::connect_stream(ssh_config, stream, handler)
        .await
        .map_err(|e| TunnelError::SshError(format!("connect_stream failed: {}", e)))?;

    authenticate(&mut session, user, auth_method).await?;
    Ok(session)
}

/// Authenticate a russh session using the provided auth method.
async fn authenticate(
    session: &mut client::Handle<SshClientHandler>,
    user: &str,
    auth_method: &SshAuthMethod,
) -> Result<(), TunnelError> {
    let authenticated = match auth_method {
        SshAuthMethod::Password { password } => session
            .authenticate_password(user, password.clone())
            .await
            .map_err(|e| TunnelError::SshError(format!("password auth error: {}", e)))?,

        SshAuthMethod::PrivateKey { key_path, passphrase } => {
            let passphrase_ref: Option<&str> = passphrase.as_deref();
            // Try load_secret_key (reads file path directly) first.
            let key_pair = load_secret_key(Path::new(key_path), passphrase_ref)
                .map_err(|e| TunnelError::SshError(format!("load key '{}': {}", key_path, e)))?;
            session
                .authenticate_publickey(user, Arc::new(key_pair))
                .await
                .map_err(|e| TunnelError::SshError(format!("publickey auth error: {}", e)))?
        }

        SshAuthMethod::Agent => {
            // Connect to the SSH agent via SSH_AUTH_SOCK and iterate identities.
            let agent_client = russh::keys::agent::client::AgentClient::connect_env()
                .await
                .map_err(|e| TunnelError::SshError(format!("SSH agent connect failed: {}", e)))?;

            let identities = {
                let mut ac = agent_client;
                let keys = ac
                    .request_identities()
                    .await
                    .map_err(|e| TunnelError::SshError(format!("agent identities error: {}", e)))?;
                (ac, keys)
            };
            let (mut agent_client, keys) = identities;

            if keys.is_empty() {
                return Err(TunnelError::SshError("SSH agent has no identities".into()));
            }

            // Try each identity until one succeeds.
            let mut auth_ok = false;
            for pub_key in &keys {
                let (returned_agent, result) = session
                    .authenticate_future(user, pub_key.clone(), agent_client)
                    .await;
                agent_client = returned_agent;
                match result {
                    Ok(true) => {
                        auth_ok = true;
                        break;
                    }
                    Ok(false) => continue,
                    Err(e) => {
                        tracing::warn!("Agent key auth attempt failed: {}", e);
                        continue;
                    }
                }
            }
            auth_ok
        }
    };

    if !authenticated {
        return Err(TunnelError::SshError(format!(
            "Authentication failed for user '{}'",
            user
        )));
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// TunnelError
// ---------------------------------------------------------------------------

#[derive(Debug, thiserror::Error)]
pub enum TunnelError {
    #[error("Tunnel not found for connection {0}")]
    NotFound(Uuid),
    #[error("SSH connection failed: {0}")]
    SshError(String),
    #[error("Port binding failed: {0}")]
    PortError(String),
}
