/// Connection driver integration tests.
/// Tests against real services from docker-compose.test.yml.
/// Each test reads an env var (TEST_POSTGRES_URL, etc.) and skips if not set.

#[cfg(test)]
mod driver_traits_tests {
    use devbox_lib::drivers::postgres::PostgresDriver;
    use devbox_lib::drivers::mysql::MysqlDriver;
    use devbox_lib::drivers::mongodb::MongoDriver;
    use devbox_lib::drivers::redis::RedisDriver;
    use devbox_lib::drivers::nats::NatsDriver;
    use devbox_lib::drivers::amqp::AmqpDriver;
    use devbox_lib::drivers::ConnectionDriver;

    // --- Static metadata tests (no network required) ---

    #[test]
    fn postgres_driver_metadata() {
        let d = PostgresDriver::new();
        assert_eq!(d.driver_type(), "postgres");
        assert!(d.uri_schemes().contains(&"postgres"));
        assert!(d.uri_schemes().contains(&"postgresql"));
        assert_eq!(d.default_port(), Some(5432));
    }

    #[test]
    fn mysql_driver_metadata() {
        let d = MysqlDriver::new();
        assert_eq!(d.driver_type(), "mysql");
        assert!(d.uri_schemes().contains(&"mysql"));
        assert_eq!(d.default_port(), Some(3306));
    }

    #[test]
    fn mongodb_driver_metadata() {
        let d = MongoDriver::new();
        assert_eq!(d.driver_type(), "mongodb");
        assert!(d.uri_schemes().contains(&"mongodb"));
        assert_eq!(d.default_port(), Some(27017));
    }

    #[test]
    fn redis_driver_metadata() {
        let d = RedisDriver::new();
        assert_eq!(d.driver_type(), "redis");
        assert!(d.uri_schemes().contains(&"redis"));
        assert_eq!(d.default_port(), Some(6379));
    }

    #[test]
    fn nats_driver_metadata() {
        let d = NatsDriver::new();
        assert_eq!(d.driver_type(), "nats");
        assert!(d.uri_schemes().contains(&"nats"));
        assert_eq!(d.default_port(), Some(4222));
    }

    // --- config_schema tests (no network required) ---

    fn schema_has_field(schema: &[devbox_lib::drivers::traits::ConfigField], key: &str) -> bool {
        schema.iter().any(|f| f.key == key)
    }

    #[test]
    fn postgres_schema_has_required_fields() {
        let d = PostgresDriver::new();
        let schema = d.config_schema();
        assert!(schema_has_field(&schema, "host"));
        assert!(schema_has_field(&schema, "port"));
        assert!(schema_has_field(&schema, "database"));
        assert!(schema_has_field(&schema, "username"));
        assert!(schema_has_field(&schema, "password"));
    }

    #[test]
    fn mysql_schema_has_required_fields() {
        let d = MysqlDriver::new();
        let schema = d.config_schema();
        assert!(schema_has_field(&schema, "host"));
        assert!(schema_has_field(&schema, "port"));
        assert!(schema_has_field(&schema, "database"));
    }

    #[test]
    fn redis_schema_has_required_fields() {
        let d = RedisDriver::new();
        let schema = d.config_schema();
        assert!(schema_has_field(&schema, "host"));
        assert!(schema_has_field(&schema, "port"));
    }
}

#[cfg(test)]
mod postgres_integration_tests {
    use devbox_lib::drivers::postgres::PostgresDriver;
    use devbox_lib::drivers::ConnectionDriver;
    use devbox_lib::models::ConnectionConfig;

    fn get_url() -> Option<String> {
        std::env::var("TEST_POSTGRES_URL").ok()
    }

    fn make_config(url: &str) -> ConnectionConfig {
        let driver = PostgresDriver::new();
        driver.parse_uri(url).expect("parse postgres URI")
    }

    #[tokio::test]
    async fn parse_uri_round_trip() {
        let uri = "postgres://myuser:mypass@localhost:5432/mydb";
        let driver = PostgresDriver::new();
        let config = driver.parse_uri(uri).expect("parse URI");

        assert_eq!(config.host.as_deref(), Some("localhost"));
        assert_eq!(config.port, Some(5432));
        assert_eq!(config.database.as_deref(), Some("mydb"));
        assert_eq!(config.username.as_deref(), Some("myuser"));

        let rebuilt = driver.build_uri(&config).expect("build URI");
        assert_eq!(rebuilt, uri);
    }

