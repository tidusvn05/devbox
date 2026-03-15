/// Tests for parsers module.
/// Tests the already-implemented functions plus `can_parse` routing.
/// Full parse() tests require Teammate 4's implementation to pass.

#[cfg(test)]
mod env_content_parser_tests {
    use devbox_lib::parsers::env_parser::parse_env_content;

    #[test]
    fn standard_key_value() {
        let content = "DATABASE_URL=postgres://localhost/mydb\nREDIS_URL=redis://localhost:6379\n";
        let pairs = parse_env_content(content);

        let db = pairs.iter().find(|(k, _)| k == "DATABASE_URL");
        let redis = pairs.iter().find(|(k, _)| k == "REDIS_URL");

        assert!(db.is_some());
        assert_eq!(db.unwrap().1, "postgres://localhost/mydb");
        assert!(redis.is_some());
        assert_eq!(redis.unwrap().1, "redis://localhost:6379");
    }

    #[test]
    fn double_quoted_values() {
        let content = "APP_NAME=\"My Application\"\nGREETING=\"Hello, World!\"\n";
        let pairs = parse_env_content(content);

        let app = pairs.iter().find(|(k, _)| k == "APP_NAME");
        assert_eq!(app.unwrap().1, "My Application");

        let greeting = pairs.iter().find(|(k, _)| k == "GREETING");
        assert_eq!(greeting.unwrap().1, "Hello, World!");
    }

    #[test]
    fn single_quoted_values() {
        let content = "SECRET='mysecretvalue'\n";
        let pairs = parse_env_content(content);
        let secret = pairs.iter().find(|(k, _)| k == "SECRET");
        assert_eq!(secret.unwrap().1, "mysecretvalue");
    }

    #[test]
    fn comments_are_ignored() {
        let content = "# This is a comment\nDB=mydb # inline comment\n";
        let pairs = parse_env_content(content);

        let comment_key = pairs.iter().find(|(k, _)| k.starts_with('#'));
        assert!(comment_key.is_none(), "comment lines must not be parsed as keys");

        let db = pairs.iter().find(|(k, _)| k == "DB");
        assert!(db.is_some());
        assert_eq!(db.unwrap().1, "mydb");
    }

    #[test]
    fn empty_lines_skipped() {
        let content = "\n\nFOO=bar\n\n\nBAZ=qux\n";
        let pairs = parse_env_content(content);
        assert_eq!(pairs.len(), 2);
    }

    #[test]
    fn export_prefix_stripped() {
        let content = "export DATABASE_URL=postgres://localhost/db\n";
        let pairs = parse_env_content(content);
        assert!(pairs.iter().any(|(k, _)| k == "DATABASE_URL"));
        assert!(pairs.iter().all(|(k, _)| !k.starts_with("export")));
    }

    #[test]
    fn variable_reference_expansion_curly_braces() {
        let content = "BASE=postgres://localhost\nDB_URL=${BASE}/mydb\n";
        let pairs = parse_env_content(content);

        let db_url = pairs.iter().find(|(k, _)| k == "DB_URL");
        assert_eq!(db_url.unwrap().1, "postgres://localhost/mydb");
    }

    #[test]
    fn variable_reference_expansion_bare() {
        let content = "HOST=localhost\nDB_HOST=$HOST\n";
        let pairs = parse_env_content(content);

        let db_host = pairs.iter().find(|(k, _)| k == "DB_HOST");
        assert_eq!(db_host.unwrap().1, "localhost");
    }

    #[test]
    fn inline_comment_stripped_from_unquoted_value() {
        let content = "DB=mydb # inline comment\n";
        let pairs = parse_env_content(content);
        let db = pairs.iter().find(|(k, _)| k == "DB").unwrap();
        assert_eq!(db.1, "mydb");
    }

    #[test]
    fn empty_value_not_included() {
        let content = "EMPTY=\n";
        let pairs = parse_env_content(content);
        // Empty values are filtered out per implementation (if !value.is_empty())
        assert!(pairs.iter().all(|(k, _)| k != "EMPTY"));
    }

