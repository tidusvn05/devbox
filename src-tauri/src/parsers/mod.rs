pub mod env_parser;
pub mod docker_compose;
pub mod database_yml;
pub mod django_settings;
pub mod spring_boot;
pub mod dotnet_config;
pub mod wrangler_toml;

use crate::models::ConnectionType;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// A connection detected by a parser.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedConnection {
    pub name: String,
    pub connection_type: ConnectionType,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub database: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub uri: Option<String>,
    pub source_file: String,
    pub environment: String,
    pub confidence: u32,
    pub cloud_service: Option<String>,
    pub extra: serde_json::Value,
}

impl DetectedConnection {
    /// Calculate confidence score (0-100) based on how many fields are populated.
    /// Scoring per doc 07 section 7.
    pub fn calculate_confidence(&mut self) {
        let mut score: u32 = 0;
        if self.uri.is_some() { score += 40; }
        if self.host.is_some() { score += 20; }
        if self.port.is_some() { score += 10; }
        if self.database.is_some() { score += 10; }
        if self.username.is_some() { score += 10; }
        if self.password.is_some() { score += 10; }
        if self.cloud_service.is_some() { score += 15; }
        self.confidence = score.min(100);
    }

    pub fn confidence_label(&self) -> &'static str {
        match self.confidence {
            90..=100 => "high",
            70..=89 => "medium",
            50..=69 => "low",
            _ => "very_low",
        }
    }
}

/// Parsed URI components.
#[derive(Debug, Clone)]
pub struct UriComponents {
    pub connection_type: ConnectionType,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub database: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
}

/// Parse a URI string into its components, detecting the connection type from the scheme.
pub fn parse_uri(uri: &str) -> Option<UriComponents> {
    let scheme = uri.split("://").next()?;
    let connection_type = match scheme {
        "postgres" | "postgresql" => ConnectionType::Postgres,
        "mysql" | "mariadb" => ConnectionType::MySQL,
        "mongodb" | "mongodb+srv" => ConnectionType::MongoDB,
        "redis" | "rediss" => ConnectionType::Redis,
        "amqp" | "amqps" => ConnectionType::Amqp,
        "nats" | "tls" => ConnectionType::Nats,
        "kafka" => ConnectionType::Kafka,
        "smtp" | "smtps" => ConnectionType::Smtp,
        "s3" => ConnectionType::S3,
        "sqlite" | "file" => ConnectionType::SQLite,
        _ => return None,
    };

    // Basic URI parsing: scheme://user:pass@host:port/database
    let rest = uri.split("://").nth(1)?;
    let (auth_host, database) = if let Some(pos) = rest.find('/') {
        (&rest[..pos], Some(rest[pos + 1..].trim_end_matches('/').to_string()))
    } else {
        (rest, None)
    };

    let (auth, hostport) = if let Some(pos) = auth_host.rfind('@') {
        (Some(&auth_host[..pos]), &auth_host[pos + 1..])
    } else {
        (None, auth_host)
    };

    let (username, password) = if let Some(auth) = auth {
        if let Some(pos) = auth.find(':') {
            (Some(auth[..pos].to_string()), Some(auth[pos + 1..].to_string()))
        } else {
            (Some(auth.to_string()), None)
        }
    } else {
        (None, None)
    };

    let (host, port) = if let Some(pos) = hostport.rfind(':') {
        let port_str = &hostport[pos + 1..];
        if let Ok(p) = port_str.parse::<u16>() {
            (Some(hostport[..pos].to_string()), Some(p))
        } else {
            (Some(hostport.to_string()), None)
        }
    } else {
        (Some(hostport.to_string()), None)
    };

    let database = database.filter(|d| !d.is_empty());

    Some(UriComponents {
        connection_type,
        host,
        port,
        database,
        username,
        password,
    })
}

/// Detect cloud service from hostname.
/// Returns (service_name, connection_type) if detected.
pub fn detect_cloud_service(host: &str) -> Option<(&'static str, ConnectionType)> {
    let host_lower = host.to_lowercase();
    if host_lower.ends_with(".supabase.co") { return Some(("Supabase", ConnectionType::Postgres)); }
    if host_lower.ends_with(".neon.tech") { return Some(("NeonDB", ConnectionType::Postgres)); }
    if host_lower.ends_with(".planetscale.com") { return Some(("PlanetScale", ConnectionType::MySQL)); }
    if host_lower.ends_with(".upstash.io") { return Some(("Upstash", ConnectionType::Redis)); }
    if host_lower.ends_with(".turso.io") { return Some(("Turso", ConnectionType::SQLite)); }
    if host_lower.ends_with(".aivencloud.com") { return Some(("Aiven", ConnectionType::Postgres)); }
    if host_lower.ends_with(".digitaloceanspaces.com") { return Some(("DigitalOcean Spaces", ConnectionType::S3)); }
    if host_lower.ends_with(".r2.cloudflarestorage.com") { return Some(("Cloudflare R2", ConnectionType::S3)); }
    if host_lower.contains("rds.amazonaws.com") { return Some(("AWS RDS", ConnectionType::Postgres)); }
    if host_lower.ends_with(".amazonaws.com") { return Some(("AWS", ConnectionType::S3)); }
    if host_lower.ends_with(".mongo.cosmos.azure.com") { return Some(("Azure CosmosDB", ConnectionType::MongoDB)); }
    if host_lower.ends_with(".redis.cache.windows.net") { return Some(("Azure Cache", ConnectionType::Redis)); }
    if host_lower.ends_with(".mongodb.net") { return Some(("MongoDB Atlas", ConnectionType::MongoDB)); }
    if host_lower.ends_with(".elephantsql.com") { return Some(("ElephantSQL", ConnectionType::Postgres)); }
    None
}

/// Trait that all config file parsers must implement.
pub trait ConfigParser: Send + Sync {
    fn name(&self) -> &str;
    fn can_parse(&self, path: &Path) -> bool;
    fn parse(&self, path: &Path, content: &str) -> Result<Vec<DetectedConnection>, String>;
}

