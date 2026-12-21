use std::{
    collections::HashMap,
    io::{self, Read, Seek, SeekFrom},
};

use tokio::runtime::Handle;

use super::NextcloudClient;
use crate::Error;

const CHUNK_SIZE: u64 = 128 * 1024;

/// Reads a file on Nextcloud piece by piece, fetching only what is asked for.
///
/// Blocks while loading, so it must be used outside the async runtime.
pub struct RemoteFile {
    client: NextcloudClient,
    runtime: Handle,
    path: String,
    size: u64,
    position: u64,
    chunks: HashMap<u64, Vec<u8>>,
    failure: Option<Error>,
}

impl RemoteFile {
    pub fn new(client: NextcloudClient, runtime: Handle, path: String, size: u64) -> Self {
        Self { client, runtime, path, size, position: 0, chunks: HashMap::new(), failure: None }
    }

    /// Tells a failed download apart from a file whose content could not be understood.
    pub fn take_failure(&mut self) -> Option<Error> {
        self.failure.take()
    }

    fn chunk(&mut self, index: u64) -> io::Result<&[u8]> {
        if !self.chunks.contains_key(&index) {
            let start = index * CHUNK_SIZE;
            let end = (start + CHUNK_SIZE).min(self.size) - 1;
            let request = self.client.read_range(&self.path, start..=end);
            match self.runtime.block_on(request) {
                Ok(bytes) => self.chunks.insert(index, bytes),
                Err(error) => {
                    let message = error.to_string();
                    self.failure = Some(error);
                    return Err(io::Error::other(message));
                }
            };
        }
        Ok(&self.chunks[&index])
    }
}

impl Read for RemoteFile {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.position >= self.size || buffer.is_empty() {
            return Ok(0);
        }
        let offset = (self.position % CHUNK_SIZE) as usize;
        let chunk = self.chunk(self.position / CHUNK_SIZE)?;
        let available = chunk.get(offset..).unwrap_or_default();
        let count = available.len().min(buffer.len());
        buffer[..count].copy_from_slice(&available[..count]);
        self.position += count as u64;
        Ok(count)
    }
}

impl Seek for RemoteFile {
    fn seek(&mut self, target: SeekFrom) -> io::Result<u64> {
        let position = match target {
            SeekFrom::Start(offset) => Some(offset),
            SeekFrom::End(offset) => self.size.checked_add_signed(offset),
            SeekFrom::Current(offset) => self.position.checked_add_signed(offset),
        };
        self.position = position.ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.position)
    }
}
