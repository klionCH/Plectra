use std::collections::HashMap;

use serde::Serialize;

use crate::{
    Error, Result,
    database::{Database, StoredPlaylist},
    nextcloud::{NextcloudClient, WriteCondition},
    playlists::{
        FOLDER, Playlist, Playlists, free_name, is_called, is_playlist, name_of, new_file,
    },
};

/// What the user should know after changes were exchanged with Nextcloud.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct SyncReport {
    pub conflicts: Vec<PlaylistConflict>,
    /// Names of playlists that Nextcloud did not accept. They stay on this device.
    pub refused: Vec<String>,
}

/// A playlist that was changed here and somewhere else. `copy` is the version from this device.
#[derive(Debug, PartialEq, Serialize)]
pub struct PlaylistConflict {
    pub name: String,
    pub copy: String,
}

/// Exchanges changes with Nextcloud. Playlists may be changed on this device at the same time.
pub struct PlaylistSync<'a> {
    client: &'a NextcloudClient,
    database: &'a Database,
    playlists: Playlists<'a>,
}

/// The ETags of the playlists on Nextcloud, by file name.
type RemoteFiles = HashMap<String, String>;

impl<'a> PlaylistSync<'a> {
    pub fn new(client: &'a NextcloudClient, database: &'a Database) -> Self {
        Self { client, database, playlists: Playlists::new(database) }
    }

    pub async fn run(&self) -> Result<SyncReport> {
        let remote = self.remote_files().await?;
        let mut report = SyncReport::default();
        let (changed, unchanged): (Vec<_>, Vec<_>) =
            self.database.playlists()?.into_iter().partition(|playlist| playlist.is_changed);
        for playlist in &changed {
            self.upload_or_report(playlist, &remote, &mut report).await?;
        }
        for playlist in unchanged.iter().filter(|playlist| !remote.contains_key(&playlist.file)) {
            self.database.delete_unchanged_playlist(&playlist.file)?;
        }
        // The listing is older than the uploads, so it says nothing about the changed playlists.
        let was_changed = |file: &str| changed.iter().any(|playlist| playlist.file == file);
        for (file, etag) in remote.iter().filter(|(file, _)| !was_changed(file)) {
            self.download_if_changed(file, etag).await?;
        }
        Ok(report)
    }

    pub async fn rename(&self, file: &str, name: &str) -> Result<Playlist> {
        let renamed = self.playlists.renamed_file(file, name)?;
        if renamed == file {
            return self.playlists.find(file);
        }
        let playlist = self.playlists.stored(file)?;
        if playlist.is_changed && playlist.etag.is_some() {
            self.run().await?;
        }
        if playlist.etag.is_none() {
            self.database.rename_playlist(file, &renamed)?;
            return self.playlists.find(&renamed);
        }
        let result = self.client.rename(&path(file), &path(&renamed)).await;
        result.map_err(|error| match error {
            Error::Conflict => Error::PlaylistExists { name: name.trim().to_owned() },
            other => other,
        })?;
        self.database.rename_playlist(file, &renamed)?;
        // Nextcloud may give a renamed file a new ETag, which must not look like a conflict later.
        if let Some(etag) = self.remote_files().await?.get(&renamed) {
            self.download_if_changed(&renamed, etag).await?;
        }
        self.playlists.find(&renamed)
    }

    pub async fn delete(&self, file: &str, version: &str) -> Result<()> {
        let playlist = self.playlists.stored_version(file, version)?;
        if let Some(etag) = &playlist.etag {
            match self.client.delete(&path(file), etag).await {
                Err(Error::Conflict) => {
                    self.run().await?;
                    return Err(Error::PlaylistChanged);
                }
                result => result?,
            }
        }
        self.database.delete_playlist(file)
    }

    async fn remote_files(&self) -> Result<RemoteFiles> {
        let entries = match self.client.list_folder(FOLDER).await {
            Ok(listing) => listing.children,
            Err(Error::NotFound { .. }) => Vec::new(),
            Err(error) => return Err(error),
        };
        let files = entries.into_iter().filter(|entry| entry.is_file()).map(|entry| {
            let file = entry.path.rsplit('/').next().unwrap_or_default().to_owned();
            (file, entry.etag)
        });
        Ok(files.filter(|(file, _)| is_playlist(file)).collect())
    }

    /// One playlist that Nextcloud refuses must not hold up the others.
    async fn upload_or_report(
        &self,
        playlist: &StoredPlaylist,
        remote: &RemoteFiles,
        report: &mut SyncReport,
    ) -> Result<()> {
        match self.upload_change(playlist, remote).await {
            Ok(conflict) => report.conflicts.extend(conflict),
            // The file changed after it was listed. The next run sees the new version.
            Err(Error::Conflict) => {}
            Err(Error::Server { status: 400..500 }) => {
                report.refused.push(name_of(&playlist.file).to_owned())
            }
            Err(error) => return Err(error),
        }
        Ok(())
    }

    async fn upload_change(
        &self,
        playlist: &StoredPlaylist,
        remote: &RemoteFiles,
    ) -> Result<Option<PlaylistConflict>> {
        let StoredPlaylist { file, etag, content, .. } = playlist;
        match remote.get(file) {
            None => self.upload(file, content, WriteCondition::New).await?,
            Some(current) if etag.as_ref() == Some(current) => {
                self.upload(file, content, WriteCondition::Unchanged(current)).await?;
            }
            Some(current) => return self.resolve_conflict(playlist, current, remote).await,
        }
        Ok(None)
    }

    async fn upload(
        &self,
        file: &str,
        content: &[u8],
        condition: WriteCondition<'_>,
    ) -> Result<()> {
        if matches!(condition, WriteCondition::New) {
            self.client.create_folder(FOLDER).await?;
        }
        let etag = self.client.upload(&path(file), content.to_vec(), condition).await?;
        self.database.mark_playlist_uploaded(file, &etag, content)
    }

    /// Keeps both versions, so no change is lost on either side.
    async fn resolve_conflict(
        &self,
        playlist: &StoredPlaylist,
        etag: &str,
        remote: &RemoteFiles,
    ) -> Result<Option<PlaylistConflict>> {
        let file = &playlist.file;
        let theirs = self.client.download(&path(file)).await?;
        if theirs == playlist.content {
            // An earlier upload arrived, but its answer did not.
            self.database.mark_playlist_uploaded(file, etag, &theirs)?;
            return Ok(None);
        }
        let name = name_of(file).to_owned();
        let copy = free_name(&name, |name| {
            let is_on_nextcloud = remote.keys().any(|file| is_called(file, name));
            Ok(is_on_nextcloud || self.playlists.is_name_taken(name, None)?)
        })?;
        let copy_file = new_file(&copy);
        self.database.keep_both_playlists(file, &copy_file, etag, &theirs)?;
        let mine = self.playlists.stored(&copy_file)?;
        self.upload(&copy_file, &mine.content, WriteCondition::New).await?;
        Ok(Some(PlaylistConflict { name, copy }))
    }

    async fn download_if_changed(&self, file: &str, etag: &str) -> Result<()> {
        let known = self.database.playlist(file)?;
        if known.is_some_and(|known| known.etag.as_deref() == Some(etag)) {
            return Ok(());
        }
        match self.client.download(&path(file)).await {
            Ok(content) => self.database.save_downloaded_playlist(file, etag, &content),
            // Deleted since it was listed. The next run removes it here too.
            Err(Error::NotFound { .. }) => Ok(()),
            Err(error) => Err(error),
        }
    }
}

fn path(file: &str) -> String {
    format!("{FOLDER}/{file}")
}
