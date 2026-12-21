use std::{io::Cursor, path::PathBuf, sync::Arc};

use image::{DynamicImage, ImageReader, codecs::jpeg::JpegEncoder};
use tokio::{runtime::Handle, sync::Semaphore, task};

use crate::{
    Error, Result,
    database::{Database, StoredFile},
    file_cache::{FileCache, cache_name},
    nextcloud::{NextcloudClient, RemoteFile},
    tags,
};

/// Sharp enough for the full player on a phone, small enough for a wall of covers.
const EDGE_PIXELS: u32 = 640;
const JPEG_QUALITY: u8 = 85;
/// Larger files are not covers. This protects the memory of small devices.
const MAX_IMAGE_BYTES: u64 = 30 * 1024 * 1024;
/// Low enough that a page full of covers does not hold up the music.
const PARALLEL_LOADS: usize = 3;

/// Finds the cover of a song and keeps a small copy of it on this device.
#[derive(Clone)]
pub struct Covers {
    database: Arc<Database>,
    cache: Arc<FileCache>,
    loads: Arc<Semaphore>,
}

enum Source {
    Image(StoredFile),
    InsideSong(StoredFile),
}

impl Source {
    fn cache_name(&self) -> String {
        match self {
            Self::Image(file) | Self::InsideSong(file) => cache_name(&file.path, &file.etag),
        }
    }
}

impl Covers {
    pub fn new(database: Arc<Database>, cache: Arc<FileCache>) -> Self {
        Self { database, cache, loads: Arc::new(Semaphore::new(PARALLEL_LOADS)) }
    }

    /// Returns a JPEG, or nothing if the song has no cover. `client` is only needed for covers
    /// that are not saved yet.
    pub async fn find(
        &self,
        song: i64,
        client: Option<&NextcloudClient>,
    ) -> Result<Option<PathBuf>> {
        for source in self.sources(song)? {
            let name = source.cache_name();
            let file = match self.cache.find(&name) {
                Some(file) => file,
                None => self.load(source, name, client.ok_or(Error::SignedOut)?).await?,
            };
            if !is_empty(&file) {
                return Ok(Some(file));
            }
        }
        Ok(None)
    }

    /// An image next to the song is usually better and cheaper to load than the one inside it.
    /// The folder above covers albums that are split into discs.
    fn sources(&self, song: i64) -> Result<Vec<Source>> {
        let Some(file) = self.database.song_file(song)? else {
            return Ok(Vec::new());
        };
        let folder = parent(&file.path);
        let beside = self.database.folder_cover(folder)?.map(Source::Image);
        let above = self.database.folder_cover(parent(folder))?.map(Source::Image);
        Ok(beside.into_iter().chain([Source::InsideSong(file)]).chain(above).collect())
    }

    /// Saves an empty file if there is no usable picture, so it is not looked for again.
    async fn load(
        &self,
        source: Source,
        name: String,
        client: &NextcloudClient,
    ) -> Result<PathBuf> {
        let _permit = self.loads.acquire().await.map_err(|cause| Error::Internal(cause.into()))?;
        if let Some(file) = self.cache.find(&name) {
            return Ok(file);
        }
        let picture = match source {
            Source::Image(file) => download(client, &file).await?,
            Source::InsideSong(file) => read_from_song(client, file).await?,
        };
        let cache = self.cache.clone();
        task::spawn_blocking(move || {
            let small = picture.and_then(|picture| shrink(&picture)).unwrap_or_default();
            cache.save(&name, &small)
        })
        .await?
    }
}

async fn download(client: &NextcloudClient, file: &StoredFile) -> Result<Option<Vec<u8>>> {
    if file.size == 0 || file.size > MAX_IMAGE_BYTES {
        return Ok(None);
    }
    client.read_range(&file.path, 0..=file.size - 1).await.map(Some)
}

async fn read_from_song(client: &NextcloudClient, file: StoredFile) -> Result<Option<Vec<u8>>> {
    let mut remote =
        RemoteFile::new(client.clone(), Handle::current(), file.path.clone(), file.size);
    task::spawn_blocking(move || {
        let picture = tags::read_cover(&mut remote, &file.path);
        remote.take_failure().map_or(Ok(picture), Err)
    })
    .await?
}

/// Returns nothing for a damaged or unknown picture.
fn shrink(picture: &[u8]) -> Option<Vec<u8>> {
    let reader = ImageReader::new(Cursor::new(picture)).with_guessed_format().ok()?;
    let image = reader.decode().ok()?;
    let is_large = image.width().max(image.height()) > EDGE_PIXELS;
    let image = if is_large { image.thumbnail(EDGE_PIXELS, EDGE_PIXELS) } else { image };
    let mut jpeg = Vec::new();
    DynamicImage::from(image.to_rgb8())
        .write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY))
        .ok()?;
    Some(jpeg)
}

fn is_empty(file: &PathBuf) -> bool {
    std::fs::metadata(file).is_ok_and(|details| details.len() == 0)
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}
