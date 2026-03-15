/// Tests for KeychainService.
/// These tests use the real OS keychain (or the mock keychain on Linux CI).
/// On Linux, the `keyring` crate uses a secret-service or mock backend.
/// Tests clean up after themselves to avoid polluting the keychain.
/// Tests are skipped automatically when the secret-service D-Bus daemon
/// is not available (common in headless CI environments).

#[cfg(test)]
mod keychain_tests {
    use devbox_lib::security::KeychainService;
    use uuid::Uuid;

    fn service() -> KeychainService {
        KeychainService::new()
    }

    fn unique_account() -> String {
        format!("devbox-test-{}", Uuid::new_v4())
    }

    /// Returns true if the keychain backend is available (DBus/secret-service running).
    fn keychain_available() -> bool {
        let svc = service();
        let probe = format!("devbox-probe-{}", Uuid::new_v4());
        // A successful store confirms the backend is reachable.
        let ok = svc.store_credential(&probe, "probe").is_ok();
        if ok { let _ = svc.delete_credential(&probe); }
        ok
    }

    #[test]
    fn store_and_retrieve_credential() {
        if !keychain_available() {
            eprintln!("SKIP: keychain backend unavailable (no D-Bus/secret-service)");
            return;
        }
        let svc = service();
        let account = unique_account();
        let secret = "super-secret-password-123";

        svc.store_credential(&account, secret)
            .expect("store credential");

        let retrieved = svc.get_credential(&account).expect("get credential");
        assert_eq!(retrieved, secret);

        let _ = svc.delete_credential(&account);
    }

    #[test]
    fn retrieve_nonexistent_credential_returns_not_found() {
        let svc = service();
        let account = unique_account();

        let result = svc.get_credential(&account);
        assert!(
            result.is_err(),
            "getting nonexistent credential must error"
        );
    }

    #[test]
    fn delete_credential_removes_it() {
        if !keychain_available() {
            eprintln!("SKIP: keychain backend unavailable (no D-Bus/secret-service)");
            return;
        }
        let svc = service();
        let account = unique_account();

        svc.store_credential(&account, "to-be-deleted").unwrap();
        svc.delete_credential(&account)
            .expect("delete credential");

        let result = svc.get_credential(&account);
        assert!(result.is_err(), "credential should be gone after deletion");
    }

    #[test]
    fn delete_nonexistent_credential_is_ok() {
        if !keychain_available() {
            eprintln!("SKIP: keychain backend unavailable (no D-Bus/secret-service)");
            return;
        }
        let svc = service();
        let account = unique_account();

        // Should not error when deleting a credential that doesn't exist
        let result = svc.delete_credential(&account);
        assert!(result.is_ok(), "deleting nonexistent credential must not error");
    }

    #[test]
    fn overwrite_credential_with_new_value() {
        if !keychain_available() {
            eprintln!("SKIP: keychain backend unavailable (no D-Bus/secret-service)");
            return;
        }
        let svc = service();
        let account = unique_account();

        svc.store_credential(&account, "first-password").unwrap();
        svc.store_credential(&account, "updated-password").unwrap();

        let retrieved = svc.get_credential(&account).unwrap();
        assert_eq!(retrieved, "updated-password");

        let _ = svc.delete_credential(&account);
    }

    #[test]
    fn store_and_retrieve_complex_secret() {
        if !keychain_available() {
            eprintln!("SKIP: keychain backend unavailable (no D-Bus/secret-service)");
            return;
        }
        let svc = service();
        let account = unique_account();
        // Complex value: JSON-encoded connection config
        let secret = r#"{"password":"p@$$w0rd!","ssl_cert":"-----BEGIN CERT-----\n..."}"#;

        svc.store_credential(&account, secret).unwrap();
        let retrieved = svc.get_credential(&account).unwrap();
        assert_eq!(retrieved, secret);

        let _ = svc.delete_credential(&account);
    }

    #[test]
    fn multiple_accounts_are_independent() {
        if !keychain_available() {
            eprintln!("SKIP: keychain backend unavailable (no D-Bus/secret-service)");
            return;
        }
        let svc = service();
        let account1 = unique_account();
        let account2 = unique_account();

        svc.store_credential(&account1, "secret-for-account-1").unwrap();
        svc.store_credential(&account2, "secret-for-account-2").unwrap();

        let r1 = svc.get_credential(&account1).unwrap();
        let r2 = svc.get_credential(&account2).unwrap();

        assert_eq!(r1, "secret-for-account-1");
        assert_eq!(r2, "secret-for-account-2");
        assert_ne!(r1, r2);

        let _ = svc.delete_credential(&account1);
        let _ = svc.delete_credential(&account2);
    }
}
