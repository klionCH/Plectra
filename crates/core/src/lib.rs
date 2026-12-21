//! Everything the music player does that is independent of the platform it runs on.

mod albums;
mod covers;
mod database;
mod error;
mod file_cache;
mod nextcloud;
mod scanner;
mod service;
mod settings;
mod song;
mod songs;
mod stream;
mod tags;

pub use error::{Error, ErrorKind, Result};
pub use scanner::{ScanProgress, ScanSummary};
pub use service::{CredentialStore, LibraryState, MusicService, SignInPage};
pub use song::{Album, LibraryContent, Song};
