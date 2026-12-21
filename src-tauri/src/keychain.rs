//! The keychain of the operating system.

#[cfg(target_os = "android")]
pub use android::{SystemKeychain, plugin};
#[cfg(not(target_os = "android"))]
pub use desktop::{SystemKeychain, plugin};

#[cfg(not(target_os = "android"))]
mod desktop {
    use keyring::Entry;
    use musicplayer_core::{CredentialStore, Error, Result};
    use tauri::{
        AppHandle, Wry,
        plugin::{Builder, TauriPlugin},
    };

    const SERVICE: &str = "Music Player";

    pub struct SystemKeychain;

    /// Only Android needs a plugin.
    pub fn plugin() -> TauriPlugin<Wry> {
        Builder::new("keychain").build()
    }

    impl SystemKeychain {
        pub fn of(_app: &AppHandle) -> Self {
            Self
        }
    }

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

/// Calls `KeychainPlugin.kt`, which uses the Android Keystore.
#[cfg(target_os = "android")]
mod android {
    use musicplayer_core::{CredentialStore, Error, Result};
    use serde::{Deserialize, Serialize};
    use tauri::{
        AppHandle, Manager, Wry,
        plugin::{Builder, PluginHandle, TauriPlugin, mobile::PluginInvokeError},
    };

    #[derive(Clone)]
    pub struct SystemKeychain {
        plugin: PluginHandle<Wry>,
    }

    #[derive(Serialize)]
    struct AccountArgs<'a> {
        account: &'a str,
    }

    #[derive(Serialize)]
    struct PasswordArgs<'a> {
        account: &'a str,
        password: &'a str,
    }

    #[derive(Deserialize)]
    struct LoadedPassword {
        password: Option<String>,
    }

    #[derive(Deserialize)]
    struct Done {}

    pub fn plugin() -> TauriPlugin<Wry> {
        Builder::new("keychain")
            .setup(|app, api| {
                let plugin = api.register_android_plugin("app.musicplayer", "KeychainPlugin")?;
                app.manage(SystemKeychain { plugin });
                Ok(())
            })
            .build()
    }

    impl SystemKeychain {
        pub fn of(app: &AppHandle) -> Self {
            app.state::<Self>().inner().clone()
        }
    }

    impl CredentialStore for SystemKeychain {
        fn load(&self, account: &str) -> Result<Option<String>> {
            self.plugin
                .run_mobile_plugin("load", AccountArgs { account })
                .map(|loaded: LoadedPassword| loaded.password)
                .map_err(keychain_error)
        }

        fn save(&self, account: &str, password: &str) -> Result<()> {
            self.plugin
                .run_mobile_plugin("save", PasswordArgs { account, password })
                .map(|Done {}| ())
                .map_err(keychain_error)
        }

        fn delete(&self, account: &str) -> Result<()> {
            self.plugin
                .run_mobile_plugin("delete", AccountArgs { account })
                .map(|Done {}| ())
                .map_err(keychain_error)
        }
    }

    fn keychain_error(cause: PluginInvokeError) -> Error {
        Error::Keychain(cause.into())
    }
}
