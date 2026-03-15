/// Integration tests for ScannerService and connection detection.
/// Tests directory scanning, file discovery, .gitignore respect, and deduplication.

#[cfg(test)]
mod scanner_service_tests {
    use devbox_lib::services::ScannerService;
    use std::fs;
    use tempfile::TempDir;

    fn scanner() -> ScannerService {
        ScannerService::new()
    }

    fn create_test_dir() -> TempDir {
        TempDir::new().expect("create temp dir")
    }

    #[tokio::test]
    async fn discovers_dotenv_files() {
        let dir = create_test_dir();
        fs::write(
            dir.path().join(".env"),
            "DATABASE_URL=postgres://localhost/mydb\n",
        )
        .unwrap();
        fs::write(
            dir.path().join(".env.local"),
            "REDIS_URL=redis://localhost:6379\n",
        )
        .unwrap();

        let result = scanner()
            .scan_directory(dir.path().to_str().unwrap())
            .await
            .unwrap();

        assert!(result.scanned_files >= 1, "At least one env file should be scanned");
        assert!(!result.detected_connections.is_empty(), "Should detect connections");

        let pg = result
            .detected_connections
            .iter()
            .find(|c| c.connection_type == "postgres");
        assert!(pg.is_some(), "Postgres connection should be detected");
    }

    #[tokio::test]
    async fn excludes_node_modules() {
        let dir = create_test_dir();

        // Create a .env in node_modules
        fs::create_dir_all(dir.path().join("node_modules/some-pkg")).unwrap();
        fs::write(
            dir.path().join("node_modules/some-pkg/.env"),
            "DATABASE_URL=postgres://should-not-find/db\n",
        )
        .unwrap();

        // Only real project env
        fs::write(
            dir.path().join(".env"),
            "DATABASE_URL=postgres://localhost/mydb\n",
        )
        .unwrap();

        let result = scanner()
            .scan_directory(dir.path().to_str().unwrap())
            .await
            .unwrap();

        // All connections should come from root .env, not node_modules
        let conns = &result.detected_connections;
        for conn in conns {
            assert!(
                !conn.source_file.contains("node_modules"),
                "node_modules must not be scanned: {}",
                conn.source_file
            );
        }
    }

    #[tokio::test]
    async fn excludes_vendor_directory() {
        let dir = create_test_dir();

        fs::create_dir_all(dir.path().join("vendor/bundle")).unwrap();
        fs::write(
            dir.path().join("vendor/bundle/.env"),
            "REDIS_URL=redis://vendor-host:6379\n",
        )
        .unwrap();

        fs::write(dir.path().join(".env"), "REDIS_URL=redis://localhost:6379\n").unwrap();

        let result = scanner()
            .scan_directory(dir.path().to_str().unwrap())
            .await
            .unwrap();

        for conn in &result.detected_connections {
            assert!(
                !conn.source_file.contains("vendor"),
                "vendor dir must be excluded: {}",
                conn.source_file
            );
        }
    }

    #[tokio::test]
    async fn respects_gitignore() {
        let dir = create_test_dir();

        // Create a .git directory so the ignore crate recognizes this as a git repo
        // and applies the .gitignore rules from the directory.
        fs::create_dir(dir.path().join(".git")).unwrap();
        fs::write(dir.path().join(".gitignore"), ".env.secret\n").unwrap();
        fs::write(
            dir.path().join(".env"),
            "DATABASE_URL=postgres://localhost/db\n",
        )
        .unwrap();
        fs::write(
            dir.path().join(".env.secret"),
            "SECRET_DATABASE_URL=postgres://secret-host/secret\n",
        )
        .unwrap();

        let result = scanner()
            .scan_directory(dir.path().to_str().unwrap())
            .await
            .unwrap();

        // The .env.secret should be gitignored
        for conn in &result.detected_connections {
            assert!(
                !conn.source_file.contains(".env.secret"),
                ".gitignored file must not be scanned: {}",
                conn.source_file
            );
        }
    }

    #[tokio::test]
    async fn maps_env_filenames_to_environment_hints() {
        let dir = create_test_dir();

        fs::write(
            dir.path().join(".env.development"),
            "DATABASE_URL=postgres://dev-host/mydb\n",
        )
        .unwrap();
        fs::write(
            dir.path().join(".env.production"),
            "DATABASE_URL=postgres://prod-host/mydb\n",
        )
        .unwrap();

        let result = scanner()
            .scan_directory(dir.path().to_str().unwrap())
            .await
            .unwrap();

        let env_hints: Vec<&str> = result
            .detected_connections
            .iter()
            .filter_map(|c| c.environment_hint.as_deref())
            .collect();

        assert!(
            env_hints.iter().any(|&e| e == "development"),
            "should see development env hint"
        );
        assert!(
            env_hints.iter().any(|&e| e == "production"),
            "should see production env hint"
        );
    }

    #[tokio::test]
    async fn scan_returns_error_for_nonexistent_path() {
        let result = scanner()
            .scan_directory("/nonexistent/path/that/does/not/exist")
            .await;

        assert!(result.is_err(), "scanning nonexistent path must return error");
    }

