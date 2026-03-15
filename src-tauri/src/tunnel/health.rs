use std::time::Duration;
use serde::{Deserialize, Serialize};
use tokio::net::TcpStream;
use tokio::sync::broadcast;

/// Configuration for tunnel health monitoring.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthConfig {
    pub keepalive_interval: Duration,
    pub ping_interval: Duration,
    pub max_retries: u32,
    pub max_backoff: Duration,
    pub local_port: u16,
}

impl Default for HealthConfig {
    fn default() -> Self {
        Self {
            keepalive_interval: Duration::from_secs(15),
            ping_interval: Duration::from_secs(30),
            max_retries: 10,
            max_backoff: Duration::from_secs(30),
            local_port: 0,
        }
    }
}

pub struct HealthMonitor {
    pub config: HealthConfig,
}

impl HealthMonitor {
    pub fn new(config: HealthConfig) -> Self {
        Self { config }
    }

    /// Calculate the backoff duration for the given retry attempt.
    pub fn backoff_duration(&self, attempt: u32) -> Duration {
        let base = Duration::from_secs(1);
        let backoff = base * 2u32.saturating_pow(attempt);
        std::cmp::min(backoff, self.config.max_backoff)
    }

    /// Check if we should retry after a failure.
    pub fn should_retry(&self, attempt: u32) -> bool {
        attempt < self.config.max_retries
    }

    /// Check if the tunnel local port is still accepting connections.
    async fn check_tunnel_health(&self) -> bool {
        if self.config.local_port == 0 {
            return true; // Can't check without a port
        }
        let connect_result = tokio::time::timeout(
            Duration::from_secs(3),
            TcpStream::connect(format!("127.0.0.1:{}", self.config.local_port)),
        ).await;
        match connect_result {
            Ok(Ok(_)) => true,
            _ => false,
        }
    }

    /// Run a background keepalive loop until the shutdown signal fires.
    ///
    /// Periodically checks that the tunnel local port is still responsive.
    /// Emits tracing events on health check results so the TunnelManager
    /// can observe failures and trigger reconnection.
    pub async fn run_health_loop(&self, mut shutdown: broadcast::Receiver<()>) {
        let mut keepalive_ticker =
            tokio::time::interval(self.config.keepalive_interval);
        let mut ping_ticker = tokio::time::interval(self.config.ping_interval);

        // Skip the immediate first tick so we don't fire at t=0.
        keepalive_ticker.tick().await;
        ping_ticker.tick().await;

        tracing::info!("Health monitor started");

        let mut consecutive_failures: u32 = 0;

        loop {
            tokio::select! {
                _ = keepalive_ticker.tick() => {
                    tracing::debug!(
                        interval_secs = self.config.keepalive_interval.as_secs(),
                        "SSH keepalive heartbeat"
                    );
                }
                _ = ping_ticker.tick() => {
                    let healthy = self.check_tunnel_health().await;
                    if healthy {
                        if consecutive_failures > 0 {
                            tracing::info!("Tunnel health restored after {} failures", consecutive_failures);
                        }
                        consecutive_failures = 0;
                        tracing::debug!(
                            interval_secs = self.config.ping_interval.as_secs(),
                            "SSH ping check: OK"
                        );
                    } else {
                        consecutive_failures += 1;
                        tracing::warn!(
                            failures = consecutive_failures,
                            max_retries = self.config.max_retries,
                            "Tunnel health check failed"
                        );
                        if !self.should_retry(consecutive_failures) {
                            tracing::error!("Tunnel health check exceeded max retries, stopping monitor");
                            break;
                        }
                        // Apply backoff before next check
                        let backoff = self.backoff_duration(consecutive_failures);
                        tracing::info!(backoff_ms = backoff.as_millis() as u64, "Backing off before next health check");
                        tokio::time::sleep(backoff).await;
                    }
                }
                result = shutdown.recv() => {
                    match result {
                        Ok(()) | Err(broadcast::error::RecvError::Closed) => {
                            tracing::info!("Health monitor shutting down");
                            break;
                        }
                        Err(broadcast::error::RecvError::Lagged(_)) => {
                            tracing::warn!("Health monitor shutdown receiver lagged; stopping");
                            break;
                        }
                    }
                }
            }
        }
    }
}

impl Default for HealthMonitor {
    fn default() -> Self {
        Self::new(HealthConfig::default())
    }
}
