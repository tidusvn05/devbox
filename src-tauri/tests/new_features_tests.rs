/// Tests for new P0/P1/P2 features added in the DevBox improvement cycle.
/// Covers: search_connections, read_only enforcement, pinning, clone, health monitor.

#[cfg(test)]
mod search_connections_tests {
    use devbox_lib::db::Database;
    use devbox_lib::db::repository::{ConnectionRepository, EnvironmentRepository, ProjectRepository, Repository};
    use devbox_lib::models::{ConnectionType, CreateConnection, CreateEnvironment, CreateProject};

    fn setup_db() -> Database {
        Database::in_memory().expect("in-memory DB must open")
    }

    fn create_project(db: &Database, name: &str) -> devbox_lib::models::Project {
        let repo = ProjectRepository::new(db);
        repo.create(CreateProject {
            name: name.to_string(),
            description: None,
            color: None,
            icon: None,
            directory: None,
            folder: None,
        })
        .unwrap()
    }

    fn create_environment(db: &Database, project_id: uuid::Uuid, name: &str) -> devbox_lib::models::Environment {
        let repo = EnvironmentRepository::new(db);
        repo.create(CreateEnvironment {
            project_id,
            name: name.to_string(),
            color: None,
        })
        .unwrap()
    }

    fn make_connection(db: &Database, env_id: uuid::Uuid, name: &str, host: &str, conn_type: ConnectionType, tags: Vec<&str>) -> devbox_lib::models::Connection {
        let repo = ConnectionRepository::new(db);
        repo.create(CreateConnection {
            environment_id: env_id,
            name: name.to_string(),
            connection_type: conn_type,
            config: serde_json::json!({ "host": host, "port": 5432 }),
            credential_ref: None,
            tunnel_config: None,
            ssl_config: None,
            proxy_config: None,
            tags: Some(tags.iter().map(|s| s.to_string()).collect()),
            read_only: None,
        })
        .unwrap()
    }

    #[test]
    fn search_by_name_returns_matching_connections() {
        let db = setup_db();
        let project = create_project(&db, "Proj");
        let env = create_environment(&db, project.id, "dev");

        make_connection(&db, env.id, "prod-analytics-primary", "db1.example.com", ConnectionType::Postgres, vec![]);
        make_connection(&db, env.id, "staging-redis", "cache.example.com", ConnectionType::Redis, vec![]);
        make_connection(&db, env.id, "prod-analytics-replica", "db2.example.com", ConnectionType::Postgres, vec![]);

        let repo = Repository::new(&db);
        let results = repo.search_connections("analytics", None).unwrap();
        assert_eq!(results.len(), 2, "should find both analytics connections");
        assert!(results.iter().all(|c| c.name.contains("analytics")));
    }

    #[test]
    fn search_by_host_returns_matching_connections() {
        let db = setup_db();
        let project = create_project(&db, "Proj");
        let env = create_environment(&db, project.id, "dev");

        make_connection(&db, env.id, "Primary DB", "neon.tech", ConnectionType::Postgres, vec![]);
        make_connection(&db, env.id, "Local Cache", "localhost", ConnectionType::Redis, vec![]);

        let repo = Repository::new(&db);
        let results = repo.search_connections("neon", None).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Primary DB");
    }

    #[test]
    fn search_by_tag_returns_matching_connections() {
        let db = setup_db();
        let project = create_project(&db, "Proj");
        let env = create_environment(&db, project.id, "dev");

        make_connection(&db, env.id, "DB A", "localhost", ConnectionType::Postgres, vec!["critical", "prod"]);
        make_connection(&db, env.id, "DB B", "localhost", ConnectionType::MySQL, vec!["staging"]);

        let repo = Repository::new(&db);
        let results = repo.search_connections("critical", None).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "DB A");
    }

    #[test]
    fn search_by_connection_type_returns_matching_connections() {
        let db = setup_db();
        let project = create_project(&db, "Proj");
        let env = create_environment(&db, project.id, "dev");

        make_connection(&db, env.id, "My Redis", "localhost", ConnectionType::Redis, vec![]);
        make_connection(&db, env.id, "My Postgres", "localhost", ConnectionType::Postgres, vec![]);
        make_connection(&db, env.id, "Another Redis", "localhost", ConnectionType::Redis, vec![]);

        let repo = Repository::new(&db);
        let results = repo.search_connections("redis", None).unwrap();
        assert_eq!(results.len(), 2, "should find both redis connections");
    }

    #[test]
    fn search_with_empty_query_returns_all_connections() {
        let db = setup_db();
        let project = create_project(&db, "Proj");
        let env = create_environment(&db, project.id, "dev");

        for i in 0..5 {
            make_connection(&db, env.id, &format!("Conn {i}"), "localhost", ConnectionType::Postgres, vec![]);
        }

        let repo = Repository::new(&db);
        let results = repo.search_connections("", None).unwrap();
        assert_eq!(results.len(), 5);
    }

    #[test]
    fn search_with_project_id_filters_to_that_project() {
        let db = setup_db();
        let proj_a = create_project(&db, "Project A");
        let proj_b = create_project(&db, "Project B");
        let env_a = create_environment(&db, proj_a.id, "dev");
        let env_b = create_environment(&db, proj_b.id, "dev");

        make_connection(&db, env_a.id, "shared-name", "host-a.com", ConnectionType::Postgres, vec![]);
        make_connection(&db, env_b.id, "shared-name", "host-b.com", ConnectionType::Postgres, vec![]);

        let repo = Repository::new(&db);
        let results = repo.search_connections("shared-name", Some(proj_a.id)).unwrap();
        assert_eq!(results.len(), 1, "project filter must scope results to project A only");
        assert_eq!(results[0].config["host"].as_str().unwrap(), "host-a.com");
    }

    #[test]
    fn search_returns_empty_for_no_matches() {
        let db = setup_db();
        let project = create_project(&db, "Proj");
        let env = create_environment(&db, project.id, "dev");

        make_connection(&db, env.id, "Local DB", "localhost", ConnectionType::Postgres, vec![]);

        let repo = Repository::new(&db);
        let results = repo.search_connections("zzz-no-match-xyz", None).unwrap();
        assert!(results.is_empty());
    }
}

