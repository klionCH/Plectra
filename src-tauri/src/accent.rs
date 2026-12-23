//! The accent color the user chose for the whole system. Not every system has one.

use serde::{Deserialize, Serialize};

#[cfg(target_os = "android")]
pub use android::{plugin, system_accent};
#[cfg(target_os = "macos")]
pub use macos::system_accent;
#[cfg(target_os = "ios")]
pub use none::system_accent;
#[cfg(target_os = "linux")]
pub use portal::system_accent;
#[cfg(target_os = "windows")]
pub use win::system_accent;

/// An sRGB color, each part from 0 to 255.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rgb {
    red: u8,
    green: u8,
    blue: u8,
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
impl Rgb {
    /// Parts run from 0 to 1. Anything outside that range is not a color.
    pub fn from_fractions(red: f64, green: f64, blue: f64) -> Option<Self> {
        Some(Self { red: to_byte(red)?, green: to_byte(green)?, blue: to_byte(blue)? })
    }
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
fn to_byte(fraction: f64) -> Option<u8> {
    (0.0..=1.0).contains(&fraction).then(|| (fraction * f64::from(u8::MAX)).round() as u8)
}

/// Only Android needs a plugin; elsewhere the shell asks the system itself.
#[cfg(not(target_os = "android"))]
pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("accent").build()
}

/// Asks the desktop portal, which KDE Plasma 6 and GNOME 47 answer. Other desktops have no accent.
#[cfg(target_os = "linux")]
mod portal {
    use std::time::Duration;

    use plectra_core::{Error, Result};
    use tauri::AppHandle;
    use zbus::{Connection, zvariant::OwnedValue};

    use super::Rgb;

    const ANSWER_TIMEOUT: Duration = Duration::from_secs(2);
    /// Errors that only mean the desktop does not tell its accent color.
    const NOT_OFFERED: [&str; 3] = [
        "org.freedesktop.portal.Error.NotFound",
        "org.freedesktop.DBus.Error.ServiceUnknown",
        "org.freedesktop.DBus.Error.UnknownMethod",
    ];

    pub async fn system_accent(_app: &AppHandle) -> Result<Option<Rgb>> {
        tokio::time::timeout(ANSWER_TIMEOUT, read_accent())
            .await
            .map_err(|cause| Error::Internal(cause.into()))?
    }

    async fn read_accent() -> Result<Option<Rgb>> {
        let connection = Connection::session().await.map_err(internal)?;
        let reply = connection
            .call_method(
                Some("org.freedesktop.portal.Desktop"),
                "/org/freedesktop/portal/desktop",
                Some("org.freedesktop.portal.Settings"),
                "ReadOne",
                &("org.freedesktop.appearance", "accent-color"),
            )
            .await;
        match reply {
            Ok(message) => {
                let value: OwnedValue = message.body().deserialize().map_err(internal)?;
                let (red, green, blue) = <(f64, f64, f64)>::try_from(value).map_err(internal)?;
                Ok(Rgb::from_fractions(red, green, blue))
            }
            Err(zbus::Error::MethodError(name, _, _)) if NOT_OFFERED.contains(&name.as_str()) => {
                Ok(None)
            }
            Err(cause) => Err(internal(cause)),
        }
    }

    fn internal(cause: impl std::error::Error + Send + Sync + 'static) -> Error {
        Error::Internal(cause.into())
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use objc2_app_kit::{NSColor, NSColorSpace};
    use plectra_core::Result;
    use tauri::AppHandle;

    use super::Rgb;

    pub async fn system_accent(_app: &AppHandle) -> Result<Option<Rgb>> {
        let accent =
            NSColor::controlAccentColor().colorUsingColorSpace(&NSColorSpace::sRGBColorSpace());
        Ok(accent.and_then(|color| {
            Rgb::from_fractions(color.redComponent(), color.greenComponent(), color.blueComponent())
        }))
    }
}

#[cfg(target_os = "windows")]
mod win {
    use plectra_core::{Error, Result};
    use tauri::AppHandle;
    use windows::UI::ViewManagement::{UIColorType, UISettings};

    use super::Rgb;

    pub async fn system_accent(_app: &AppHandle) -> Result<Option<Rgb>> {
        let color = UISettings::new()
            .and_then(|settings| settings.GetColorValue(UIColorType::Accent))
            .map_err(|cause| Error::Internal(cause.into()))?;
        Ok(Some(Rgb { red: color.R, green: color.G, blue: color.B }))
    }
}

/// iOS lets apps choose their own accent color, but does not tell them one of the user's.
#[cfg(target_os = "ios")]
mod none {
    use plectra_core::Result;
    use tauri::AppHandle;

    use super::Rgb;

    pub async fn system_accent(_app: &AppHandle) -> Result<Option<Rgb>> {
        Ok(None)
    }
}

/// Calls `AccentPlugin.kt`, which reads the colors Android 12 and later take from the wallpaper.
#[cfg(target_os = "android")]
mod android {
    use plectra_core::{Error, Result};
    use serde::Deserialize;
    use tauri::{
        AppHandle, Manager, Wry,
        plugin::{Builder, PluginHandle, TauriPlugin},
    };

    use super::Rgb;

    struct Accent(PluginHandle<Wry>);

    #[derive(Deserialize)]
    struct Reply {
        color: Option<Rgb>,
    }

    pub fn plugin() -> TauriPlugin<Wry> {
        Builder::new("accent")
            .setup(|app, api| {
                let plugin = api.register_android_plugin("app.plectra", "AccentPlugin")?;
                app.manage(Accent(plugin));
                Ok(())
            })
            .build()
    }

    pub async fn system_accent(app: &AppHandle) -> Result<Option<Rgb>> {
        app.state::<Accent>()
            .0
            .run_mobile_plugin("accent", ())
            .map(|reply: Reply| reply.color)
            .map_err(|cause| Error::Internal(cause.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractions_become_bytes() {
        let color = Rgb::from_fractions(1.0, 0.5, 0.0);

        assert_eq!(color, Some(Rgb { red: 255, green: 128, blue: 0 }));
    }

    #[test]
    fn a_part_outside_the_range_is_no_color() {
        // The desktop portal sends this when the user has chosen no accent color.
        let color = Rgb::from_fractions(-1.0, 0.5, 0.0);

        assert_eq!(color, None);
    }
}
