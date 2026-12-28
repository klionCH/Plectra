//! Everything the music player does that is independent of the platform it runs on.

mod albums;
mod covers;
mod database;
mod error;
mod export;
mod file_cache;
mod hiby;
mod lyrics;
mod lyrics_lookup;
mod m3u;
mod nextcloud;
mod playlist_sync;
mod playlists;
mod scanner;
mod service;
mod settings;
mod song;
mod song_paths;
mod song_starts;
mod songs;
mod stream;
mod tags;

pub use error::{Error, ErrorKind, Result};
pub use export::ExportSummary;
pub use lyrics::{Lyrics, TimedLine};
pub use lyrics_lookup::LRCLIB_ADDRESS;
pub use m3u::PlaylistEntry;
pub use playlist_sync::{PlaylistConflict, SyncReport};
pub use playlists::{Playlist, PlaylistItem};
pub use scanner::{ScanProgress, ScanSummary};
pub use service::{CredentialStore, LibraryState, MusicService, NextcloudSettings, SignInPage};
pub use settings::ScanTime;
pub use song::{Album, LibraryContent, Song};
pub use url::Url;