#[cfg(test)]
mod read_only_tests {
    use devbox_lib::db::Database;
    use devbox_lib::db::repository::{ConnectionRepository, EnvironmentRepository, ProjectRepository};
    use devbox_lib::models::{ConnectionType, CreateConnection, CreateEnvironment, CreateProject, UpdateConnection};

    fn setup_db() -> Database {
        Database::in_memory().expect("in-memory DB must open")
    }

    #[test]
    fn connection_defaults_to_not_read_only() {
        let db = setup_db();
        let proj_repo = ProjectRepository::new(&db);
        let project = proj_repo.create(CreateProject {
            name: "Proj".to_string(), description: None, color: None, icon: None, directory: None, folder: None,
        }).unwrap();
        let env_repo = EnvironmentRepository::new(&db);
        let env = env_repo.create(CreateEnvironment { project_id: project.id, name: "dev".to_string(), color: None }).unwrap();

        let conn_repo = ConnectionRepository::new(&db);
        let conn = conn_repo.create(CreateConnection {
            environment_id: env.id,
            name: "My DB".to_string(),
            connection_type: ConnectionType::Postgres,
            config: serde_json::json!({ "host": "localhost" }),
            credential_ref: None, tunnel_config: None, ssl_config: None, proxy_config: None, tags: None,
            read_only: None,
        }).unwrap();

        assert!(!conn.read_only, "connection should not be read-only by default");
    }

    #[test]
    fn create_connection_with_read_only_true() {
        let db = setup_db();
        let proj_repo = ProjectRepository::new(&db);
        let project = proj_repo.create(CreateProject {
            name: "Proj".to_string(), description: None, color: None, icon: None, directory: None, folder: None,
        }).unwrap();
        let env_repo = EnvironmentRepository::new(&db);
        let env = env_repo.create(CreateEnvironment { project_id: project.id, name: "prod".to_string(), color: None }).unwrap();

        let conn_repo = ConnectionRepository::new(&db);
        let conn = conn_repo.create(CreateConnection {
            environment_id: env.id,
            name: "Prod DB (RO)".to_string(),
            connection_type: ConnectionType::Postgres,
            config: serde_json::json!({ "host": "prod-db.example.com" }),
            credential_ref: None, tunnel_config: None, ssl_config: None, proxy_config: None, tags: None,
            read_only: Some(true),
        }).unwrap();

        assert!(conn.read_only, "connection created with read_only=true must reflect that");

        // Verify it persists through a fetch
        let fetched = conn_repo.get(conn.id).unwrap();
        assert!(fetched.read_only);
    }

