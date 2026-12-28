//! Keeps music playing while the app is not visible, and tells the system what plays.
//! Only Android needs help with that: other web views pass on the page's Media Session.

use serde::{Deserialize, Serialize};

#[cfg(target_os = "android")]
pub use android::{
    clear_now_playing, follow_buttons, plugin, show_now_playing, show_timeline, start, stop,
};
#[cfg(not(target_os = "android"))]
pub use desktop::{
    clear_now_playing, follow_buttons, plugin, show_now_playing, show_timeline, start, stop,
};

/// What the lock screen, the notification and the car show. `cover` is an address of the stream server.
#[derive(Deserialize, Serialize)]
pub struct NowPlaying {
    title: String,
    artist: String,
    album: String,
    seconds: f64,
    cover: String,
}

/// Where the song was when it last started, stopped or jumped. While it moves, the system moves it on.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Timeline {
    seconds: f64,
    is_moving: bool,
}

#[cfg(not(target_os = "android"))]
mod desktop {
    use plectra_core::Result;
    use tauri::{
        AppHandle, Wry,
        ipc::Channel,
        plugin::{Builder, TauriPlugin},
    };

    use super::{NowPlaying, Timeline};

    pub fn plugin() -> TauriPlugin<Wry> {
        Builder::new("playback").build()
    }

    pub fn start(_app: &AppHandle) -> Result<()> {
        Ok(())
    }

    pub fn stop(_app: &AppHandle) -> Result<()> {
        Ok(())
    }

    pub fn show_now_playing(_app: &AppHandle, _song: NowPlaying) -> Result<()> {
        Ok(())
    }

    pub fn clear_now_playing(_app: &AppHandle) -> Result<()> {
        Ok(())
    }

    pub fn show_timeline(_app: &AppHandle, _timeline: Timeline) -> Result<()> {
        Ok(())
    }

    pub fn follow_buttons(_app: &AppHandle, _buttons: Channel) -> Result<()> {
        Ok(())
    }
}

/// Calls `PlaybackPlugin.kt`.
#[cfg(target_os = "android")]
mod android {
    use plectra_core::{Error, Result};
    use serde::{Deserialize, Serialize};
    use tauri::{
        AppHandle, Manager, Wry,
        ipc::Channel,
        plugin::{Builder, PluginHandle, TauriPlugin},
    };

    use super::{NowPlaying, Timeline};

    struct Playback(PluginHandle<Wry>);

    #[derive(Deserialize)]
    struct Done {}

    /// Android sends each press of a button through the channel, straight to the page.
    #[derive(Serialize)]
    struct Buttons {
        buttons: Channel,
    }

    pub fn plugin() -> TauriPlugin<Wry> {
        Builder::new("playback")
            .setup(|app, api| {
                let plugin = api.register_android_plugin("app.plectra", "PlaybackPlugin")?;
                app.manage(Playback(plugin));
                Ok(())
            })
            .build()
    }

    pub fn start(app: &AppHandle) -> Result<()> {
        run(app, "start", ())
    }

    pub fn stop(app: &AppHandle) -> Result<()> {
        run(app, "stop", ())
    }

    pub fn show_now_playing(app: &AppHandle, song: NowPlaying) -> Result<()> {
        run(app, "showNowPlaying", song)
    }

    pub fn clear_now_playing(app: &AppHandle) -> Result<()> {
        run(app, "clearNowPlaying", ())
    }

    pub fn show_timeline(app: &AppHandle, timeline: Timeline) -> Result<()> {
        run(app, "showTimeline", timeline)
    }

    pub fn follow_buttons(app: &AppHandle, buttons: Channel) -> Result<()> {
        run(app, "followButtons", Buttons { buttons })
    }

    fn run(app: &AppHandle, command: &str, args: impl Serialize) -> Result<()> {
        app.state::<Playback>()
            .0
            .run_mobile_plugin(command, args)
            .map(|Done {}| ())
            .map_err(|cause| Error::Internal(cause.into()))
    }
}