    #[tokio::test]
    async fn deduplicates_same_connection_from_multiple_files() {
        let dir = create_test_dir();

        // Both files point to the same postgres instance
        fs::write(
            dir.path().join(".env"),
            "DATABASE_URL=postgres://user:pass@localhost:5432/mydb\n",
        )
        .unwrap();
        fs::write(
            dir.path().join(".env.local"),
            "DATABASE_URL=postgres://user:pass@localhost:5432/mydb\n",
        )
        .unwrap();

        let result = scanner()
            .scan_directory(dir.path().to_str().unwrap())
            .await
            .unwrap();

        let pg_count = result
            .detected_connections
            .iter()
            .filter(|c| c.connection_type == "postgres")
            .count();

        assert_eq!(pg_count, 1, "duplicate connections should be deduplicated");
    }

    #[tokio::test]
    async fn parse_uri_clipboard_postgres() {
        let svc = scanner();
        let result = svc
            .parse_uri("postgres://user:pass@db.neon.tech:5432/mydb")
            .unwrap();

        assert_eq!(result.connection_type, "postgres");
        assert!(result.confidence > 0.7, "URI with host+port+db should have high confidence");
    }

    #[tokio::test]
    async fn parse_uri_clipboard_redis() {
        let svc = scanner();
        let result = svc.parse_uri("redis://localhost:6379").unwrap();
        assert_eq!(result.connection_type, "redis");
    }

    #[tokio::test]
    async fn parse_uri_detects_cloud_service() {
        let svc = scanner();
        let result = svc
            .parse_uri("postgres://user:pass@db.abc123.supabase.co:5432/postgres")
            .unwrap();

        let cloud = result.config.get("cloud_service").and_then(|v| v.as_str());
        assert_eq!(cloud, Some("Supabase"), "Supabase hostname should be detected");
    }

    #[tokio::test]
    async fn parse_uri_rejects_unknown_scheme() {
        let svc = scanner();
        let result = svc.parse_uri("ftp://files.example.com/data");
        assert!(result.is_err(), "unknown URI scheme must fail");
    }
}

#[cfg(test)]
mod repository_tests {
    use devbox_lib::db::Database;
    use devbox_lib::db::repository::{
        ConnectionRepository, EnvironmentRepository, ProjectRepository,
    };
    use devbox_lib::models::{ConnectionType, CreateConnection, CreateEnvironment, CreateProject, UpdateProject};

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

    fn create_environment(
        db: &Database,
        project_id: uuid::Uuid,
        name: &str,
    ) -> devbox_lib::models::Environment {
        let repo = EnvironmentRepository::new(db);
        repo.create(CreateEnvironment {
            project_id,
            name: name.to_string(),
            color: None,
        })
        .unwrap()
    }

    // --- Project tests ---

    #[test]
    fn create_and_retrieve_project() {
        let db = setup_db();
        let repo = ProjectRepository::new(&db);

        let created = repo
            .create(CreateProject {
                name: "Test Project".to_string(),
                description: Some("A test project".to_string()),
                color: Some("#6366f1".to_string()),
                icon: None,
                directory: Some("/tmp/test".to_string()),
                folder: None,
            })
            .unwrap();

        assert_eq!(created.name, "Test Project");
        assert_eq!(created.description.as_deref(), Some("A test project"));
        assert_eq!(created.color, "#6366f1");

        let fetched = repo.get(created.id).unwrap();
        assert_eq!(fetched.id, created.id);
    }

    #[test]
    fn list_projects_returns_all() {
        let db = setup_db();
        let repo = ProjectRepository::new(&db);

        for i in 0..3 {
            repo.create(CreateProject {
                name: format!("Project {i}"),
                description: None,
                color: None,
                icon: None,
                directory: None,
                folder: None,
            })
            .unwrap();
        }

        let projects = repo.list().unwrap();
        assert_eq!(projects.len(), 3);
    }

    #[test]
    fn update_project_fields() {
        let db = setup_db();
        let repo = ProjectRepository::new(&db);
        let created = create_project(&db, "Original");

        let updated = repo
            .update(
                created.id,
                UpdateProject {
                    name: Some("Renamed".to_string()),
                    description: Some("Added description".to_string()),
                    color: Some("#ff0000".to_string()),
                    icon: None,
                    directory: None,
                    sort_order: None,
                    folder: None,
                },
            )
            .unwrap();

        assert_eq!(updated.name, "Renamed");
        assert_eq!(updated.color, "#ff0000");
    }

    #[test]
    fn delete_project_removes_it() {
        let db = setup_db();
        let repo = ProjectRepository::new(&db);
        let created = create_project(&db, "To Delete");

        repo.delete(created.id).unwrap();

        let result = repo.get(created.id);
        assert!(
            result.is_err(),
            "fetching deleted project must error"
        );
    }

    #[test]
    fn duplicate_project_name_fails() {
        let db = setup_db();
        let repo = ProjectRepository::new(&db);

        repo.create(CreateProject {
            name: "Unique".to_string(),
            description: None,
            color: None,
            icon: None,
            directory: None,
            folder: None,
        })
        .unwrap();

        let result = repo.create(CreateProject {
            name: "Unique".to_string(),
            description: None,
            color: None,
            icon: None,
            directory: None,
            folder: None,
        });

        assert!(result.is_err(), "duplicate name must fail");
    }

