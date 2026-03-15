use std::collections::HashMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::traits::ConnectionDriver;
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedConnection {
    pub driver_type: String,
    pub display_name: String,
    pub config_key: String,
    pub config_value: String,
}

pub struct DriverRegistry {
    drivers: HashMap<String, Arc<dyn ConnectionDriver>>,
}

impl DriverRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            drivers: HashMap::new(),
        };

        // Register all built-in drivers
        registry.register(Arc::new(postgres::PostgresDriver::new()));
        registry.register(Arc::new(mysql::MysqlDriver::new()));
        registry.register(Arc::new(sqlite::SqliteDriver::new()));
        registry.register(Arc::new(mongodb::MongoDriver::new()));
        registry.register(Arc::new(redis::RedisDriver::new()));
        registry.register(Arc::new(elasticsearch::ElasticsearchDriver::new()));
        registry.register(Arc::new(s3::S3Driver::new()));
        registry.register(Arc::new(amqp::AmqpDriver::new()));
        registry.register(Arc::new(kafka::KafkaDriver::new()));
        registry.register(Arc::new(nats::NatsDriver::new()));
        registry.register(Arc::new(smtp::SmtpDriver::new()));
        registry.register(Arc::new(memcached::MemcachedDriver::new()));

        registry
    }

    pub fn register(&mut self, driver: Arc<dyn ConnectionDriver>) {
        self.drivers.insert(driver.driver_type().to_string(), driver);
    }

    pub fn get(&self, driver_type: &str) -> Option<Arc<dyn ConnectionDriver>> {
        self.drivers.get(driver_type).cloned()
    }

    pub fn list_drivers(&self) -> Vec<Arc<dyn ConnectionDriver>> {
        self.drivers.values().cloned().collect()
    }

    /// Detect which driver handles a given URI by matching the scheme.
    pub fn detect_from_uri(&self, uri: &str) -> Option<Arc<dyn ConnectionDriver>> {
        let scheme = uri.split("://").next()?;
        for driver in self.drivers.values() {
            if driver.uri_schemes().contains(&scheme) {
                return Some(Arc::clone(driver));
            }
        }
        None
    }

    /// Detect a connection type from an environment variable key and value.
    pub fn detect_from_env_key(&self, key: &str, value: &str) -> Option<DetectedConnection> {
        let key_upper = key.to_uppercase();

        // Try URI detection first
        if value.contains("://") {
            if let Some(driver) = self.detect_from_uri(value) {
                return Some(DetectedConnection {
                    driver_type: driver.driver_type().to_string(),
                    display_name: driver.display_name().to_string(),
                    config_key: key.to_string(),
                    config_value: value.to_string(),
                });
            }
        }

        // Pattern-match common env var names
        let patterns: &[(&[&str], &str)] = &[
            (&["DATABASE_URL", "DB_URL", "POSTGRES", "PG_", "PGHOST"], "postgres"),
            (&["MYSQL", "MARIADB"], "mysql"),
            (&["MONGODB", "MONGO_"], "mongodb"),
            (&["REDIS_URL", "REDIS_HOST"], "redis"),
            (&["ELASTICSEARCH", "ELASTIC_"], "elasticsearch"),
            (&["AWS_S3", "S3_BUCKET", "S3_ENDPOINT"], "s3"),
            (&["AMQP", "RABBITMQ", "RABBIT_"], "amqp"),
            (&["KAFKA_BOOTSTRAP", "KAFKA_BROKER"], "kafka"),
            (&["NATS_URL", "NATS_HOST"], "nats"),
            (&["SMTP_HOST", "SMTP_URL", "MAIL_HOST"], "smtp"),
            (&["MEMCACHED", "MEMCACHE_"], "memcached"),
        ];

        for (keys, driver_type) in patterns {
            for pattern in *keys {
                if key_upper.contains(pattern) {
                    if let Some(driver) = self.drivers.get(*driver_type) {
                        return Some(DetectedConnection {
                            driver_type: driver.driver_type().to_string(),
                            display_name: driver.display_name().to_string(),
                            config_key: key.to_string(),
                            config_value: value.to_string(),
                        });
                    }
                }
            }
        }

        None
    }
}

impl Default for DriverRegistry {
    fn default() -> Self {
        Self::new()
    }
}