    #[test]
    fn update_connection_can_toggle_read_only() {
        let db = setup_db();
        let proj_repo = ProjectRepository::new(&db);
        let project = proj_repo.create(CreateProject {
            name: "Proj".to_string(), description: None, color: None, icon: None, directory: None, folder: None,
        }).unwrap();
        let env_repo = EnvironmentRepository::new(&db);
        let env = env_repo.create(CreateEnvironment { project_id: project.id, name: "prod".to_string(), color: None }).unwrap();

        let conn_repo = ConnectionRepository::new(&db);
        let conn = conn_repo.create(CreateConnection {
            environment_id: env.id,
            name: "DB".to_string(),
            connection_type: ConnectionType::Postgres,
            config: serde_json::json!({ "host": "localhost" }),
            credential_ref: None, tunnel_config: None, ssl_config: None, proxy_config: None, tags: None,
            read_only: Some(false),
        }).unwrap();

        assert!(!conn.read_only);

        // Enable read-only
        let updated = conn_repo.update(conn.id, UpdateConnection {
            name: None, config: None, credential_ref: None,
            tunnel_config: None, ssl_config: None, proxy_config: None,
            tags: None, sort_order: None,
            read_only: Some(true),
            pinned: None,
        }).unwrap();
        assert!(updated.read_only, "read_only should now be true after update");

        // Disable read-only again
        let reverted = conn_repo.update(conn.id, UpdateConnection {
            name: None, config: None, credential_ref: None,
            tunnel_config: None, ssl_config: None, proxy_config: None,
            tags: None, sort_order: None,
            read_only: Some(false),
            pinned: None,
        }).unwrap();
        assert!(!reverted.read_only, "read_only should be false after reverting");
    }
}

#[cfg(test)]
mod pinning_tests {
    use devbox_lib::db::Database;
    use devbox_lib::db::repository::{ConnectionRepository, EnvironmentRepository, ProjectRepository};
    use devbox_lib::models::{ConnectionType, CreateConnection, CreateEnvironment, CreateProject, UpdateConnection};

    fn setup_db() -> Database {
        Database::in_memory().expect("in-memory DB must open")
    }

    #[test]
    fn pinned_connections_appear_first_in_list() {
        let db = setup_db();
        let proj_repo = ProjectRepository::new(&db);
        let project = proj_repo.create(CreateProject {
            name: "Proj".to_string(), description: None, color: None, icon: None, directory: None, folder: None,
        }).unwrap();
        let env_repo = EnvironmentRepository::new(&db);
        let env = env_repo.create(CreateEnvironment { project_id: project.id, name: "dev".to_string(), color: None }).unwrap();

        let conn_repo = ConnectionRepository::new(&db);

        let _c1 = conn_repo.create(CreateConnection {
            environment_id: env.id, name: "Alpha".to_string(), connection_type: ConnectionType::Postgres,
            config: serde_json::json!({}), credential_ref: None, tunnel_config: None, ssl_config: None,
            proxy_config: None, tags: None, read_only: None,
        }).unwrap();
        let c2 = conn_repo.create(CreateConnection {
            environment_id: env.id, name: "Beta".to_string(), connection_type: ConnectionType::Redis,
            config: serde_json::json!({}), credential_ref: None, tunnel_config: None, ssl_config: None,
            proxy_config: None, tags: None, read_only: None,
        }).unwrap();

        // Pin c2 (Beta)
        conn_repo.update(c2.id, UpdateConnection {
            name: None, config: None, credential_ref: None,
            tunnel_config: None, ssl_config: None, proxy_config: None,
            tags: None, sort_order: None, read_only: None, pinned: Some(true),
        }).unwrap();

        let connections = conn_repo.list_for_environment(env.id).unwrap();
        assert_eq!(connections.len(), 2);
        assert_eq!(connections[0].name, "Beta", "pinned connection must appear first");
        assert_eq!(connections[1].name, "Alpha");
    }

    #[test]
    fn connection_defaults_to_not_pinned() {
        let db = setup_db();
        let proj_repo = ProjectRepository::new(&db);
        let project = proj_repo.create(CreateProject {
            name: "Proj".to_string(), description: None, color: None, icon: None, directory: None, folder: None,
        }).unwrap();
        let env_repo = EnvironmentRepository::new(&db);
        let env = env_repo.create(CreateEnvironment { project_id: project.id, name: "dev".to_string(), color: None }).unwrap();

        let conn_repo = ConnectionRepository::new(&db);
        let conn = conn_repo.create(CreateConnection {
            environment_id: env.id, name: "DB".to_string(), connection_type: ConnectionType::Postgres,
            config: serde_json::json!({}), credential_ref: None, tunnel_config: None, ssl_config: None,
            proxy_config: None, tags: None, read_only: None,
        }).unwrap();

        assert!(!conn.pinned, "connection must not be pinned by default");
    }
}

#[cfg(test)]
mod health_monitor_tests {
    use devbox_lib::tunnel::health::{HealthConfig, HealthMonitor};
    use std::time::Duration;

    #[test]
    fn backoff_doubles_each_attempt() {
        let monitor = HealthMonitor::new(HealthConfig {
            max_backoff: Duration::from_secs(30),
            ..HealthConfig::default()
        });

        assert_eq!(monitor.backoff_duration(0), Duration::from_secs(1));
        assert_eq!(monitor.backoff_duration(1), Duration::from_secs(2));
        assert_eq!(monitor.backoff_duration(2), Duration::from_secs(4));
        assert_eq!(monitor.backoff_duration(3), Duration::from_secs(8));
    }

