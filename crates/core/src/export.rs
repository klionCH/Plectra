//! Saves a playlist for the HiBy R1, whose memory card holds a copy of the music folder.

use std::{collections::HashMap, fs, path::Path};

use serde::Serialize;

use crate::{Error, Playlist, Result, albums::StoredSong, hiby};

/// `missing` counts the entries whose song is not in the library. They are left out.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ExportSummary {
    pub missing: usize,
}

pub fn export(
    playlist: &Playlist,
    songs: &[StoredSong],
    music_folder: &str,
    target: &Path,
) -> Result<ExportSummary> {
    let paths: HashMap<i64, &str> =
        songs.iter().map(|song| (song.id, song.path.as_str())).collect();
    let found: Vec<&str> =
        playlist.entries.iter().filter_map(|item| paths.get(&item.song_id?).copied()).collect();
    let content = hiby::playlist(found.iter().copied(), music_folder);
    fs::write(target, content).map_err(|cause| Error::ExportFailed(cause.into()))?;
    Ok(ExportSummary { missing: playlist.entries.len() - found.len() })
}