    #[test]
    fn multiline_double_quoted() {
        let content = "KEY=\"line one\nline two\"\n";
        let pairs = parse_env_content(content);
        let key = pairs.iter().find(|(k, _)| k == "KEY");
        assert!(key.is_some());
        assert!(key.unwrap().1.contains("line one"));
    }
}

#[cfg(test)]
mod uri_parser_tests {
    use devbox_lib::parsers::parse_uri;
    use devbox_lib::models::ConnectionType;

    #[test]
    fn parse_postgres_uri() {
        let result = parse_uri("postgres://user:pass@localhost:5432/mydb").unwrap();
        assert_eq!(result.connection_type, ConnectionType::Postgres);
        assert_eq!(result.host.as_deref(), Some("localhost"));
        assert_eq!(result.port, Some(5432));
        assert_eq!(result.database.as_deref(), Some("mydb"));
        assert_eq!(result.username.as_deref(), Some("user"));
        assert_eq!(result.password.as_deref(), Some("pass"));
    }

    #[test]
    fn parse_postgresql_scheme_alias() {
        let result = parse_uri("postgresql://localhost/mydb").unwrap();
        assert_eq!(result.connection_type, ConnectionType::Postgres);
    }

    #[test]
    fn parse_mysql_uri() {
        let result = parse_uri("mysql://root:pass@localhost:3306/db").unwrap();
        assert_eq!(result.connection_type, ConnectionType::MySQL);
        assert_eq!(result.port, Some(3306));
    }

    #[test]
    fn parse_mongodb_uri() {
        let result = parse_uri("mongodb://admin:secret@localhost:27017/mydb").unwrap();
        assert_eq!(result.connection_type, ConnectionType::MongoDB);
        assert_eq!(result.port, Some(27017));
    }

    #[test]
    fn parse_redis_uri() {
        let result = parse_uri("redis://localhost:6379").unwrap();
        assert_eq!(result.connection_type, ConnectionType::Redis);
        assert_eq!(result.port, Some(6379));
    }

    #[test]
    fn parse_amqp_uri() {
        let result = parse_uri("amqp://guest:guest@localhost:5672/vhost").unwrap();
        assert_eq!(result.connection_type, ConnectionType::Amqp);
        assert_eq!(result.port, Some(5672));
    }

    #[test]
    fn parse_nats_uri() {
        let result = parse_uri("nats://localhost:4222").unwrap();
        assert_eq!(result.connection_type, ConnectionType::Nats);
    }

    #[test]
    fn unknown_scheme_returns_none() {
        let result = parse_uri("ftp://localhost/files");
        assert!(result.is_none());
    }

    #[test]
    fn uri_without_port() {
        let result = parse_uri("postgres://localhost/mydb").unwrap();
        assert_eq!(result.host.as_deref(), Some("localhost"));
        assert!(result.port.is_none());
        assert_eq!(result.database.as_deref(), Some("mydb"));
    }

    #[test]
    fn uri_without_credentials() {
        let result = parse_uri("redis://localhost:6379").unwrap();
        assert!(result.username.is_none());
        assert!(result.password.is_none());
    }
}

#[cfg(test)]
mod cloud_service_detection_tests {
    use devbox_lib::parsers::detect_cloud_service;
    use devbox_lib::models::ConnectionType;

    #[test]
    fn detects_supabase() {
        let (name, ct) = detect_cloud_service("db.abcxyz.supabase.co").unwrap();
        assert_eq!(name, "Supabase");
        assert_eq!(ct, ConnectionType::Postgres);
    }

    #[test]
    fn detects_neon() {
        let (name, ct) = detect_cloud_service("ep-cool-name.us-east-2.aws.neon.tech").unwrap();
        assert_eq!(name, "NeonDB");
        assert_eq!(ct, ConnectionType::Postgres);
    }

    #[test]
    fn detects_planetscale() {
        let (name, ct) = detect_cloud_service("mydb.eu.psdb.cloud.planetscale.com").unwrap();
        assert_eq!(name, "PlanetScale");
        assert_eq!(ct, ConnectionType::MySQL);
    }

    #[test]
    fn detects_upstash_redis() {
        let (name, ct) = detect_cloud_service("my-redis.upstash.io").unwrap();
        assert_eq!(name, "Upstash");
        assert_eq!(ct, ConnectionType::Redis);
    }

