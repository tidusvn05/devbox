use crate::db::Database;
use crate::db::repository::Repository;
use crate::drivers::DriverRegistry;
use crate::models::*;
use crate::security::KeychainService;
use uuid::Uuid;

pub struct ConnectionService<'a> {
    db: &'a Database,
    keychain: &'a KeychainService,
    registry: &'a DriverRegistry,
}

impl<'a> ConnectionService<'a> {
    pub fn new(db: &'a Database, keychain: &'a KeychainService, registry: &'a DriverRegistry) -> Self {
        Self { db, keychain, registry }
    }

    pub fn create_connection(&self, input: CreateConnection) -> Result<Connection, String> {
        let repo = Repository::new(self.db);
        repo.create_connection(&input).map_err(|e| e.to_string())
    }

    pub fn get_connection(&self, id: Uuid) -> Result<Connection, String> {
        let repo = Repository::new(self.db);
        repo.get_connection(id).map_err(|e| e.to_string())
    }

    pub fn list_connections(&self, environment_id: Uuid) -> Result<Vec<Connection>, String> {
        let repo = Repository::new(self.db);
        repo.list_connections(environment_id).map_err(|e| e.to_string())
    }

    pub fn delete_connection(&self, id: Uuid) -> Result<(), String> {
        // Delete credential from keychain if present
        let repo = Repository::new(self.db);
        if let Ok(conn) = repo.get_connection(id) {
            if let Some(ref cred_ref) = conn.credential_ref {
                let _ = self.keychain.delete_credential(cred_ref);
            }
        }
        repo.delete_connection(id).map_err(|e| e.to_string())
    }

    pub fn store_credential(&self, connection_id: Uuid, secret: &str) -> Result<(), String> {
        self.keychain
            .store_credential(&connection_id.to_string(), secret)
            .map_err(|e| e.to_string())
    }

    pub fn get_credential(&self, connection_id: Uuid) -> Result<String, String> {
        self.keychain
            .get_credential(&connection_id.to_string())
            .map_err(|e| e.to_string())
    }

    pub async fn test_connection(&self, id: Uuid) -> Result<ConnectionTestResult, String> {
        let repo = Repository::new(self.db);
        let conn = repo.get_connection(id).map_err(|e| e.to_string())?;
        let driver = self.registry.get(conn.connection_type.as_str())
            .ok_or_else(|| format!("No driver found for type: {}", conn.connection_type))?;

        let config = self.build_connection_config(&conn)?;
        driver.test_connection(&config).await.map_err(|e| e.to_string())
    }

    /// Run step-by-step connection diagnostics: DNS → port → TLS → auth.
    pub async fn diagnose_connection(&self, id: Uuid) -> Result<Vec<DiagnosticStep>, String> {
        let repo = Repository::new(self.db);
        let conn = repo.get_connection(id).map_err(|e| e.to_string())?;
        let config = self.build_connection_config(&conn)?;

        let mut steps = Vec::new();
        let host = config.host.as_deref().unwrap_or("localhost");
        let driver = self.registry.get(conn.connection_type.as_str());

        let default_port = driver.as_ref().and_then(|d| d.default_port()).unwrap_or(0);
        let port = config.port.unwrap_or(default_port);

        // Step 1: DNS Resolution
        let dns_result = tokio::net::lookup_host(format!("{}:{}", host, port)).await;
        match dns_result {
            Ok(addrs) => {
                let addr_list: Vec<_> = addrs.collect();
                steps.push(DiagnosticStep {
                    name: "DNS Resolution".to_string(),
                    status: DiagnosticStatus::Pass,
                    detail: Some(format!("{} → {}", host, addr_list.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", "))),
                    hint: None,
                });
            }
            Err(e) => {
                steps.push(DiagnosticStep {
                    name: "DNS Resolution".to_string(),
                    status: DiagnosticStatus::Fail,
                    detail: Some(e.to_string()),
                    hint: Some(format!("Check that '{}' is a valid hostname. Verify DNS settings or try using an IP address.", host)),
                });
                return Ok(steps);
            }
        }