    #[tokio::test]
    async fn test_connection_against_real_postgres() {
        let Some(url) = get_url() else {
            eprintln!("TEST_POSTGRES_URL not set — skipping");
            return;
        };
        let config = make_config(&url);
        let driver = PostgresDriver::new();
        let result = driver.test_connection(&config).await.unwrap();

        assert!(result.success, "postgres connection must succeed: {:?}", result.error);
        assert!(result.latency_ms.is_some());
    }
}

#[cfg(test)]
mod mysql_integration_tests {
    use devbox_lib::drivers::mysql::MysqlDriver;
    use devbox_lib::drivers::ConnectionDriver;

    fn get_url() -> Option<String> {
        std::env::var("TEST_MYSQL_URL").ok()
    }

    #[tokio::test]
    async fn parse_uri_round_trip() {
        let uri = "mysql://root:pass@localhost:3306/testdb";
        let driver = MysqlDriver::new();
        let config = driver.parse_uri(uri).expect("parse URI");

        assert_eq!(config.host.as_deref(), Some("localhost"));
        assert_eq!(config.port, Some(3306));
        assert_eq!(config.database.as_deref(), Some("testdb"));

        let rebuilt = driver.build_uri(&config).expect("build URI");
        assert_eq!(rebuilt, uri);
    }

    #[tokio::test]
    async fn test_connection_against_real_mysql() {
        let Some(url) = get_url() else {
            eprintln!("TEST_MYSQL_URL not set — skipping");
            return;
        };
        let driver = MysqlDriver::new();
        let config = driver.parse_uri(&url).unwrap();
        let result = driver.test_connection(&config).await.unwrap();
        assert!(result.success, "mysql connection must succeed: {:?}", result.error);
    }
}

#[cfg(test)]
mod mongodb_integration_tests {
    use devbox_lib::drivers::mongodb::MongoDriver;
    use devbox_lib::drivers::ConnectionDriver;

    fn get_url() -> Option<String> {
        std::env::var("TEST_MONGO_URL").ok()
    }

    #[tokio::test]
    async fn parse_uri_round_trip() {
        let uri = "mongodb://admin:secret@localhost:27017/mydb";
        let driver = MongoDriver::new();
        let config = driver.parse_uri(uri).expect("parse URI");
        assert_eq!(config.host.as_deref(), Some("localhost"));
        assert_eq!(config.port, Some(27017));
    }

    #[tokio::test]
    async fn test_connection_against_real_mongo() {
        let Some(url) = get_url() else {
            eprintln!("TEST_MONGO_URL not set — skipping");
            return;
        };
        let driver = MongoDriver::new();
        let config = driver.parse_uri(&url).unwrap();
        let result = driver.test_connection(&config).await.unwrap();
        assert!(result.success, "mongodb connection must succeed: {:?}", result.error);
    }
}

#[cfg(test)]
mod redis_integration_tests {
    use devbox_lib::drivers::redis::RedisDriver;
    use devbox_lib::drivers::ConnectionDriver;

    fn get_url() -> Option<String> {
        std::env::var("TEST_REDIS_URL").ok()
    }

    #[tokio::test]
    async fn parse_uri_round_trip() {
        let uri = "redis://localhost:6379";
        let driver = RedisDriver::new();
        let config = driver.parse_uri(uri).expect("parse URI");
        assert_eq!(config.host.as_deref(), Some("localhost"));
        assert_eq!(config.port, Some(6379));

        let rebuilt = driver.build_uri(&config).expect("build URI");
        assert!(rebuilt.contains("localhost:6379"));
    }

    #[tokio::test]
    async fn test_connection_against_real_redis() {
        let Some(url) = get_url() else {
            eprintln!("TEST_REDIS_URL not set — skipping");
            return;
        };
        let driver = RedisDriver::new();
        let config = driver.parse_uri(&url).unwrap();
        let result = driver.test_connection(&config).await.unwrap();
        assert!(result.success, "redis connection must succeed: {:?}", result.error);
    }
}