    // --- Environment tests ---

    #[test]
    fn create_and_list_environments() {
        let db = setup_db();
        let project = create_project(&db, "Test Project");
        let env_repo = EnvironmentRepository::new(&db);

        let env = env_repo
            .create(CreateEnvironment {
                project_id: project.id,
                name: "development".to_string(),
                color: Some("#22c55e".to_string()),
            })
            .unwrap();

        assert_eq!(env.name, "development");
        assert_eq!(env.project_id, project.id);

        let envs = env_repo.list_for_project(project.id).unwrap();
        assert_eq!(envs.len(), 1);
    }

    #[test]
    fn environments_cascade_delete_with_project() {
        let db = setup_db();
        let project = create_project(&db, "Test Project");
        let env_repo = EnvironmentRepository::new(&db);
        let proj_repo = ProjectRepository::new(&db);

        env_repo
            .create(CreateEnvironment {
                project_id: project.id,
                name: "staging".to_string(),
                color: None,
            })
            .unwrap();

        proj_repo.delete(project.id).unwrap();

        let envs = env_repo.list_for_project(project.id).unwrap();
        assert!(
            envs.is_empty(),
            "environments should cascade-delete with project"
        );
    }

    // --- Connection tests ---

    #[test]
    fn create_and_retrieve_connection() {
        let db = setup_db();
        let project = create_project(&db, "Proj");
        let env = create_environment(&db, project.id, "dev");
        let conn_repo = ConnectionRepository::new(&db);

        let conn = conn_repo
            .create(CreateConnection {
                environment_id: env.id,
                name: "Local Postgres".to_string(),
                connection_type: ConnectionType::Postgres,
                config: serde_json::json!({
                    "host": "localhost",
                    "port": 5432,
                    "database": "mydb"
                }),
                credential_ref: None,
                tunnel_config: None,
                ssl_config: None,
                proxy_config: None,
                tags: Some(vec!["local".to_string()]),
            })
            .unwrap();

        assert_eq!(conn.name, "Local Postgres");
        assert_eq!(conn.connection_type, ConnectionType::Postgres);
        assert_eq!(conn.tags, vec!["local"]);

        let fetched = conn_repo.get(conn.id).unwrap();
        assert_eq!(fetched.id, conn.id);
    }

    #[test]
    fn list_connections_for_environment() {
        let db = setup_db();
        let project = create_project(&db, "Proj");
        let env = create_environment(&db, project.id, "dev");
        let conn_repo = ConnectionRepository::new(&db);

        let types = [ConnectionType::Postgres, ConnectionType::Redis, ConnectionType::MongoDB];
        for (i, ct) in types.iter().enumerate() {
            conn_repo
                .create(CreateConnection {
                    environment_id: env.id,
                    name: format!("Conn {i}"),
                    connection_type: *ct,
                    config: serde_json::json!({}),
                    credential_ref: None,
                    tunnel_config: None,
                    ssl_config: None,
                    proxy_config: None,
                    tags: None,
                })
                .unwrap();
        }

        let conns = conn_repo.list_for_environment(env.id).unwrap();
        assert_eq!(conns.len(), 3);
    }

    #[test]
    fn delete_connection() {
        let db = setup_db();
        let project = create_project(&db, "Proj");
        let env = create_environment(&db, project.id, "dev");
        let conn_repo = ConnectionRepository::new(&db);

        let conn = conn_repo
            .create(CreateConnection {
                environment_id: env.id,
                name: "To Delete".to_string(),
                connection_type: ConnectionType::Redis,
                config: serde_json::json!({}),
                credential_ref: None,
                tunnel_config: None,
                ssl_config: None,
                proxy_config: None,
                tags: None,
            })
            .unwrap();

        conn_repo.delete(conn.id).unwrap();

        let result = conn_repo.get(conn.id);
        assert!(result.is_err(), "fetching deleted connection must error");
    }

    // --- Settings tests ---

    #[test]
    fn get_set_setting() {
        let db = setup_db();
        let repo = devbox_lib::db::repository::Repository::new(&db);

        repo.set_setting("theme", "dark").unwrap();
        let value = repo.get_setting("theme").unwrap();
        assert_eq!(value, Some("dark".to_string()));
    }

    #[test]
    fn get_missing_setting_returns_none() {
        let db = setup_db();
        let repo = devbox_lib::db::repository::Repository::new(&db);

        let value = repo.get_setting("nonexistent_key").unwrap();
        assert!(value.is_none());
    }

    #[test]
    fn update_setting_with_insert_or_replace() {
        let db = setup_db();
        let repo = devbox_lib::db::repository::Repository::new(&db);

        repo.set_setting("theme", "light").unwrap();
        repo.set_setting("theme", "dark").unwrap();

        let value = repo.get_setting("theme").unwrap();
        assert_eq!(value, Some("dark".to_string()));
    }
}
