use std::collections::HashMap;

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::{
    Error, Result,
    albums::StoredSong,
    database::{Database, StoredPlaylist},
    m3u::{self, PlaylistEntry},
    song_paths::{SongPaths, relative_path},
};

/// On Nextcloud, at the top of the user's files.
pub const FOLDER: &str = "Playlists";
const EXTENSIONS: [&str; 2] = ["m3u8", "m3u"];
/// Not allowed on Windows or on the memory cards that playlists are exported to.
const FORBIDDEN_CHARACTERS: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
/// File names may have 255 bytes. This leaves room for the extension and a number.
const MAX_NAME_BYTES: usize = 200;

/// `version` changes with every change to the entries, wherever it was made.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub file: String,
    pub name: String,
    pub version: String,
    pub entries: Vec<PlaylistItem>,
    /// False while changes are waiting to be uploaded to Nextcloud.
    pub is_uploaded: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistItem {
    #[serde(flatten)]
    pub entry: PlaylistEntry,
    /// Empty if the song is not in the library.
    pub song_id: Option<i64>,
}

/// Changes the playlists on this device. [`crate::playlist_sync`] brings them to Nextcloud.
#[derive(Clone, Copy)]
pub struct Playlists<'a> {
    database: &'a Database,
}

impl<'a> Playlists<'a> {
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }

    pub fn all(&self) -> Result<Vec<Playlist>> {
        let songs = self.database.songs()?;
        let paths = SongPaths::new(&songs);
        let stored = self.database.playlists()?.into_iter();
        let mut playlists: Vec<Playlist> = stored.map(|stored| read(stored, &paths)).collect();
        playlists.sort_by_cached_key(|list| (list.name.to_lowercase(), list.file.clone()));
        Ok(playlists)
    }

    pub fn create(&self, name: &str, songs: &[i64]) -> Result<Playlist> {
        let name = checked_name(name)?;
        self.ensure_name_is_free(name, None)?;
        self.create_file(name, &self.entries_for(songs)?)
    }

    pub fn add(&self, file: &str, songs: &[i64]) -> Result<Playlist> {
        let added = self.entries_for(songs)?;
        let playlist = self.stored(file)?;
        let mut entries = m3u::parse(&playlist.content);
        entries.extend(added);
        self.replace(&playlist, &entries)
    }

    /// `version` is what the change is based on. Newer entries are never replaced.
    pub fn save(&self, file: &str, version: &str, entries: &[PlaylistEntry]) -> Result<Playlist> {
        self.replace(&self.stored_version(file, version)?, entries)
    }

    /// Adds a playlist file from this device. Its songs are looked up in the library, because
    /// their paths only made sense where the file was made.
    pub fn import(&self, file_name: &str, content: &[u8]) -> Result<Playlist> {
        let mut entries = m3u::parse(content);
        if entries.is_empty() {
            return Err(Error::NoSongsInFile);
        }
        let songs = self.database.songs()?;
        let paths = SongPaths::new(&songs);
        for entry in &mut entries {
            let song = paths.at(FOLDER, &entry.location).or_else(|| paths.like(&entry.location));
            if let Some(song) = song {
                let known = entry_for(song);
                entry.location = known.location;
                entry.label = entry.label.take().or(known.label);
                entry.seconds = entry.seconds.or(known.seconds);
            }
        }
        let is_taken = |name: &str| self.is_name_taken(name, None);
        self.create_file(&free_name(&name_from_file(file_name), is_taken)?, &entries)
    }

    pub fn stored(&self, file: &str) -> Result<StoredPlaylist> {
        let playlist = self.database.playlist(file)?;
        playlist.ok_or_else(|| Error::PlaylistGone { name: name_of(file).to_owned() })
    }

    pub fn stored_version(&self, file: &str, version: &str) -> Result<StoredPlaylist> {
        let playlist = self.stored(file)?;
        let is_current = version_of(&playlist.content) == version;
        if is_current { Ok(playlist) } else { Err(Error::PlaylistChanged) }
    }

    /// Returns the file name that belongs to a new name.
    pub fn renamed_file(&self, file: &str, name: &str) -> Result<String> {
        let name = checked_name(name)?;
        self.ensure_name_is_free(name, Some(file))?;
        let extension = file.rsplit('.').next().unwrap_or(EXTENSIONS[0]);
        Ok(format!("{name}.{extension}"))
    }

    pub fn find(&self, file: &str) -> Result<Playlist> {
        Ok(read(self.stored(file)?, &SongPaths::new(&self.database.songs()?)))
    }

    pub fn is_name_taken(&self, name: &str, except: Option<&str>) -> Result<bool> {
        let playlists = self.database.playlists()?;
        Ok(playlists.iter().any(|playlist| {
            is_called(&playlist.file, name) && Some(playlist.file.as_str()) != except
        }))
    }

    fn ensure_name_is_free(&self, name: &str, except: Option<&str>) -> Result<()> {
        if self.is_name_taken(name, except)? {
            return Err(Error::PlaylistExists { name: name.to_owned() });
        }
        Ok(())
    }

    fn create_file(&self, name: &str, entries: &[PlaylistEntry]) -> Result<Playlist> {
        let file = new_file(name);
        self.database.add_playlist(&file, m3u::write(entries).as_bytes())?;
        self.find(&file)
    }

    fn replace(&self, playlist: &StoredPlaylist, entries: &[PlaylistEntry]) -> Result<Playlist> {
        let StoredPlaylist { file, content, .. } = playlist;
        if !self.database.change_playlist(file, content, m3u::write(entries).as_bytes())? {
            return Err(Error::PlaylistChanged);
        }
        self.find(file)
    }

    fn entries_for(&self, ids: &[i64]) -> Result<Vec<PlaylistEntry>> {
        let songs = self.database.songs()?;
        let by_id: HashMap<i64, &StoredSong> = songs.iter().map(|song| (song.id, song)).collect();
        ids.iter()
            .map(|id| by_id.get(id).map(|song| entry_for(song)).ok_or(Error::SongGone))
            .collect()
    }
}

