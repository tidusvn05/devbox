use crate::db::Database;
use serde_json::json;
use tracing::info;

pub struct AuditService<'a> {
    db: &'a Database,
}

impl<'a> AuditService<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    pub fn log_connection_test(&self, connection_id: &str, success: bool) {
        let details = json!({ "success": success });
        self.log("connection.test", Some("connection"), Some(connection_id), Some(&details));
    }

    pub fn log_connection_open(&self, connection_id: &str) {
        self.log("connection.open", Some("connection"), Some(connection_id), None);
    }

    pub fn log_connection_close(&self, connection_id: &str, duration_secs: Option<u64>) {
        let details = duration_secs.map(|d| json!({ "duration_secs": d }));
        self.log("connection.close", Some("connection"), Some(connection_id), details.as_ref());
    }

    pub fn log_credential_view(&self, connection_id: &str) {
        self.log("credential.view", Some("connection"), Some(connection_id), None);
    }

    pub fn log_credential_copy(&self, connection_id: &str) {
        self.log("credential.copy", Some("connection"), Some(connection_id), None);
    }

    pub fn log_query_execute(&self, connection_id: &str, query_hash: &str) {
        let details = json!({ "query_hash": query_hash });
        self.log("query.execute", Some("connection"), Some(connection_id), Some(&details));
    }

    pub fn log_export_create(&self, format: &str, project_ids: &[String], include_credentials: bool) {
        let details = json!({
            "format": format,
            "project_ids": project_ids,
            "include_credentials": include_credentials,
        });
        self.log("export.create", None, None, Some(&details));
    }

    pub fn log_import_apply(&self, source_format: &str, project_count: usize) {
        let details = json!({
            "source_format": source_format,
            "project_count": project_count,
        });
        self.log("import.apply", None, None, Some(&details));
    }

    pub fn log_settings_change(&self, setting_key: &str) {
        let details = json!({ "setting_key": setting_key });
        self.log("settings.change", Some("settings"), None, Some(&details));
    }

    fn log(&self, action: &str, entity_type: Option<&str>, entity_id: Option<&str>, details: Option<&serde_json::Value>) {
        let repo = crate::db::repository::Repository::new(self.db);
        if let Err(e) = repo.add_audit_log(action, entity_type, entity_id, details) {
            tracing::error!(action = action, error = %e, "Failed to write audit log");
        } else {
            info!(action = action, "Audit event logged");
        }
    }
}
