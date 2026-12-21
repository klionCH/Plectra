//! Keeps music playing while the app is not visible. Only Android needs help with that.

#[cfg(target_os = "android")]
pub use android::{plugin, start, stop};
#[cfg(not(target_os = "android"))]
pub use desktop::{plugin, start, stop};

#[cfg(not(target_os = "android"))]
mod desktop {
    use musicplayer_core::Result;
    use tauri::{
        AppHandle, Wry,
        plugin::{Builder, TauriPlugin},
    };

    pub fn plugin() -> TauriPlugin<Wry> {
        Builder::new("playback").build()
    }

    pub fn start(_app: &AppHandle) -> Result<()> {
        Ok(())
    }

    pub fn stop(_app: &AppHandle) -> Result<()> {
        Ok(())
    }
}

/// Calls `PlaybackPlugin.kt`.
#[cfg(target_os = "android")]
mod android {
    use musicplayer_core::{Error, Result};
    use serde::Deserialize;
    use tauri::{
        AppHandle, Manager, Wry,
        plugin::{Builder, PluginHandle, TauriPlugin},
    };

    struct Playback(PluginHandle<Wry>);

    #[derive(Deserialize)]
    struct Done {}

    pub fn plugin() -> TauriPlugin<Wry> {
        Builder::new("playback")
            .setup(|app, api| {
                let plugin = api.register_android_plugin("app.musicplayer", "PlaybackPlugin")?;
                app.manage(Playback(plugin));
                Ok(())
            })
            .build()
    }

    pub fn start(app: &AppHandle) -> Result<()> {
        run(app, "start")
    }

    pub fn stop(app: &AppHandle) -> Result<()> {
        run(app, "stop")
    }

    fn run(app: &AppHandle, command: &str) -> Result<()> {
        app.state::<Playback>()
            .0
            .run_mobile_plugin(command, ())
            .map(|Done {}| ())
            .map_err(|cause| Error::Internal(cause.into()))
    }
}
