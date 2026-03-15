use crate::security::{EncryptionService, KeychainService};

pub struct SecurityService {
    pub keychain: KeychainService,
    pub encryption: EncryptionService,
}

impl SecurityService {
    pub fn new() -> Self {
        Self {
            keychain: KeychainService::new(),
            encryption: EncryptionService::new(),
        }
    }

    pub fn encrypt_export(&self, data: &[u8], password: &str) -> Result<Vec<u8>, String> {
        self.encryption.encrypt_export(data, password).map_err(|e| e.to_string())
    }

    pub fn decrypt_export(&self, data: &[u8], password: &str) -> Result<Vec<u8>, String> {
        self.encryption.decrypt_export(data, password).map_err(|e| e.to_string())
    }
}

impl Default for SecurityService {
    fn default() -> Self {
        Self::new()
    }
}
