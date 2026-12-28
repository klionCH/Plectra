use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use axum::{
    body::{Body, Bytes},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use futures_util::{Stream, StreamExt, future, stream};
use tokio::task::AbortHandle;

use crate::{
    Error, Result,
    database::{Database, StoredFile},
    file_cache::{CacheWriter, FileCache, cache_name},
    nextcloud::NextcloudClient,
    song_starts::{SongStarts, is_from_beginning},
    tags,
};

/// Passed on from Nextcloud. Without them the player could not seek.
const FORWARDED_HEADERS: [header::HeaderName; 4] =
    [header::CONTENT_TYPE, header::CONTENT_LENGTH, header::CONTENT_RANGE, header::ACCEPT_RANGES];

/// Delivers songs from this device if possible, otherwise from Nextcloud.
#[derive(Clone)]
pub struct Songs {
    database: Arc<Database>,
    cache: Arc<FileCache>,
    starts: Arc<SongStarts>,
    preparation: Arc<Mutex<Option<AbortHandle>>>,
}

pub enum SongFile {
    Saved { file: PathBuf, path: String },
    Remote(StoredFile),
}

impl Songs {
    pub fn new(database: Arc<Database>, cache: Arc<FileCache>, starts: Arc<SongStarts>) -> Self {
        Self { database, cache, starts, preparation: Arc::default() }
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
        if is_from_beginning(range)
            && let Some(start) = self.starts.find(file)
        {
            return self.stream_after_start(client.clone(), file, &start, range.is_some()).await;
        }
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

    /// Answers at once from the saved start of the song and fetches the rest meanwhile.
    async fn stream_after_start(
        &self,
        client: NextcloudClient,
        file: &StoredFile,
        start: &Path,
        is_range: bool,
    ) -> Result<Response> {
        let start = tokio::fs::read(start).await.map_err(|cause| Error::Storage(cause.into()))?;
        let rest = rest_of_song(client, file.path.clone(), start.len() as u64);
        let pieces = stream::once(future::ready(Ok(Bytes::from(start)))).chain(rest);
        let copy = self.start_copy(file).await?;
        let body =
            Body::from_stream(save_while_reading(Box::pin(pieces), self.cache.clone(), copy));
        let (status, headers) = whole_song_headers(file, is_range);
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

/// Opens the connection only when the saved start has been sent, so the player need not wait.
fn rest_of_song(
    client: NextcloudClient,
    path: String,
    from: u64,
) -> impl Stream<Item = Result<Bytes>> {
    stream::once(async move {
        let range = HeaderValue::from_str(&format!("bytes={from}-"))
            .map_err(|cause| Error::Internal(cause.into()))?;
        let answer = client.open(&path, Some(&range)).await?;
        if answer.status() != StatusCode::PARTIAL_CONTENT {
            return Err(Error::Server { status: answer.status().as_u16() });
        }
        let pieces = answer.bytes_stream();
        Ok(pieces.map(|piece| piece.map_err(|cause| Error::Unreachable(cause.without_url()))))
    })
    .flat_map(|opened| match opened {
        Ok(pieces) => pieces.left_stream(),
        Err(error) => stream::once(future::ready(Err(error))).right_stream(),
    })
}

/// What Nextcloud would answer for the whole song. A range from the first byte gets 206.
fn whole_song_headers(file: &StoredFile, is_range: bool) -> (StatusCode, HeaderMap) {
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, tags::content_type(&file.path));
    headers.insert(header::CONTENT_LENGTH, HeaderValue::from(file.size));
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    if !is_range {
        return (StatusCode::OK, headers);
    }
    let whole_range = format!("bytes 0-{}/{}", file.size.saturating_sub(1), file.size);
    let whole_range = HeaderValue::from_str(&whole_range).expect("digits are a valid header");
    headers.insert(header::CONTENT_RANGE, whole_range);
    (StatusCode::PARTIAL_CONTENT, headers)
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
