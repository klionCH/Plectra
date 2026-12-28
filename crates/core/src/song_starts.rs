//! Keeps the first part of the songs that start albums, so an album plays without waiting for
//! Nextcloud's first answer. The rest of the song streams while that part plays.

use std::{collections::HashSet, path::PathBuf, sync::Arc};

use axum::http::{HeaderValue, StatusCode};
use futures_util::StreamExt;
use tokio::sync::Mutex;

use crate::{
    Error, Result,
    database::StoredFile,
    file_cache::{FileCache, cache_name},
    nextcloud::NextcloudClient,
};

/// Several seconds of most songs: longer than Nextcloud takes to send the rest.
pub const START_BYTES: u64 = 1024 * 1024;

pub struct SongStarts {
    cache: Arc<FileCache>,
    running_preparation: Mutex<()>,
}

impl SongStarts {
    pub fn new(cache: Arc<FileCache>) -> Self {
        Self { cache, running_preparation: Mutex::new(()) }
    }

    /// Also marks the start as recently used.
    pub fn find(&self, file: &StoredFile) -> Option<PathBuf> {
        self.cache.find(&cache_name(&file.path, &file.etag))
    }

    /// Saves the starts of `files` that are missing and deletes all others. Songs smaller than a
    /// start load quickly anyway and get none.
    pub async fn prepare(&self, files: &[StoredFile], client: &NextcloudClient) -> Result<()> {
        let _one_at_a_time = self.running_preparation.lock().await;
        let worth_a_start: Vec<&StoredFile> =
            files.iter().filter(|file| file.size > START_BYTES).collect();
        let names: HashSet<String> =
            worth_a_start.iter().map(|file| cache_name(&file.path, &file.etag)).collect();
        self.cache.keep_only(&names)?;
        for file in worth_a_start {
            if self.find(file).is_none() {
                self.download(file, client).await?;
            }
        }
        Ok(())
    }

    pub fn clear(&self) -> Result<()> {
        self.cache.clear()
    }

    async fn download(&self, file: &StoredFile, client: &NextcloudClient) -> Result<()> {
        let range = HeaderValue::from_str(&format!("bytes=0-{}", START_BYTES - 1))
            .map_err(|cause| Error::Internal(cause.into()))?;
        let answer = client.open(&file.path, Some(&range)).await?;
        // A server that ignores the range would send the whole song.
        if answer.status() != StatusCode::PARTIAL_CONTENT {
            return Err(Error::Server { status: answer.status().as_u16() });
        }
        let mut copy = self.cache.write(cache_name(&file.path, &file.etag), START_BYTES).await?;
        let mut pieces = answer.bytes_stream();
        while let Some(piece) = pieces.next().await {
            let piece = piece.map_err(|cause| Error::Unreachable(cause.without_url()))?;
            copy.append(&self.cache, &piece).await?;
        }
        Ok(())
    }
}

/// Only a song played from its beginning can use a start. Seeking asks for a later part.
pub fn is_from_beginning(range: Option<&HeaderValue>) -> bool {
    range.is_none_or(|range| range.as_bytes() == b"bytes=0-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_without_range_is_from_the_beginning() {
        assert!(is_from_beginning(None));
    }

    #[test]
    fn range_from_the_first_byte_is_from_the_beginning() {
        assert!(is_from_beginning(Some(&HeaderValue::from_static("bytes=0-"))));
    }

    #[test]
    fn range_from_a_later_byte_is_not_from_the_beginning() {
        assert!(!is_from_beginning(Some(&HeaderValue::from_static("bytes=500-"))));
    }

    #[test]
    fn range_with_an_end_is_not_from_the_beginning() {
        assert!(!is_from_beginning(Some(&HeaderValue::from_static("bytes=0-99"))));
    }
}
