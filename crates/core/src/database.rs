use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::{Mutex, MutexGuard},
};

use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::{Result, albums::StoredSong, tags::Tags};

/// Raise this whenever the tables change. The library is then rebuilt by the next scan.
const SCHEMA_VERSION: u32 = 6;

const CREATE_TABLES: &str = "
    DROP TABLE IF EXISTS songs;
    DROP TABLE IF EXISTS folders;
    DROP TABLE IF EXISTS covers;
    CREATE TABLE songs (
        id INTEGER PRIMARY KEY,
        path TEXT NOT NULL UNIQUE,
        etag TEXT NOT NULL,
        size INTEGER NOT NULL,
        title TEXT NOT NULL,
        artist TEXT,
        album TEXT,
        album_artist TEXT,
        disc INTEGER,
        track INTEGER,
        seconds INTEGER,
        lyrics TEXT,
        online_lyrics TEXT,
        lyrics_lookup_version INTEGER
    );
    CREATE TABLE folders (path TEXT PRIMARY KEY, etag TEXT NOT NULL);
    CREATE TABLE covers (
        folder TEXT PRIMARY KEY,
        path TEXT NOT NULL,
        etag TEXT NOT NULL,
        size INTEGER NOT NULL
    );
";

/// Never dropped, unlike the library: it can hold changes that are not on Nextcloud yet.
const CREATE_PLAYLISTS: &str = "
    CREATE TABLE IF NOT EXISTS playlist_files (
        file TEXT PRIMARY KEY,
        etag TEXT,
        content BLOB NOT NULL,
        is_changed INTEGER NOT NULL
    );
";

/// The library as it was at the last scan, which can always be rebuilt, and the playlists.
pub struct Database {
    connection: Mutex<Connection>,
}

/// A file on Nextcloud, as it was at the last scan.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredFile {
    pub path: String,
    pub etag: String,
    pub size: u64,
}

pub struct StoredPlaylist {
    pub file: String,
    /// The version on Nextcloud that `content` is based on. Empty if it was never uploaded.
    pub etag: Option<String>,
    pub content: Vec<u8>,
    /// True if `content` still has to be uploaded.
    pub is_changed: bool,
}

/// The lyrics of a song, and what is needed to look them up.
pub struct StoredLyrics {
    pub title: String,
    pub artist: Option<String>,
    pub seconds: Option<u32>,
    /// From the song's tags. They win over lyrics found online.
    pub embedded: Option<String>,
    pub online: OnlineLyrics,
}

pub enum OnlineLyrics {
    NotLookedUp,
    NotFound,
    Found(String),
}