/// Returns the name itself or, if it is taken, the name with the next free number.
pub fn free_name(name: &str, is_taken: impl Fn(&str) -> Result<bool>) -> Result<String> {
    let mut candidate = name.to_owned();
    let mut number = 1;
    while is_taken(&candidate)? {
        number += 1;
        candidate = format!("{name} {number}");
    }
    Ok(candidate)
}

/// Changes exactly when the content does.
fn version_of(content: &[u8]) -> String {
    Sha256::digest(content).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn read(playlist: StoredPlaylist, paths: &SongPaths) -> Playlist {
    let entries = m3u::parse(&playlist.content)
        .into_iter()
        .map(|entry| PlaylistItem {
            song_id: paths.at(FOLDER, &entry.location).map(|song| song.id),
            entry,
        })
        .collect();
    Playlist {
        name: name_of(&playlist.file).to_owned(),
        version: version_of(&playlist.content),
        is_uploaded: !playlist.is_changed,
        file: playlist.file,
        entries,
    }
}

fn entry_for(song: &StoredSong) -> PlaylistEntry {
    let label = match &song.tags.artist {
        Some(artist) => format!("{artist} - {}", song.title),
        None => song.title.clone(),
    };
    PlaylistEntry {
        location: relative_path(FOLDER, &song.path),
        label: Some(label),
        seconds: song.tags.seconds,
        comments: Vec::new(),
    }
}

pub fn new_file(name: &str) -> String {
    format!("{name}.{}", EXTENSIONS[0])
}

pub fn is_playlist(file: &str) -> bool {
    file.rsplit_once('.').is_some_and(|(name, extension)| {
        !name.is_empty() && EXTENSIONS.contains(&extension.to_lowercase().as_str())
    })
}

pub fn name_of(file: &str) -> &str {
    file.rsplit_once('.').map_or(file, |(name, _)| name)
}

pub fn is_called(file: &str, name: &str) -> bool {
    name_of(file).to_lowercase() == name.to_lowercase()
}

fn checked_name(name: &str) -> Result<&str> {
    let name = name.trim();
    let is_valid = !name.is_empty()
        && name.len() <= MAX_NAME_BYTES
        && !name.starts_with('.')
        && !name.ends_with('.')
        && !name.contains(FORBIDDEN_CHARACTERS)
        && !name.contains(char::is_control);
    if is_valid { Ok(name) } else { Err(Error::InvalidPlaylistName) }
}

/// Unlike a typed name, the name of an existing file is adjusted instead of refused.
fn name_from_file(file_name: &str) -> String {
    let is_forbidden = |c: char| FORBIDDEN_CHARACTERS.contains(&c) || c.is_control();
    let name = name_of(file_name).replace(is_forbidden, "_");
    let name = name.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if name.is_empty() {
        return "Playlist".to_owned();
    }
    name[..name.floor_char_boundary(MAX_NAME_BYTES)].trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spaces_around_a_name_are_removed() {
        assert_eq!(checked_name(" Größe 100% #1 🎵 ").unwrap(), "Größe 100% #1 🎵");
    }

    #[test]
    fn name_with_a_slash_is_refused() {
        assert!(matches!(checked_name("../AC/DC"), Err(Error::InvalidPlaylistName)));
    }

    #[test]
    fn blank_name_is_refused() {
        assert!(matches!(checked_name("  "), Err(Error::InvalidPlaylistName)));
    }

    #[test]
    fn forbidden_characters_in_a_file_name_are_replaced() {
        assert_eq!(name_from_file("What? No: yes..m3u"), "What_ No_ yes");
    }

    #[test]
    fn long_file_name_is_cut_between_characters() {
        assert_eq!(name_from_file(&"ä€".repeat(100)).len(), 200);
    }
}
