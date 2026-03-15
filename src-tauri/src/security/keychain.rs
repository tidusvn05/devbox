use keyring::Entry;
use thiserror::Error;
use tracing::{info, warn};

const SERVICE_NAME: &str = "com.devbox.app";

#[derive(Debug, Error)]
pub enum KeychainError {
    #[error("Keychain error: {0}")]
    Keychain(#[from] keyring::Error),
    #[error("Credential not found for account: {0}")]
    NotFound(String),
}

pub struct KeychainService;

impl KeychainService {
    pub fn new() -> Self {
        Self
    }

    /// Store a credential in the OS keychain.
    /// The account is typically the connection UUID.
    pub fn store_credential(&self, account: &str, secret: &str) -> Result<(), KeychainError> {
        let entry = Entry::new(SERVICE_NAME, account)?;
        entry.set_password(secret)?;
        info!(account = account, "Credential stored in keychain");
        Ok(())
    }

    /// Retrieve a credential from the OS keychain.
    pub fn get_credential(&self, account: &str) -> Result<String, KeychainError> {
        let entry = Entry::new(SERVICE_NAME, account)?;
        match entry.get_password() {
            Ok(password) => Ok(password),
            Err(keyring::Error::NoEntry) => {
                warn!(account = account, "Credential not found in keychain");
                Err(KeychainError::NotFound(account.to_string()))
            }
            Err(e) => Err(KeychainError::Keychain(e)),
        }
    }

    /// Delete a credential from the OS keychain.
    pub fn delete_credential(&self, account: &str) -> Result<(), KeychainError> {
        let entry = Entry::new(SERVICE_NAME, account)?;
        match entry.delete_credential() {
            Ok(()) => {
                info!(account = account, "Credential deleted from keychain");
                Ok(())
            }
            Err(keyring::Error::NoEntry) => {
                // Already gone, not an error
                Ok(())
            }
            Err(e) => Err(KeychainError::Keychain(e)),
        }
    }
}

impl Default for KeychainService {
    fn default() -> Self {
        Self::new()
    }
}
