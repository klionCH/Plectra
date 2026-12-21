use std::{collections::HashMap, sync::Mutex};

use musicplayer_core::{CredentialStore, Result};

#[derive(Default)]
pub struct MemoryKeychain {
    passwords: Mutex<HashMap<String, String>>,
}

impl MemoryKeychain {
    pub fn is_empty(&self) -> bool {
        self.passwords.lock().unwrap().is_empty()
    }
}

impl CredentialStore for MemoryKeychain {
    fn load(&self, account: &str) -> Result<Option<String>> {
        Ok(self.passwords.lock().unwrap().get(account).cloned())
    }

    fn save(&self, account: &str, password: &str) -> Result<()> {
        self.passwords.lock().unwrap().insert(account.to_owned(), password.to_owned());
        Ok(())
    }

    fn delete(&self, account: &str) -> Result<()> {
        self.passwords.lock().unwrap().remove(account);
        Ok(())
    }
}