pub struct ScannedSong {
    pub file: StoredFile,
    pub title: String,
    pub tags: Tags,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        let connection = Connection::open(path)?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        let version: u32 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version != SCHEMA_VERSION {
            connection.execute_batch(CREATE_TABLES)?;
            connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        }
        connection.execute_batch(CREATE_PLAYLISTS)?;
        Ok(Self { connection: Mutex::new(connection) })
    }

    pub fn songs(&self) -> Result<Vec<StoredSong>> {
        let connection = self.connection();
        let mut statement = connection.prepare(
            "SELECT id, path, title, artist, album, album_artist, disc, track, seconds FROM songs",
        )?;
        let songs = statement.query_map([], |row| {
            Ok(StoredSong {
                id: row.get(0)?,
                path: row.get(1)?,
                title: row.get(2)?,
                tags: Tags {
                    title: None,
                    artist: row.get(3)?,
                    album: row.get(4)?,
                    album_artist: row.get(5)?,
                    disc: row.get(6)?,
                    track: row.get(7)?,
                    seconds: row.get(8)?,
                    lyrics: None,
                },
            })
        })?;
        Ok(songs.collect::<rusqlite::Result<_>>()?)
    }

    /// `None` if the song is not in the library. Lyrics looked up in another way than
    /// `lookup_version` count as not looked up.
    pub fn lyrics(&self, id: i64, lookup_version: u32) -> Result<Option<StoredLyrics>> {
        let connection = self.connection();
        let query = "SELECT title, artist, seconds, lyrics, online_lyrics, lyrics_lookup_version
                     FROM songs WHERE id = ?1";
        let lyrics = |row: &Row| {
            let is_looked_up = row.get::<_, Option<u32>>(5)? == Some(lookup_version);
            let online = match (is_looked_up, row.get::<_, Option<String>>(4)?) {
                (false, _) => OnlineLyrics::NotLookedUp,
                (true, None) => OnlineLyrics::NotFound,
                (true, Some(text)) => OnlineLyrics::Found(text),
            };
            Ok(StoredLyrics {
                title: row.get(0)?,
                artist: row.get(1)?,
                seconds: row.get(2)?,
                embedded: row.get(3)?,
                online,
            })
        };
        Ok(connection.query_row(query, [id], lyrics).optional()?)
    }

    /// `None` remembers that nothing was found, so the song is not looked up again.
    pub fn save_online_lyrics(
        &self,
        id: i64,
        lyrics: Option<&str>,
        lookup_version: u32,
    ) -> Result<()> {
        self.connection().execute(
            "UPDATE songs SET online_lyrics = ?2, lyrics_lookup_version = ?3 WHERE id = ?1",
            params![id, lyrics, lookup_version],
        )?;
        Ok(())
    }

    pub fn song_file(&self, id: i64) -> Result<Option<StoredFile>> {
        let connection = self.connection();
        let query = "SELECT path, etag, size FROM songs WHERE id = ?1";
        Ok(connection.query_row(query, [id], stored_file).optional()?)
    }

    pub fn folder_cover(&self, folder: &str) -> Result<Option<StoredFile>> {
        let connection = self.connection();
        let query = "SELECT path, etag, size FROM covers WHERE folder = ?1";
        Ok(connection.query_row(query, [folder], stored_file).optional()?)
    }

    /// Replaces the covers of the given folders. `None` means the folder has no cover.
    pub fn save_covers(&self, covers: &HashMap<String, Option<StoredFile>>) -> Result<()> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        for (folder, cover) in covers {
            transaction.execute("DELETE FROM covers WHERE folder = ?1", [folder])?;
            if let Some(StoredFile { path, etag, size }) = cover {
                transaction.execute(
                    "INSERT INTO covers (folder, path, etag, size) VALUES (?1, ?2, ?3, ?4)",
                    params![folder, path, etag, size],
                )?;
            }
        }
        Ok(transaction.commit()?)
    }

    pub fn song_etags(&self) -> Result<HashMap<String, String>> {
        self.etags("SELECT path, etag FROM songs")
    }

    pub fn folder_etags(&self) -> Result<HashMap<String, String>> {
        self.etags("SELECT path, etag FROM folders")
    }

    /// Keeps the id of a song that is already known, so a running song is not interrupted.
    pub fn save_song(&self, song: &ScannedSong) -> Result<()> {
        let ScannedSong { file, title, tags } = song;
        self.connection().execute(
            "INSERT INTO songs
                (path, etag, size, title, artist, album, album_artist, disc, track, seconds,
                 lyrics)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT (path) DO UPDATE SET etag = excluded.etag, size = excluded.size,
                title = excluded.title, artist = excluded.artist, album = excluded.album,
                album_artist = excluded.album_artist, disc = excluded.disc,
                track = excluded.track, seconds = excluded.seconds, lyrics = excluded.lyrics,
                online_lyrics = NULL, lyrics_lookup_version = NULL",
            params![
                file.path,
                file.etag,
                file.size,
                title,
                tags.artist,
                tags.album,
                tags.album_artist,
                tags.disc,
                tags.track,
                tags.seconds,
                tags.lyrics
            ],
        )?;
        Ok(())
    }

    pub fn delete_songs(&self, paths: &[String]) -> Result<()> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        for path in paths {
            transaction.execute("DELETE FROM songs WHERE path = ?1", [path])?;
        }
        Ok(transaction.commit()?)
    }

    pub fn save_folders(
        &self,
        etags: &HashMap<String, String>,
        gone: &HashSet<String>,
    ) -> Result<()> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        for path in gone {
            transaction.execute("DELETE FROM folders WHERE path = ?1", [path])?;
        }
        for (path, etag) in etags {
            transaction.execute(
                "INSERT OR REPLACE INTO folders (path, etag) VALUES (?1, ?2)",
                [path, etag],
            )?;
        }
        Ok(transaction.commit()?)
    }

    pub fn playlists(&self) -> Result<Vec<StoredPlaylist>> {
        let connection = self.connection();
        let mut statement =
            connection.prepare("SELECT file, etag, content, is_changed FROM playlist_files")?;
        let playlists = statement.query_map([], stored_playlist)?;
        Ok(playlists.collect::<rusqlite::Result<_>>()?)
    }

    pub fn playlist(&self, file: &str) -> Result<Option<StoredPlaylist>> {
        let connection = self.connection();
        let query = "SELECT file, etag, content, is_changed FROM playlist_files WHERE file = ?1";
        Ok(connection.query_row(query, [file], stored_playlist).optional()?)
    }

    /// Adds a playlist that is not on Nextcloud yet.
    pub fn add_playlist(&self, file: &str, content: &[u8]) -> Result<()> {
        self.connection().execute(
            "INSERT INTO playlist_files (file, etag, content, is_changed) VALUES (?1, NULL, ?2, 1)",
            params![file, content],
        )?;
        Ok(())
    }

    /// Replaces the content, unless it is no longer `previous`. Returns whether it was replaced.
    pub fn change_playlist(&self, file: &str, previous: &[u8], content: &[u8]) -> Result<bool> {
        let changed = self.connection().execute(
            "UPDATE playlist_files SET content = ?3, is_changed = 1
             WHERE file = ?1 AND content = ?2",
            params![file, previous, content],
        )?;
        Ok(changed > 0)
    }

    /// Takes over the version on Nextcloud, unless there are changes that were not uploaded.
    pub fn save_downloaded_playlist(&self, file: &str, etag: &str, content: &[u8]) -> Result<()> {
        self.connection().execute(
            "INSERT INTO playlist_files (file, etag, content, is_changed) VALUES (?1, ?2, ?3, 0)
             ON CONFLICT (file) DO UPDATE SET etag = excluded.etag, content = excluded.content
             WHERE is_changed = 0",
            params![file, etag, content],
        )?;
        Ok(())
    }

    /// Changes made during the upload still count as changed.
    pub fn mark_playlist_uploaded(&self, file: &str, etag: &str, uploaded: &[u8]) -> Result<()> {
        self.connection().execute(
            "UPDATE playlist_files SET etag = ?2, is_changed = (content <> ?3) WHERE file = ?1",
            params![file, etag, uploaded],
        )?;
        Ok(())
    }

    /// Moves the changed version to `copy` and puts the version on Nextcloud in its place.
    pub fn keep_both_playlists(
        &self,
        file: &str,
        copy: &str,
        etag: &str,
        content: &[u8],
    ) -> Result<()> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        transaction.execute(
            "UPDATE playlist_files SET file = ?2, etag = NULL, is_changed = 1 WHERE file = ?1",
            [file, copy],
        )?;
        transaction.execute(
            "INSERT INTO playlist_files (file, etag, content, is_changed) VALUES (?1, ?2, ?3, 0)",
            params![file, etag, content],
        )?;
        Ok(transaction.commit()?)
    }

    pub fn rename_playlist(&self, file: &str, renamed: &str) -> Result<()> {
        self.connection()
            .execute("UPDATE playlist_files SET file = ?2 WHERE file = ?1", [file, renamed])?;
        Ok(())
    }

    pub fn delete_playlist(&self, file: &str) -> Result<()> {
        self.connection().execute("DELETE FROM playlist_files WHERE file = ?1", [file])?;
        Ok(())
    }

    pub fn delete_unchanged_playlist(&self, file: &str) -> Result<()> {
        self.connection()
            .execute("DELETE FROM playlist_files WHERE file = ?1 AND is_changed = 0", [file])?;
        Ok(())
    }

    pub fn clear_library(&self) -> Result<()> {
        Ok(self
            .connection()
            .execute_batch("DELETE FROM songs; DELETE FROM folders; DELETE FROM covers;")?)
    }

    pub fn clear_playlists(&self) -> Result<()> {
        Ok(self.connection().execute_batch("DELETE FROM playlist_files;")?)
    }

    fn etags(&self, query: &str) -> Result<HashMap<String, String>> {
        let connection = self.connection();
        let mut statement = connection.prepare(query)?;
        let etags = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(etags.collect::<rusqlite::Result<_>>()?)
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        self.connection.lock().expect("database lock poisoned")
    }
}

fn stored_file(row: &Row) -> rusqlite::Result<StoredFile> {
    Ok(StoredFile { path: row.get(0)?, etag: row.get(1)?, size: row.get(2)? })
}

fn stored_playlist(row: &Row) -> rusqlite::Result<StoredPlaylist> {
    Ok(StoredPlaylist {
        file: row.get(0)?,
        etag: row.get(1)?,
        content: row.get(2)?,
        is_changed: row.get(3)?,
    })
}
