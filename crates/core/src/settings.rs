use std::{fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};
use url::Url;

use crate::{Error, Result};

/// Everything needed to reconnect, except the app password, which lives in the keychain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub server: Url,
    pub login_name: String,
    pub user_id: String,
    pub approved_certificate: Option<String>,
    pub music_folder: Option<String>,
}

pub struct SettingsFile {
    path: PathBuf,
}

impl SettingsFile {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<Option<Settings>> {
        match fs::read(&self.path) {
            Ok(content) => serde_json::from_slice(&content).map(Some).map_err(storage_error),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(storage_error(error)),
        }
    }

    /// Writes to a second file first, so a crash never leaves half a file behind.
    pub fn save(&self, settings: &Settings) -> Result<()> {
        let content = serde_json::to_vec_pretty(settings).map_err(storage_error)?;
        let unfinished = self.path.with_extension("tmp");
        fs::write(&unfinished, content).map_err(storage_error)?;
        fs::rename(&unfinished, &self.path).map_err(storage_error)
    }

    pub fn delete(&self) -> Result<()> {
        match fs::remove_file(&self.path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(storage_error(error)),
            _ => Ok(()),
        }
    }
}

fn storage_error(cause: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Error {
    Error::Storage(cause.into())
}
