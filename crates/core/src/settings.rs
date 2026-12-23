use std::{
    fs, io,
    path::PathBuf,
    sync::{Mutex, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use url::Url;

use crate::{Error, Result};

/// Everything needed to reconnect, except the app password, which lives in the keychain,
/// and the choices made in the settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub server: Url,
    pub login_name: String,
    pub user_id: String,
    pub approved_certificate: Option<String>,
    pub music_folder: Option<String>,
    /// Settings files from before this choice existed scan on open, as the app did then.
    #[serde(default = "scans_on_open")]
    pub scan_on_open: bool,
    #[serde(default)]
    pub last_scan: Option<ScanTime>,
}

const fn scans_on_open() -> bool {
    true
}

/// When a scan finished, in milliseconds since 1970 as JavaScript counts them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ScanTime(u64);

impl ScanTime {
    pub fn now() -> Self {
        let since_1970 = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        Self(since_1970.as_millis().try_into().unwrap_or(u64::MAX))
    }
}

pub struct SettingsFile {
    path: PathBuf,
    changing: Mutex<()>,
}

impl SettingsFile {
    pub fn new(path: PathBuf) -> Self {
        Self { path, changing: Mutex::new(()) }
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

    /// One change at a time, so a change made during another one is not lost.
    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> Result<()> {
        let _one_change_at_a_time = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut settings = self.load()?.ok_or(Error::SignedOut)?;
        change(&mut settings);
        self.save(&settings)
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
