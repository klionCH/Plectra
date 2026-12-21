use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

use axum::{
    body::{Body, Bytes},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use futures_util::{Stream, StreamExt, stream};
use tokio::task::AbortHandle;

use crate::{
    Error, Result,
    database::{Database, StoredFile},
    file_cache::{CacheWriter, FileCache, cache_name},
    nextcloud::NextcloudClient,
};

/// Passed on from Nextcloud. Without them the player could not seek.
const FORWARDED_HEADERS: [header::HeaderName; 4] =
    [header::CONTENT_TYPE, header::CONTENT_LENGTH, header::CONTENT_RANGE, header::ACCEPT_RANGES];

/// Delivers songs from this device if possible, otherwise from Nextcloud.
#[derive(Clone)]
pub struct Songs {
    database: Arc<Database>,
    cache: Arc<FileCache>,
    preparation: Arc<Mutex<Option<AbortHandle>>>,
}

pub enum SongFile {
    Saved { file: PathBuf, path: String },
    Remote(StoredFile),
}

impl Songs {
    pub fn new(database: Arc<Database>, cache: Arc<FileCache>) -> Self {
        Self { database, cache, preparation: Arc::default() }
    }

    pub fn find(&self, song: i64) -> Result<SongFile> {
        let file = self
            .database
            .song_file(song)?
            .ok_or_else(|| Error::NotFound { path: song.to_string() })?;
        Ok(match self.cache.find(&cache_name(&file.path, &file.etag)) {
            Some(saved) => SongFile::Saved { file: saved, path: file.path },
            None => SongFile::Remote(file),
        })
    }

    /// Sends the song on while it arrives. A song that is played from the start is saved on the
    /// way, so it is never downloaded twice.
    pub async fn stream(
        &self,
        client: &NextcloudClient,
        file: &StoredFile,
        range: Option<&header::HeaderValue>,
    ) -> Result<Response> {
        let answer = client.open(&file.path, range).await?;
        let status = answer.status();
        let is_whole_song = status.is_success() && answer.content_length() == Some(file.size);
        let headers: HeaderMap = FORWARDED_HEADERS
            .into_iter()
            .filter_map(|name| answer.headers().get(&name).cloned().map(|value| (name, value)))
            .collect();
        let body = if is_whole_song {
            let copy = self.start_copy(file).await?;
            Body::from_stream(save_while_reading(answer.bytes_stream(), self.cache.clone(), copy))
        } else {
            Body::from_stream(answer.bytes_stream())
        };
        Ok((status, headers, body).into_response())
    }

    /// Downloads a song before it is needed. Only the latest request counts: after skipping a few
    /// songs, the skipped ones are no longer interesting.
    pub fn prepare(&self, song: i64, client: NextcloudClient) -> Result<()> {
        let download = match self.find(song)? {
            SongFile::Saved { .. } => None,
            SongFile::Remote(file) => {
                let songs = self.clone();
                // If this fails, the song is simply streamed when its turn comes.
                let task = tokio::spawn(async move { songs.download(&client, &file).await });
                Some(task.abort_handle())
            }
        };
        self.replace_preparation(download);
        Ok(())
    }

    pub fn stop_preparing(&self) {
        self.replace_preparation(None);
    }

    fn replace_preparation(&self, download: Option<AbortHandle>) {
        let mut preparation = self.preparation.lock().expect("preparation lock poisoned");
        if let Some(previous) = std::mem::replace(&mut *preparation, download) {
            previous.abort();
        }
    }

    async fn download(&self, client: &NextcloudClient, file: &StoredFile) -> Result<()> {
        let answer = client.open(&file.path, None).await?;
        if answer.status() != StatusCode::OK {
            return Err(Error::Server { status: answer.status().as_u16() });
        }
        let mut copy = self.start_copy(file).await?;
        let mut pieces = answer.bytes_stream();
        while let Some(piece) = pieces.next().await {
            let piece = piece.map_err(|cause| Error::Unreachable(cause.without_url()))?;
            copy.append(&self.cache, &piece).await?;
        }
        Ok(())
    }

    async fn start_copy(&self, file: &StoredFile) -> Result<CacheWriter> {
        self.cache.write(cache_name(&file.path, &file.etag), file.size).await
    }
}

/// Passes every piece on, even if saving it fails: a full disk must not stop the music.
fn save_while_reading<E>(
    pieces: impl Stream<Item = std::result::Result<Bytes, E>> + Unpin,
    cache: Arc<FileCache>,
    copy: CacheWriter,
) -> impl Stream<Item = std::result::Result<Bytes, E>> {
    stream::unfold((pieces, Some(copy)), move |(mut pieces, mut copy)| {
        let cache = cache.clone();
        async move {
            let piece = pieces.next().await?;
            if let (Ok(piece), Some(writer)) = (&piece, &mut copy) {
                let is_unfinished = matches!(writer.append(&cache, piece).await, Ok(false));
                copy = copy.filter(|_| is_unfinished);
            }
            Some((piece, (pieces, copy)))
        }
    })
}
