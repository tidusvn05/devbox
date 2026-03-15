pub mod repository;

use rusqlite::Connection;
use std::path::Path;
use std::sync::Mutex;
use tracing::info;

pub struct Database {
    pub conn: Mutex<Connection>,
}

impl Database {
    pub fn new(path: &Path) -> Result<Self, rusqlite::Error> {
        let conn = Connection::open(path)?;

        // Enable WAL mode for better concurrency
        conn.execute_batch("PRAGMA journal_mode=WAL;")?;
        conn.execute_batch("PRAGMA foreign_keys=ON;")?;
        conn.execute_batch("PRAGMA busy_timeout=5000;")?;

        let db = Self {
            conn: Mutex::new(conn),
        };
        db.run_migrations()?;

        info!("Database initialized at {}", path.display());
        Ok(db)
    }

    pub fn in_memory() -> Result<Self, rusqlite::Error> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys=ON;")?;

        let db = Self {
            conn: Mutex::new(conn),
        };
        db.run_migrations()?;
        Ok(db)
    }

    fn run_migrations(&self) -> Result<(), rusqlite::Error> {
        let conn = self.conn.lock().expect("Failed to lock database");
        conn.execute_batch(include_str!("migrations/001_initial.sql"))?;
        // Run additive migrations (ALTER TABLE with IF NOT EXISTS pattern via ignore)
        // SQLite doesn't support IF NOT EXISTS for ALTER TABLE, so we check first
        let has_read_only: bool = conn
            .prepare("SELECT sql FROM sqlite_master WHERE type='table' AND name='connections'")
            .and_then(|mut stmt| stmt.query_row([], |row| row.get::<_, String>(0)))
            .map(|sql| sql.contains("read_only"))
            .unwrap_or(false);
        if !has_read_only {
            conn.execute_batch(include_str!("migrations/002_improvements.sql"))?;
        }
        info!("Database migrations applied");
        Ok(())
    }
}
