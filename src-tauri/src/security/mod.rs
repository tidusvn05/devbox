pub mod keychain;
pub mod encryption;
pub mod audit;

pub use keychain::KeychainService;
pub use encryption::EncryptionService;
pub use audit::AuditService;

use zeroize::Zeroize;

/// A string that is zeroed from memory on drop.
#[derive(Clone)]
pub struct SensitiveString(String);

impl SensitiveString {
    pub fn new(s: String) -> Self {
        Self(s)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Drop for SensitiveString {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl std::fmt::Debug for SensitiveString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SensitiveString(***)")
    }
}