    #[test]
    fn detects_mongodb_atlas() {
        let (name, ct) = detect_cloud_service("cluster0.abc123.mongodb.net").unwrap();
        assert_eq!(name, "MongoDB Atlas");
        assert_eq!(ct, ConnectionType::MongoDB);
    }

    #[test]
    fn detects_aws_rds() {
        let (name, ct) = detect_cloud_service("mydb.abc123.us-east-1.rds.amazonaws.com").unwrap();
        assert_eq!(name, "AWS RDS");
        assert_eq!(ct, ConnectionType::Postgres);
    }

    #[test]
    fn unknown_host_returns_none() {
        assert!(detect_cloud_service("localhost").is_none());
        assert!(detect_cloud_service("my-custom-host.internal").is_none());
    }
}

#[cfg(test)]
mod environment_from_filename_tests {
    use devbox_lib::parsers::env_parser::environment_from_filename;
    use std::path::Path;

    #[test]
    fn dotenv_maps_to_local() {
        assert_eq!(environment_from_filename(Path::new(".env")), "local");
    }

    #[test]
    fn dotenv_local_maps_to_local() {
        assert_eq!(environment_from_filename(Path::new(".env.local")), "local");
    }

    #[test]
    fn dotenv_development_maps_to_development() {
        assert_eq!(
            environment_from_filename(Path::new(".env.development")),
            "development"
        );
    }

    #[test]
    fn dotenv_staging_maps_to_staging() {
        assert_eq!(environment_from_filename(Path::new(".env.staging")), "staging");
    }

    #[test]
    fn dotenv_production_maps_to_production() {
        assert_eq!(
            environment_from_filename(Path::new(".env.production")),
            "production"
        );
    }

    #[test]
    fn dotenv_custom_suffix_preserved() {
        assert_eq!(environment_from_filename(Path::new(".env.ci")), "ci");
        assert_eq!(environment_from_filename(Path::new(".env.heroku")), "heroku");
    }
}

#[cfg(test)]
mod detect_from_key_name_tests {
    use devbox_lib::parsers::env_parser::detect_from_key_name;
    use devbox_lib::models::ConnectionType;

    #[test]
    fn detects_postgres_from_pg_prefix() {
        let (ct, _) = detect_from_key_name("PGHOST").unwrap();
        assert_eq!(ct, ConnectionType::Postgres);
    }

    #[test]
    fn detects_postgres_host_field() {
        let (_, field) = detect_from_key_name("PGHOST").unwrap();
        assert_eq!(field, "host");
    }

    #[test]
    fn detects_postgres_port_field() {
        let (_, field) = detect_from_key_name("PGPORT").unwrap();
        assert_eq!(field, "port");
    }

    #[test]
    fn detects_mysql_from_prefix() {
        let (ct, _) = detect_from_key_name("MYSQL_HOST").unwrap();
        assert_eq!(ct, ConnectionType::MySQL);
    }

    #[test]
    fn detects_redis_from_prefix() {
        let (ct, _) = detect_from_key_name("REDIS_HOST").unwrap();
        assert_eq!(ct, ConnectionType::Redis);
    }

    #[test]
    fn detects_s3_from_aws_access_key() {
        let (ct, _) = detect_from_key_name("AWS_ACCESS_KEY_ID").unwrap();
        assert_eq!(ct, ConnectionType::S3);
    }

    #[test]
    fn url_suffix_returns_none() {
        // Keys ending in _URL should not be matched by key name (handled by URI parser)
        assert!(detect_from_key_name("DATABASE_URL").is_none());
        assert!(detect_from_key_name("REDIS_URL").is_none());
    }

    #[test]
    fn unknown_key_returns_none() {
        assert!(detect_from_key_name("APP_NAME").is_none());
        assert!(detect_from_key_name("PORT").is_none());
        assert!(detect_from_key_name("LOG_LEVEL").is_none());
    }
}

#[cfg(test)]
mod can_parse_routing_tests {
    use devbox_lib::parsers::env_parser::EnvParser;
    use devbox_lib::parsers::docker_compose::DockerComposeParser;
    use devbox_lib::parsers::database_yml::DatabaseYmlParser;
    use devbox_lib::parsers::ConfigParser;
    use std::path::Path;

