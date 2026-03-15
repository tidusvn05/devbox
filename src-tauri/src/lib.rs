pub mod commands;
pub mod db;
pub mod drivers;
pub mod models;
pub mod parsers;
pub mod security;
pub mod services;
pub mod tunnel;

use db::Database;
use drivers::DriverRegistry;
use security::KeychainService;
use services::ConnectionPool;
use tunnel::manager::TunnelManager;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            // Initialize database in app data directory
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to get app data directory");
            std::fs::create_dir_all(&app_data_dir).expect("Failed to create app data directory");

            let db_path = app_data_dir.join("devbox.db");
            let database =
                Database::new(&db_path).expect("Failed to initialize database");

            // Initialize services
            let keychain = KeychainService::new();
            let registry = DriverRegistry::new();
            let connection_pool = ConnectionPool::new();
            let tunnel_manager = TunnelManager::new();

            // Register state
            app.manage(database);
            app.manage(keychain);
            app.manage(registry);
            app.manage(connection_pool);
            app.manage(tunnel_manager);

            let log_level = if cfg!(debug_assertions) {
                log::LevelFilter::Debug
            } else {
                log::LevelFilter::Warn
            };
            app.handle().plugin(
                tauri_plugin_log::Builder::default()
                    .level(log_level)
                    .build(),
            )?;

            tracing::info!("DevBox application initialized");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Project commands
            commands::project::create_project,
            commands::project::get_project,
            commands::project::list_projects,
            commands::project::update_project,
            commands::project::delete_project,
            // Environment commands
            commands::environment::create_environment,
            commands::environment::list_environments,
            commands::environment::update_environment,
            commands::environment::delete_environment,
            // Connection commands
            commands::connection::create_connection,
            commands::connection::get_connection,
            commands::connection::list_connections,
            commands::connection::delete_connection,
            commands::connection::test_connection,
            commands::connection::store_credential,
            commands::connection::get_driver_schema,
            commands::connection::search_connections,
            commands::connection::test_connection_config,
            commands::connection::clone_connection,
            commands::connection::diagnose_connection,
            commands::connection::quick_connect,
            commands::connection::update_connection,
            // Query commands
            commands::query::execute_query,
            commands::query::create_saved_query,
            commands::query::list_saved_queries,
            commands::query::delete_saved_query,
            commands::query::get_query_history,
            // Tunnel commands
            commands::tunnel::start_tunnel,
            commands::tunnel::stop_tunnel,
            commands::tunnel::get_tunnel_status,
            commands::tunnel::list_tunnels,
            // Scan commands
            commands::scan::scan_directory,
            commands::scan::scan_file,
            commands::scan::parse_connection_uri,
            // Import/Export commands
            commands::import_export::export_projects,
            commands::import_export::import_projects,
            commands::import_export::export_json,
            commands::import_export::import_json,
            // Settings commands
            commands::settings::get_setting,
            commands::settings::set_setting,
            commands::settings::get_all_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