#[cfg(test)]
mod nats_integration_tests {
    use devbox_lib::drivers::nats::NatsDriver;
    use devbox_lib::drivers::ConnectionDriver;

    fn get_url() -> Option<String> {
        std::env::var("TEST_NATS_URL").ok()
    }

    #[tokio::test]
    async fn parse_uri_round_trip() {
        let uri = "nats://localhost:4222";
        let driver = NatsDriver::new();
        let config = driver.parse_uri(uri).expect("parse URI");
        assert_eq!(config.host.as_deref(), Some("localhost"));
        assert_eq!(config.port, Some(4222));
    }

    #[tokio::test]
    async fn test_connection_against_real_nats() {
        let Some(url) = get_url() else {
            eprintln!("TEST_NATS_URL not set — skipping");
            return;
        };
        let driver = NatsDriver::new();
        let config = driver.parse_uri(&url).unwrap();
        let result = driver.test_connection(&config).await.unwrap();
        assert!(result.success, "nats connection must succeed: {:?}", result.error);
    }
}

#[cfg(test)]
mod driver_registry_tests {
    use devbox_lib::drivers::DriverRegistry;

    #[test]
    fn registry_has_all_expected_drivers() {
        let registry = DriverRegistry::new();
        let expected = ["postgres", "mysql", "sqlite", "mongodb", "redis",
                        "elasticsearch", "s3", "amqp", "kafka", "nats", "smtp", "memcached"];
        for driver_type in &expected {
            assert!(
                registry.get(driver_type).is_some(),
                "Registry must have driver: {driver_type}"
            );
        }
    }

    #[test]
    fn registry_detect_from_postgres_uri() {
        let registry = DriverRegistry::new();
        let driver = registry.detect_from_uri("postgres://localhost/mydb").unwrap();
        assert_eq!(driver.driver_type(), "postgres");
    }

    #[test]
    fn registry_detect_from_postgresql_scheme() {
        let registry = DriverRegistry::new();
        let driver = registry.detect_from_uri("postgresql://localhost/mydb").unwrap();
        assert_eq!(driver.driver_type(), "postgres");
    }

    #[test]
    fn registry_detect_from_redis_uri() {
        let registry = DriverRegistry::new();
        let driver = registry.detect_from_uri("redis://localhost:6379").unwrap();
        assert_eq!(driver.driver_type(), "redis");
    }

    #[test]
    fn registry_detect_from_mongodb_uri() {
        let registry = DriverRegistry::new();
        let driver = registry.detect_from_uri("mongodb://localhost:27017/mydb").unwrap();
        assert_eq!(driver.driver_type(), "mongodb");
    }

    #[test]
    fn registry_detect_from_amqp_uri() {
        let registry = DriverRegistry::new();
        let driver = registry.detect_from_uri("amqp://guest:guest@localhost:5672/").unwrap();
        assert_eq!(driver.driver_type(), "amqp");
    }

    #[test]
    fn registry_returns_none_for_unknown_scheme() {
        let registry = DriverRegistry::new();
        assert!(registry.detect_from_uri("ftp://files.example.com/data").is_none());
        assert!(registry.detect_from_uri("ldap://directory.example.com").is_none());
    }

    #[test]
    fn registry_detect_from_env_key_uri_value() {
        let registry = DriverRegistry::new();
        let detected = registry.detect_from_env_key(
            "DATABASE_URL",
            "postgres://user:pass@localhost:5432/mydb",
        );
        assert!(detected.is_some());
        assert_eq!(detected.unwrap().driver_type, "postgres");
    }

    #[test]
    fn registry_detect_from_env_key_pattern_match() {
        let registry = DriverRegistry::new();
        let detected = registry.detect_from_env_key("REDIS_HOST", "localhost");
        assert!(detected.is_some());
        assert_eq!(detected.unwrap().driver_type, "redis");
    }

    #[test]
    fn registry_list_drivers_returns_all() {
        let registry = DriverRegistry::new();
        let drivers = registry.list_drivers();
        assert_eq!(drivers.len(), 12, "registry should have 12 built-in drivers");
    }
}
