use std::path::PathBuf;

use plectra_core::{
    ExportSummary, LibraryContent, LibraryState, Lyrics, NextcloudSettings, Playlist,
    PlaylistEntry, Result, ScanProgress, ScanSummary, SignInPage, SyncReport,
};
use tauri::{AppHandle, State, ipc::Channel};

use crate::{
    accent::{self, Rgb},
    app_service::AppService,
    playback::{self, NowPlaying, Timeline},
};

#[tauri::command]
pub async fn library_state(app: AppHandle, service: State<'_, AppService>) -> Result<LibraryState> {
    service.get(&app).await?.state().await
}

#[tauri::command]
pub async fn start_sign_in(
    app: AppHandle,
    service: State<'_, AppService>,
    address: String,
    approved_certificate: Option<String>,
) -> Result<SignInPage> {
    service.get(&app).await?.start_sign_in(&address, approved_certificate).await
}

#[tauri::command]
pub async fn finish_sign_in(app: AppHandle, service: State<'_, AppService>) -> Result<()> {
    service.get(&app).await?.finish_sign_in().await
}

#[tauri::command]
pub async fn cancel_sign_in(app: AppHandle, service: State<'_, AppService>) -> Result<()> {
    service.get(&app).await?.cancel_sign_in().await;
    Ok(())
}

#[tauri::command]
pub async fn sign_out(app: AppHandle, service: State<'_, AppService>) -> Result<()> {
    service.get(&app).await?.sign_out().await
}

#[tauri::command]
pub async fn list_folders(
    app: AppHandle,
    service: State<'_, AppService>,
    path: String,
) -> Result<Vec<String>> {
    service.get(&app).await?.list_folders(&path).await
}

#[tauri::command]
pub async fn choose_folder(
    app: AppHandle,
    service: State<'_, AppService>,
    path: String,
) -> Result<()> {
    service.get(&app).await?.choose_folder(&path).await
}

#[tauri::command]
pub async fn nextcloud_settings(
    app: AppHandle,
    service: State<'_, AppService>,
) -> Result<NextcloudSettings> {
    service.get(&app).await?.nextcloud_settings()
}

#[tauri::command]
pub async fn set_scan_on_open(
    app: AppHandle,
    service: State<'_, AppService>,
    scan_on_open: bool,
) -> Result<()> {
    service.get(&app).await?.set_scan_on_open(scan_on_open)
}

#[tauri::command]
pub async fn library(app: AppHandle, service: State<'_, AppService>) -> Result<LibraryContent> {
    service.get(&app).await?.library()
}

#[tauri::command]
pub async fn lyrics(app: AppHandle, service: State<'_, AppService>, song: i64) -> Result<Lyrics> {
    service.get(&app).await?.lyrics(song).await
}

#[tauri::command]
pub async fn prepare_song(app: AppHandle, service: State<'_, AppService>, song: i64) -> Result<()> {
    service.get(&app).await?.prepare_song(song).await
}

#[tauri::command]
pub async fn prepare_album_starts(app: AppHandle, service: State<'_, AppService>) -> Result<()> {
    service.get(&app).await?.prepare_album_starts().await
}

#[tauri::command]
pub async fn scan(
    app: AppHandle,
    service: State<'_, AppService>,
    on_progress: Channel<ScanProgress>,
) -> Result<ScanSummary> {
    let report = |progress| {
        // Sending fails only when the window is already closed; then nobody is watching.
        let _ = on_progress.send(progress);
    };
    service.get(&app).await?.scan(report).await
}

#[tauri::command]
pub async fn playlists(app: AppHandle, service: State<'_, AppService>) -> Result<Vec<Playlist>> {
    service.get(&app).await?.playlists()
}

#[tauri::command]
pub async fn sync_playlists(app: AppHandle, service: State<'_, AppService>) -> Result<SyncReport> {
    service.get(&app).await?.sync_playlists().await
}

#[tauri::command]
pub async fn create_playlist(
    app: AppHandle,
    service: State<'_, AppService>,
    name: String,
    songs: Vec<i64>,
) -> Result<Playlist> {
    service.get(&app).await?.create_playlist(&name, &songs)
}

#[tauri::command]
pub async fn add_to_playlist(
    app: AppHandle,
    service: State<'_, AppService>,
    file: String,
    songs: Vec<i64>,
) -> Result<Playlist> {
    service.get(&app).await?.add_to_playlist(&file, &songs)
}

#[tauri::command]
pub async fn save_playlist(
    app: AppHandle,
    service: State<'_, AppService>,
    file: String,
    version: String,
    entries: Vec<PlaylistEntry>,
) -> Result<Playlist> {
    service.get(&app).await?.save_playlist(&file, &version, &entries)
}

#[tauri::command]
pub async fn rename_playlist(
    app: AppHandle,
    service: State<'_, AppService>,
    file: String,
    name: String,
) -> Result<Playlist> {
    service.get(&app).await?.rename_playlist(&file, &name).await
}

#[tauri::command]
pub async fn delete_playlist(
    app: AppHandle,
    service: State<'_, AppService>,
    file: String,
    version: String,
) -> Result<()> {
    service.get(&app).await?.delete_playlist(&file, &version).await
}

#[tauri::command]
pub async fn import_playlist(
    app: AppHandle,
    service: State<'_, AppService>,
    file_name: String,
    content: Vec<u8>,
) -> Result<Playlist> {
    service.get(&app).await?.import_playlist(&file_name, &content)
}

/// Phones only let apps write files through the system, which the export cannot do yet.
#[tauri::command]
pub fn can_export() -> bool {
    cfg!(desktop)
}

#[tauri::command]
pub async fn export_playlist(
    app: AppHandle,
    service: State<'_, AppService>,
    file: String,
    target: PathBuf,
) -> Result<ExportSummary> {
    service.get(&app).await?.export_playlist(&file, &target)
}

#[tauri::command]
pub async fn start_background_playback(app: AppHandle) -> Result<()> {
    playback::start(&app)
}

#[tauri::command]
pub async fn stop_background_playback(app: AppHandle) -> Result<()> {
    playback::stop(&app)
}

#[tauri::command]
pub async fn show_now_playing(app: AppHandle, song: NowPlaying) -> Result<()> {
    playback::show_now_playing(&app, song)
}

#[tauri::command]
pub async fn clear_now_playing(app: AppHandle) -> Result<()> {
    playback::clear_now_playing(&app)
}

#[tauri::command]
pub async fn show_timeline(app: AppHandle, timeline: Timeline) -> Result<()> {
    playback::show_timeline(&app, timeline)
}

#[tauri::command]
pub async fn follow_media_buttons(app: AppHandle, buttons: Channel) -> Result<()> {
    playback::follow_buttons(&app, buttons)
}

/// Nothing if the system has no accent color, or does not tell it.
#[tauri::command]
pub async fn system_accent(app: AppHandle) -> Result<Option<Rgb>> {
    accent::system_accent(&app).await
}
