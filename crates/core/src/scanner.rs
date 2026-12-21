use std::collections::{HashMap, HashSet};

use futures_util::{StreamExt, stream};
use serde::Serialize;
use tokio::{runtime::Handle, task};

use crate::{
    Error, Result,
    database::{Database, ScannedSong, StoredFile},
    nextcloud::{Entry, EntryKind, NextcloudClient, RemoteFile},
    tags::{self, Tags},
};

/// Low enough that a scan does not take the connection away from the song that is playing.
const PARALLEL_TAG_READS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ScanProgress {
    pub done: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct ScanSummary {
    pub updated: usize,
    pub removed: usize,
    /// Songs that couldn't be read this time. The next scan tries them again.
    pub skipped: usize,
}

pub struct Scanner<'a> {
    client: &'a NextcloudClient,
    database: &'a Database,
}

/// What the folders on Nextcloud look like now, compared with the last scan.
#[derive(Default)]
struct Discovery {
    folder_etags: HashMap<String, String>,
    unchanged_folders: HashSet<String>,
    songs: Vec<StoredFile>,
    covers: HashMap<String, Option<StoredFile>>,
}

impl<'a> Scanner<'a> {
    pub fn new(client: &'a NextcloudClient, database: &'a Database) -> Self {
        Self { client, database }
    }

    /// Songs are saved as they are read, so an interrupted scan continues where it stopped.
    /// Folders are marked as done only at the end, because their ETag covers everything inside.
    pub async fn scan(
        &self,
        root: &str,
        on_progress: impl Fn(ScanProgress),
    ) -> Result<ScanSummary> {
        let discovery = self.discover(root).await?;
        self.database.save_covers(&discovery.covers)?;
        let (updated, skipped) = self.update_songs(&discovery, on_progress).await?;
        let removed = self.remove_missing_songs(&discovery)?;
        if skipped == 0 {
            self.remember_folders(&discovery)?;
        }
        Ok(ScanSummary { updated, removed, skipped })
    }

    async fn discover(&self, root: &str) -> Result<Discovery> {
        let known = self.database.folder_etags()?;
        let is_unchanged = |folder: &Entry| known.get(&folder.path) == Some(&folder.etag);
        let mut discovery = Discovery::default();
        let mut waiting = vec![root.to_owned()];
        while let Some(path) = waiting.pop() {
            let listing = self.client.list_folder(&path).await?;
            if is_unchanged(&listing.folder) {
                discovery.unchanged_folders.insert(path);
                continue;
            }
            discovery.folder_etags.insert(path.clone(), listing.folder.etag);
            let mut cover = None;
            for entry in listing.children {
                match entry.kind {
                    EntryKind::Folder if is_unchanged(&entry) => {
                        discovery.unchanged_folders.insert(entry.path);
                    }
                    EntryKind::Folder => waiting.push(entry.path),
                    EntryKind::File { size } => {
                        let file = StoredFile { path: entry.path, etag: entry.etag, size };
                        if tags::is_audio_file(&file.path) {
                            discovery.songs.push(file);
                        } else if tags::is_cover_image(&file.path) {
                            cover.get_or_insert(file);
                        }
                    }
                }
            }
            discovery.covers.insert(path, cover);
        }
        Ok(discovery)
    }

    async fn update_songs(
        &self,
        discovery: &Discovery,
        on_progress: impl Fn(ScanProgress),
    ) -> Result<(usize, usize)> {
        let known = self.database.song_etags()?;
        let changed: Vec<&StoredFile> = discovery
            .songs
            .iter()
            .filter(|song| known.get(&song.path) != Some(&song.etag))
            .collect();
        let total = changed.len();
        let mut skipped = 0;
        let reads: Vec<_> = changed.into_iter().map(|song| self.read_song(song)).collect();
        let mut reads = stream::iter(reads).buffer_unordered(PARALLEL_TAG_READS);
        let mut done = 0;
        while let Some(song) = reads.next().await {
            match song {
                Ok(song) => self.database.save_song(&song)?,
                Err(error) if affects_all_songs(&error) => return Err(error),
                Err(_) => skipped += 1,
            }
            done += 1;
            on_progress(ScanProgress { done, total });
        }
        Ok((total - skipped, skipped))
    }

    async fn read_song(&self, file: &StoredFile) -> Result<ScannedSong> {
        let tags = self.read_tags(file).await?;
        Ok(ScannedSong {
            file: file.clone(),
            title: tags.title.clone().unwrap_or_else(|| tags::title_from_path(&file.path)),
            tags,
        })
    }

    async fn read_tags(&self, file: &StoredFile) -> Result<Tags> {
        let path = file.path.clone();
        let mut remote =
            RemoteFile::new(self.client.clone(), Handle::current(), path.clone(), file.size);
        task::spawn_blocking(move || {
            let tags = tags::read_tags(&mut remote, &path);
            remote.take_failure().map_or(Ok(tags), Err)
        })
        .await?
    }

    fn remove_missing_songs(&self, discovery: &Discovery) -> Result<usize> {
        let found: HashSet<&str> = discovery.songs.iter().map(|song| song.path.as_str()).collect();
        let missing: Vec<String> = self
            .database
            .song_etags()?
            .into_keys()
            .filter(|path| !found.contains(path.as_str()) && !discovery.was_skipped(path))
            .collect();
        self.database.delete_songs(&missing)?;
        Ok(missing.len())
    }

    fn remember_folders(&self, discovery: &Discovery) -> Result<()> {
        let gone = self
            .database
            .folder_etags()?
            .into_keys()
            .filter(|path| {
                !discovery.folder_etags.contains_key(path) && !discovery.was_skipped(path)
            })
            .collect();
        self.database.save_folders(&discovery.folder_etags, &gone)
    }
}

impl Discovery {
    /// True for everything inside a folder that was not opened because nothing in it changed.
    fn was_skipped(&self, path: &str) -> bool {
        self.unchanged_folders.contains("")
            || self.unchanged_folders.contains(path)
            || path.match_indices('/').any(|(end, _)| self.unchanged_folders.contains(&path[..end]))
    }
}

fn affects_all_songs(error: &Error) -> bool {
    matches!(
        error,
        Error::Unreachable(_)
            | Error::Unauthorized
            | Error::UntrustedCertificate { .. }
            | Error::Internal(_)
    )
}
