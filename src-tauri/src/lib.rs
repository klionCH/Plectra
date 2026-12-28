mod accent;
#[cfg(target_os = "android")]
mod android;
mod app_service;
mod commands;
mod keychain;
mod playback;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(keychain::plugin())
        .plugin(playback::plugin())
        .plugin(accent::plugin())
        .manage(app_service::AppService::default())
        .setup(|_app| {
            #[cfg(target_os = "android")]
            android::connect_certificate_checks()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::library_state,
            commands::start_sign_in,
            commands::finish_sign_in,
            commands::cancel_sign_in,
            commands::sign_out,
            commands::list_folders,
            commands::choose_folder,
            commands::system_accent,
            commands::nextcloud_settings,
            commands::set_scan_on_open,
            commands::library,
            commands::lyrics,
            commands::prepare_song,
            commands::prepare_album_starts,
            commands::scan,
            commands::start_background_playback,
            commands::stop_background_playback,
            commands::show_now_playing,
            commands::clear_now_playing,
            commands::show_timeline,
            commands::follow_media_buttons,
            commands::playlists,
            commands::sync_playlists,
            commands::create_playlist,
            commands::add_to_playlist,
            commands::save_playlist,
            commands::rename_playlist,
            commands::delete_playlist,
            commands::import_playlist,
            commands::can_export,
            commands::export_playlist,
        ])
        .run(tauri::generate_context!())
        .expect("the app window could not be started");
}