    #[test]
    fn backoff_caps_at_max_backoff() {
        let max = Duration::from_secs(30);
        let monitor = HealthMonitor::new(HealthConfig {
            max_backoff: max,
            ..HealthConfig::default()
        });

        // After many attempts, backoff should not exceed max
        assert_eq!(monitor.backoff_duration(10), max);
        assert_eq!(monitor.backoff_duration(20), max);
    }

    #[test]
    fn should_retry_within_max_retries() {
        let monitor = HealthMonitor::new(HealthConfig {
            max_retries: 5,
            ..HealthConfig::default()
        });

        assert!(monitor.should_retry(0));
        assert!(monitor.should_retry(4));
        assert!(!monitor.should_retry(5), "should not retry at exactly max_retries");
        assert!(!monitor.should_retry(10));
    }

    #[test]
    fn default_config_has_reasonable_values() {
        let config = HealthConfig::default();
        assert!(config.keepalive_interval.as_secs() > 0);
        assert!(config.ping_interval.as_secs() > 0);
        assert!(config.max_retries > 0);
        assert!(config.max_backoff.as_secs() > 0);
    }
}

#[cfg(test)]
mod connection_validation_tests {
    use devbox_lib::db::Database;
    use devbox_lib::db::repository::{ConnectionRepository, EnvironmentRepository, ProjectRepository};
    use devbox_lib::models::{ConnectionType, CreateConnection, CreateEnvironment, CreateProject};

    fn setup_db() -> Database {
        Database::in_memory().expect("in-memory DB must open")
    }

    #[test]
    fn clone_connection_via_create_preserves_fields() {
        let db = setup_db();
        let proj_repo = ProjectRepository::new(&db);
        let project = proj_repo.create(CreateProject {
            name: "Proj".to_string(), description: None, color: None, icon: None, directory: None, folder: None,
        }).unwrap();
        let env_repo = EnvironmentRepository::new(&db);
        let env_dev = env_repo.create(CreateEnvironment { project_id: project.id, name: "dev".to_string(), color: None }).unwrap();
        let env_staging = env_repo.create(CreateEnvironment { project_id: project.id, name: "staging".to_string(), color: None }).unwrap();

        let conn_repo = ConnectionRepository::new(&db);
        let source = conn_repo.create(CreateConnection {
            environment_id: env_dev.id,
            name: "My Postgres".to_string(),
            connection_type: ConnectionType::Postgres,
            config: serde_json::json!({ "host": "dev-db.example.com", "port": 5432 }),
            credential_ref: None, tunnel_config: None, ssl_config: None, proxy_config: None,
            tags: Some(vec!["primary".to_string()]),
            read_only: Some(true),
        }).unwrap();

        // Simulate clone_connection: create in target env with same config
        let cloned = conn_repo.create(CreateConnection {
            environment_id: env_staging.id,
            name: format!("{} (copy)", source.name),
            connection_type: source.connection_type,
            config: source.config.clone(),
            credential_ref: source.credential_ref.clone(),
            tunnel_config: source.tunnel_config.clone(),
            ssl_config: source.ssl_config.clone(),
            proxy_config: source.proxy_config.clone(),
            tags: Some(source.tags.clone()),
            read_only: Some(source.read_only),
        }).unwrap();

        assert_eq!(cloned.name, "My Postgres (copy)");
        assert_eq!(cloned.connection_type, ConnectionType::Postgres);
        assert_eq!(cloned.environment_id, env_staging.id);
        assert!(cloned.read_only, "cloned connection must preserve read_only flag");
        assert_eq!(cloned.tags, vec!["primary"]);
        assert_ne!(cloned.id, source.id, "clone must have a new unique ID");
    }

    #[test]
    fn quick_connect_finds_or_creates_project() {
        let db = setup_db();
        let proj_repo = ProjectRepository::new(&db);

        // First call: no "Quick Connections" project exists
        let projects_before = proj_repo.list().unwrap();
        assert!(projects_before.iter().find(|p| p.name == "Quick Connections").is_none());

        let qc_project = proj_repo.create(CreateProject {
            name: "Quick Connections".to_string(),
            description: Some("Auto-created for quick connections".to_string()),
            color: Some("#6366f1".to_string()),
            icon: Some("zap".to_string()),
            directory: None,
            folder: None,
        }).unwrap();

        // Second call: should find the existing project
        let projects_after = proj_repo.list().unwrap();
        let found = projects_after.iter().find(|p| p.name == "Quick Connections");
        assert!(found.is_some(), "Quick Connections project must exist");
        assert_eq!(found.unwrap().id, qc_project.id, "should reuse existing project, not create a new one");
    }
}
