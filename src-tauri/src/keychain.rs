use musicplayer_core::{CredentialStore, Error, Result};

/// The keychain of the operating system.
pub struct SystemKeychain;

#[cfg(not(target_os = "android"))]
mod system {
    use super::*;
    use keyring::Entry;

    const SERVICE: &str = "Music Player";

    impl CredentialStore for SystemKeychain {
        fn load(&self, account: &str) -> Result<Option<String>> {
            match entry(account)?.get_password() {
                Ok(password) => Ok(Some(password)),
                Err(keyring::Error::NoEntry) => Ok(None),
                Err(error) => Err(keychain_error(error)),
            }
        }

        fn save(&self, account: &str, password: &str) -> Result<()> {
            entry(account)?.set_password(password).map_err(keychain_error)
        }

        fn delete(&self, account: &str) -> Result<()> {
            match entry(account)?.delete_credential() {
                Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
                Err(error) => Err(keychain_error(error)),
            }
        }
    }

    fn entry(account: &str) -> Result<Entry> {
        Entry::new(SERVICE, account).map_err(keychain_error)
    }

    fn keychain_error(cause: keyring::Error) -> Error {
        Error::Keychain(cause.into())
    }
}

/// Android needs its own keystore, which belongs to the mobile milestone.
#[cfg(target_os = "android")]
impl CredentialStore for SystemKeychain {
    fn load(&self, _account: &str) -> Result<Option<String>> {
        Ok(None)
    }

    fn save(&self, _account: &str, _password: &str) -> Result<()> {
        Err(Error::Keychain("no keychain on Android yet".into()))
    }

    fn delete(&self, _account: &str) -> Result<()> {
        Ok(())
    }
}
