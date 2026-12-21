use musicplayer_core::{
    LibraryContent, LibraryState, Result, ScanProgress, ScanSummary, SignInPage,
};
use tauri::{AppHandle, State, ipc::Channel};

use crate::app_service::AppService;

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
pub async fn library(app: AppHandle, service: State<'_, AppService>) -> Result<LibraryContent> {
    service.get(&app).await?.library()
}

#[tauri::command]
pub async fn prepare_song(app: AppHandle, service: State<'_, AppService>, song: i64) -> Result<()> {
    service.get(&app).await?.prepare_song(song).await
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
