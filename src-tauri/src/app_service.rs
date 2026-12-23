use std::sync::Arc;

use plectra_core::{Error, LRCLIB_ADDRESS, MusicService, Result, Url};
use tauri::{AppHandle, Manager};
use tokio::sync::OnceCell;

use crate::keychain::SystemKeychain;

/// Opened on first use rather than at startup, so a failure reaches the user as a message with a
/// way to try again instead of a window that never appears.
#[derive(Default)]
pub struct AppService {
    service: OnceCell<MusicService>,
}

impl AppService {
    pub async fn get(&self, app: &AppHandle) -> Result<&MusicService> {
        self.service.get_or_try_init(|| open(app)).await
    }
}

async fn open(app: &AppHandle) -> Result<MusicService> {
    let folder = app.path().app_data_dir().map_err(|cause| Error::Storage(cause.into()))?;
    let lyrics_server =
        Url::parse(LRCLIB_ADDRESS).map_err(|cause| Error::Internal(cause.into()))?;
    MusicService::open(&folder, Arc::new(SystemKeychain::of(app)), &lyrics_server).await
}
