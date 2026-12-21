mod app_service;
mod commands;
mod keychain;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(app_service::AppService::default())
        .invoke_handler(tauri::generate_handler![
            commands::library_state,
            commands::start_sign_in,
            commands::finish_sign_in,
            commands::cancel_sign_in,
            commands::sign_out,
            commands::list_folders,
            commands::choose_folder,
            commands::library,
            commands::prepare_song,
            commands::scan,
            commands::playlists,
            commands::sync_playlists,
            commands::create_playlist,
            commands::add_to_playlist,
            commands::save_playlist,
            commands::rename_playlist,
            commands::delete_playlist,
            commands::import_playlist,
        ])
        .run(tauri::generate_context!())
        .expect("the app window could not be started");
}