        // Step 2: Port Reachability
        let connect_timeout = std::time::Duration::from_secs(5);
        let tcp_result = tokio::time::timeout(
            connect_timeout,
            tokio::net::TcpStream::connect(format!("{}:{}", host, port)),
        ).await;
        match tcp_result {
            Ok(Ok(_)) => {
                steps.push(DiagnosticStep {
                    name: "Port Reachable".to_string(),
                    status: DiagnosticStatus::Pass,
                    detail: Some(format!("Port {} is open", port)),
                    hint: None,
                });
            }
            Ok(Err(e)) => {
                let hint = if e.kind() == std::io::ErrorKind::ConnectionRefused {
                    format!("Port {} is not accepting connections. Check that the database server is running and listening on this port.", port)
                } else {
                    format!("Network error connecting to {}:{}. Check firewall rules and network connectivity.", host, port)
                };
                steps.push(DiagnosticStep {
                    name: "Port Reachable".to_string(),
                    status: DiagnosticStatus::Fail,
                    detail: Some(e.to_string()),
                    hint: Some(hint),
                });
                return Ok(steps);
            }
            Err(_) => {
                steps.push(DiagnosticStep {
                    name: "Port Reachable".to_string(),
                    status: DiagnosticStatus::Fail,
                    detail: Some("Connection timed out after 5 seconds".to_string()),
                    hint: Some(format!("The server at {}:{} is not responding. Check network connectivity and firewall rules.", host, port)),
                });
                return Ok(steps);
            }
        }

        // Step 3: Full connection test (includes TLS + auth)
        if let Some(driver) = driver {
            let test_result = driver.test_connection(&config).await;
            match test_result {
                Ok(result) if result.success => {
                    steps.push(DiagnosticStep {
                        name: "Authentication".to_string(),
                        status: DiagnosticStatus::Pass,
                        detail: result.server_version.map(|v| format!("Server: {}", v)),
                        hint: None,
                    });
                }
                Ok(result) => {
                    let error_msg = result.error.unwrap_or_else(|| "Unknown error".to_string());
                    let hint = if error_msg.contains("password") || error_msg.contains("auth") {
                        "Check your username and password. The database server rejected the provided credentials.".to_string()
                    } else if error_msg.contains("SSL") || error_msg.contains("TLS") || error_msg.contains("certificate") {
                        "SSL/TLS handshake failed. Try changing the SSL mode or check your certificate configuration.".to_string()
                    } else {
                        format!("Connection failed during authentication: {}", error_msg)
                    };
                    steps.push(DiagnosticStep {
                        name: "Authentication".to_string(),
                        status: DiagnosticStatus::Fail,
                        detail: Some(error_msg),
                        hint: Some(hint),
                    });
                }
                Err(e) => {
                    steps.push(DiagnosticStep {
                        name: "Authentication".to_string(),
                        status: DiagnosticStatus::Fail,
                        detail: Some(e.to_string()),
                        hint: Some("The connection test failed. Check the error message for details.".to_string()),
                    });
                }
            }
        } else {
            steps.push(DiagnosticStep {
                name: "Driver Check".to_string(),
                status: DiagnosticStatus::Fail,
                detail: Some(format!("No driver found for type: {}", conn.connection_type)),
                hint: Some("This connection type is not supported.".to_string()),
            });
        }

        Ok(steps)
    }

    fn build_connection_config(&self, conn: &Connection) -> Result<ConnectionConfig, String> {
        let mut config: ConnectionConfig = serde_json::from_value(conn.config.clone())
            .map_err(|e| format!("Invalid connection config: {}", e))?;

        // Fetch password from keychain if credential_ref is set
        if let Some(ref cred_ref) = conn.credential_ref {
            if let Ok(secret) = self.keychain.get_credential(cred_ref) {
                config.password = Some(secret);
            }
        }

        Ok(config)
    }
}
