use aes_gcm::aead::{Aead, KeyInit, OsRng};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::Argon2;
use sha2::{Digest, Sha256};
use thiserror::Error;
use zeroize::Zeroize;

/// Magic bytes for DevBox export files
const MAGIC: &[u8; 4] = b"DVBX";
/// Current format version
const FORMAT_VERSION: u16 = 1;
/// Argon2id parameters
const ARGON2_ITERATIONS: u32 = 4;
const ARGON2_MEMORY_KB: u32 = 128 * 1024; // 128 MB
const ARGON2_PARALLELISM: u32 = 4;
const SALT_LEN: usize = 32;
const NONCE_LEN: usize = 12;
const KEY_LEN: usize = 32;

#[derive(Debug, Error)]
pub enum EncryptionError {
    #[error("Encryption failed: {0}")]
    Encrypt(String),
    #[error("Decryption failed: {0}")]
    Decrypt(String),
    #[error("Invalid export file format")]
    InvalidFormat,
    #[error("Version mismatch: expected {expected}, got {got}")]
    VersionMismatch { expected: u16, got: u16 },
    #[error("Checksum verification failed")]
    ChecksumMismatch,
    #[error("Key derivation failed: {0}")]
    KeyDerivation(String),
}

pub struct EncryptionService;

impl EncryptionService {
    pub fn new() -> Self {
        Self
    }

    /// Derive an AES-256 key from a password and salt using Argon2id.
    fn derive_key(&self, password: &[u8], salt: &[u8]) -> Result<[u8; KEY_LEN], EncryptionError> {
        let params = argon2::Params::new(
            ARGON2_MEMORY_KB,
            ARGON2_ITERATIONS,
            ARGON2_PARALLELISM,
            Some(KEY_LEN),
        )
        .map_err(|e| EncryptionError::KeyDerivation(e.to_string()))?;

        let argon2 = Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);

        let mut key = [0u8; KEY_LEN];
        argon2
            .hash_password_into(password, salt, &mut key)
            .map_err(|e| EncryptionError::KeyDerivation(e.to_string()))?;

        Ok(key)
    }

    /// Encrypt data for export using the .devbox file format.
    ///
    /// Format: MAGIC(4) | VERSION(2) | SALT(32) | ITERATIONS(4) | MEMORY_KB(4) | PARALLELISM(4) |
    ///         NONCE(12) | CIPHERTEXT(variable) | SHA256_CHECKSUM(32)
    pub fn encrypt_export(&self, plaintext: &[u8], password: &str) -> Result<Vec<u8>, EncryptionError> {
        use aes_gcm::aead::rand_core::RngCore;

        // Generate random salt and nonce
        let mut salt = [0u8; SALT_LEN];
        let mut nonce_bytes = [0u8; NONCE_LEN];
        OsRng.fill_bytes(&mut salt);
        OsRng.fill_bytes(&mut nonce_bytes);

        // Derive key
        let mut key = self.derive_key(password.as_bytes(), &salt)?;

        // Encrypt
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| EncryptionError::Encrypt(e.to_string()))?;
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = cipher
            .encrypt(nonce, plaintext)
            .map_err(|e| EncryptionError::Encrypt(e.to_string()))?;

        // Zero the key
        key.zeroize();

        // Build the file
        let mut output = Vec::new();
        output.extend_from_slice(MAGIC);
        output.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
        output.extend_from_slice(&salt);
        output.extend_from_slice(&ARGON2_ITERATIONS.to_le_bytes());
        output.extend_from_slice(&ARGON2_MEMORY_KB.to_le_bytes());
        output.extend_from_slice(&ARGON2_PARALLELISM.to_le_bytes());
        output.extend_from_slice(&nonce_bytes);
        output.extend_from_slice(&ciphertext);

        // Compute SHA-256 checksum of everything so far
        let checksum = Sha256::digest(&output);
        output.extend_from_slice(&checksum);

        Ok(output)
    }

    /// Decrypt a .devbox export file.
    pub fn decrypt_export(&self, data: &[u8], password: &str) -> Result<Vec<u8>, EncryptionError> {
        // Minimum size: 4 + 2 + 32 + 4 + 4 + 4 + 12 + 16(min GCM) + 32 = 110
        if data.len() < 110 {
            return Err(EncryptionError::InvalidFormat);
        }

        // Verify magic
        if &data[0..4] != MAGIC {
            return Err(EncryptionError::InvalidFormat);
        }

        // Read version
        let version = u16::from_le_bytes([data[4], data[5]]);
        if version != FORMAT_VERSION {
            return Err(EncryptionError::VersionMismatch {
                expected: FORMAT_VERSION,
                got: version,
            });
        }

        // Verify checksum
        let checksum_start = data.len() - 32;
        let expected_checksum = &data[checksum_start..];
        let actual_checksum = Sha256::digest(&data[..checksum_start]);
        if actual_checksum.as_slice() != expected_checksum {
            return Err(EncryptionError::ChecksumMismatch);
        }

        // Extract header fields
        let salt = &data[6..38];
        let iterations = u32::from_le_bytes([data[38], data[39], data[40], data[41]]);
        let memory_kb = u32::from_le_bytes([data[42], data[43], data[44], data[45]]);
        let parallelism = u32::from_le_bytes([data[46], data[47], data[48], data[49]]);
        let nonce_bytes = &data[50..62];
        let ciphertext = &data[62..checksum_start];

        // Derive key with stored params
        let params = argon2::Params::new(memory_kb, iterations, parallelism, Some(KEY_LEN))
            .map_err(|e| EncryptionError::KeyDerivation(e.to_string()))?;
        let argon2 = Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
        let mut key = [0u8; KEY_LEN];
        argon2
            .hash_password_into(password.as_bytes(), salt, &mut key)
            .map_err(|e| EncryptionError::KeyDerivation(e.to_string()))?;

        // Decrypt
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| EncryptionError::Decrypt(e.to_string()))?;
        key.zeroize();

        let nonce = Nonce::from_slice(nonce_bytes);
        let plaintext = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|e| EncryptionError::Decrypt(e.to_string()))?;

        Ok(plaintext)
    }
}

impl Default for EncryptionService {
    fn default() -> Self {
        Self::new()
    }
}
