/// Tests for encryption module (EncryptionService).
/// Tests the .devbox file format: encrypt_export / decrypt_export round-trips.

#[cfg(test)]
mod encryption_service_tests {
    use devbox_lib::security::encryption::EncryptionService;

    fn service() -> EncryptionService {
        EncryptionService::new()
    }

    #[test]
    fn encrypt_decrypt_round_trip() {
        let svc = service();
        let plaintext = b"Hello, DevBox secret data!";
        let password = "correct horse battery staple";

        let encrypted = svc
            .encrypt_export(plaintext, password)
            .expect("encrypt should succeed");

        let decrypted = svc
            .decrypt_export(&encrypted, password)
            .expect("decrypt should succeed");

        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn encrypt_produces_different_ciphertexts_each_time() {
        let svc = service();
        let plaintext = b"same plaintext";
        let password = "password";

        let ct1 = svc.encrypt_export(plaintext, password).unwrap();
        let ct2 = svc.encrypt_export(plaintext, password).unwrap();

        // Different random nonce/salt → different ciphertexts
        assert_ne!(ct1, ct2);
    }

    #[test]
    fn decrypt_with_wrong_password_fails() {
        let svc = service();
        let plaintext = b"sensitive data";

        let encrypted = svc.encrypt_export(plaintext, "correct").unwrap();
        let result = svc.decrypt_export(&encrypted, "wrong");

        assert!(result.is_err(), "wrong password must fail decryption");
    }

    #[test]
    fn decrypt_tampered_checksum_fails() {
        let svc = service();
        let plaintext = b"important secret";
        let password = "test";

        let mut encrypted = svc.encrypt_export(plaintext, password).unwrap();

        // Corrupt the SHA-256 checksum at the end
        let len = encrypted.len();
        encrypted[len - 1] ^= 0xff;

        let result = svc.decrypt_export(&encrypted, password);
        assert!(result.is_err(), "tampered checksum must fail");
    }

    #[test]
    fn decrypt_tampered_ciphertext_fails() {
        let svc = service();
        let plaintext = b"secret value";
        let password = "test";

        let mut encrypted = svc.encrypt_export(plaintext, password).unwrap();

        // Flip a byte in the ciphertext body (middle of the payload, past the header)
        // Header is: MAGIC(4) + VERSION(2) + SALT(32) + ITERS(4) + MEM(4) + PAR(4) + NONCE(12) = 62 bytes
        let middle = 62 + 5;
        if middle < encrypted.len() - 32 {
            encrypted[middle] ^= 0xff;
        }

        let result = svc.decrypt_export(&encrypted, password);
        assert!(result.is_err(), "tampered ciphertext must fail GCM authentication");
    }

    #[test]
    fn magic_bytes_are_present() {
        let svc = service();
        let encrypted = svc.encrypt_export(b"test", "password").unwrap();
        assert_eq!(&encrypted[0..4], b"DVBX", "Magic bytes must be DVBX");
    }

    #[test]
    fn format_version_is_1() {
        let svc = service();
        let encrypted = svc.encrypt_export(b"test", "password").unwrap();
        let version = u16::from_le_bytes([encrypted[4], encrypted[5]]);
        assert_eq!(version, 1);
    }

    #[test]
    fn encrypt_empty_plaintext() {
        let svc = service();
        let encrypted = svc.encrypt_export(b"", "password").unwrap();
        let decrypted = svc.decrypt_export(&encrypted, "password").unwrap();
        assert!(decrypted.is_empty());
    }

    #[test]
    fn encrypt_large_payload() {
        let svc = service();
        let plaintext = vec![0xABu8; 100 * 1024]; // 100 KB

        let encrypted = svc.encrypt_export(&plaintext, "password").unwrap();
        let decrypted = svc.decrypt_export(&encrypted, "password").unwrap();

        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn decrypt_too_short_data_fails() {
        let svc = service();
        let too_short = vec![0u8; 50]; // less than minimum 110 bytes
        let result = svc.decrypt_export(&too_short, "any");
        assert!(result.is_err(), "too-short data must be rejected");
    }

    #[test]
    fn decrypt_invalid_magic_fails() {
        let svc = service();
        let mut encrypted = svc.encrypt_export(b"test", "password").unwrap();
        // Corrupt magic bytes
        encrypted[0] = 0x00;
        let result = svc.decrypt_export(&encrypted, "password");
        assert!(result.is_err(), "invalid magic must be rejected");
    }
}

#[cfg(test)]
mod import_export_json_tests {
    use devbox_lib::security::encryption::EncryptionService;

    /// Simulate the export→import round-trip as used by ImportExportService:
    /// serialize to JSON → encrypt → decrypt → deserialize.
    #[test]
    fn json_export_encrypt_decrypt_import() {
        let svc = EncryptionService::new();
        let export_json = r#"{"version":"1.0","projects":[]}"#;
        let password = "export-password-123";

        let encrypted = svc
            .encrypt_export(export_json.as_bytes(), password)
            .unwrap();

        let decrypted = svc.decrypt_export(&encrypted, password).unwrap();
        let back_to_str = String::from_utf8(decrypted).unwrap();

        assert_eq!(back_to_str, export_json);
    }
}