    #[test]
    fn env_parser_accepts_dotenv() {
        let p = EnvParser;
        assert!(p.can_parse(Path::new(".env")));
        assert!(p.can_parse(Path::new(".env.local")));
        assert!(p.can_parse(Path::new(".env.production")));
        assert!(p.can_parse(Path::new(".env.staging")));
    }

    #[test]
    fn env_parser_rejects_others() {
        let p = EnvParser;
        assert!(!p.can_parse(Path::new("config.yml")));
        assert!(!p.can_parse(Path::new("docker-compose.yml")));
    }

    #[test]
    fn docker_compose_parser_accepts_compose_files() {
        let p = DockerComposeParser;
        assert!(p.can_parse(Path::new("docker-compose.yml")));
        assert!(p.can_parse(Path::new("docker-compose.yaml")));
        assert!(p.can_parse(Path::new("docker-compose.dev.yml")));
        assert!(p.can_parse(Path::new("compose.yml")));
    }

    #[test]
    fn docker_compose_parser_rejects_others() {
        let p = DockerComposeParser;
        assert!(!p.can_parse(Path::new(".env")));
        assert!(!p.can_parse(Path::new("database.yml")));
    }

    #[test]
    fn database_yml_parser_accepts_rails_config() {
        let p = DatabaseYmlParser;
        // Rails convention: must be at config/database.yml
        assert!(p.can_parse(Path::new("config/database.yml")));
        assert!(p.can_parse(Path::new("config/database.yaml")));
    }

    #[test]
    fn database_yml_parser_rejects_others() {
        let p = DatabaseYmlParser;
        assert!(!p.can_parse(Path::new(".env")));
        assert!(!p.can_parse(Path::new("docker-compose.yml")));
    }
}

#[cfg(test)]
mod detected_connection_confidence_tests {
    use devbox_lib::parsers::DetectedConnection;
    use devbox_lib::models::ConnectionType;

    fn make_connection() -> DetectedConnection {
        DetectedConnection {
            name: "test".to_string(),
            connection_type: ConnectionType::Postgres,
            host: None,
            port: None,
            database: None,
            username: None,
            password: None,
            uri: None,
            source_file: "test.env".to_string(),
            environment: "development".to_string(),
            confidence: 0,
            cloud_service: None,
            extra: serde_json::json!({}),
        }
    }

    #[test]
    fn full_uri_gives_high_confidence() {
        let mut c = make_connection();
        c.uri = Some("postgres://user:pass@localhost:5432/mydb".to_string());
        c.host = Some("localhost".to_string());
        c.port = Some(5432);
        c.database = Some("mydb".to_string());
        c.username = Some("user".to_string());
        c.password = Some("pass".to_string());
        c.calculate_confidence();
        assert!(c.confidence >= 90, "full URI should yield high confidence, got {}", c.confidence);
        assert_eq!(c.confidence_label(), "high");
    }

    #[test]
    fn only_host_gives_low_confidence() {
        let mut c = make_connection();
        c.host = Some("localhost".to_string());
        c.calculate_confidence();
        assert!(c.confidence < 70, "only host should yield low confidence, got {}", c.confidence);
    }

    #[test]
    fn cloud_service_boosts_confidence() {
        let mut c = make_connection();
        c.uri = Some("postgres://user:pass@host.neon.tech/mydb".to_string());
        c.host = Some("host.neon.tech".to_string());
        c.cloud_service = Some("NeonDB".to_string());
        c.calculate_confidence();
        // URI(40) + host(20) + cloud(15) = 75, capped at 100
        assert!(c.confidence >= 70);
    }

    #[test]
    fn confidence_label_mapping() {
        let mut c = make_connection();

        c.confidence = 95;
        assert_eq!(c.confidence_label(), "high");

        c.confidence = 80;
        assert_eq!(c.confidence_label(), "medium");

        c.confidence = 60;
        assert_eq!(c.confidence_label(), "low");

        c.confidence = 30;
        assert_eq!(c.confidence_label(), "very_low");
    }
}
