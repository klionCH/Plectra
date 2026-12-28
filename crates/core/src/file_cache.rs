use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::SystemTime,
};

use sha2::{Digest, Sha256};
use tokio::{fs::File, io::AsyncWriteExt};

use crate::{Error, Result};

const UNFINISHED: &str = "part";

/// Files copied from Nextcloud. When the limit is reached, the longest unused ones are deleted.
pub struct FileCache {
    folder: PathBuf,
    max_bytes: u64,
    next_unfinished: AtomicU64,
}

/// Names a file by its content: a changed file gets a new ETag and with it a new name.
pub fn cache_name(path: &str, etag: &str) -> String {
    let digest = Sha256::digest(format!("{path}\n{etag}"));
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

impl FileCache {
    pub fn open(folder: PathBuf, max_bytes: u64) -> Result<Self> {
        fs::create_dir_all(&folder).map_err(storage_error)?;
        let cache = Self { folder, max_bytes, next_unfinished: AtomicU64::new(0) };
        cache.delete_files(is_unfinished)?;
        Ok(cache)
    }

    /// Also marks the file as recently used.
    pub fn find(&self, name: &str) -> Option<PathBuf> {
        let path = self.folder.join(name);
        let file = fs::File::options().append(true).open(&path).ok()?;
        // Without the new date the file is only deleted sooner than necessary.
        let _ = file.set_modified(SystemTime::now());
        Some(path)
    }

    pub fn save(&self, name: &str, content: &[u8]) -> Result<PathBuf> {
        let unfinished = self.unfinished_path();
        fs::write(&unfinished, content).map_err(storage_error)?;
        self.finish(&unfinished, name)
    }

    /// Starts a file that arrives in pieces.
    pub async fn write(&self, name: String, size: u64) -> Result<CacheWriter> {
        let path = self.unfinished_path();
        let file = File::create(&path).await.map_err(storage_error)?;
        Ok(CacheWriter { file, path, name, missing: size })
    }

    pub fn clear(&self) -> Result<()> {
        self.delete_files(|path| !is_unfinished(path))
    }

    /// Deletes every finished file whose name is not among `names`.
    pub fn keep_only(&self, names: &HashSet<String>) -> Result<()> {
        let is_wanted = |path: &Path| {
            path.file_name().and_then(|name| name.to_str()).is_some_and(|name| names.contains(name))
        };
        self.delete_files(|path| !is_unfinished(path) && !is_wanted(path))
    }

    fn finish(&self, unfinished: &Path, name: &str) -> Result<PathBuf> {
        let path = self.folder.join(name);
        fs::rename(unfinished, &path).map_err(storage_error)?;
        self.make_room(&path)?;
        Ok(path)
    }

    fn make_room(&self, newest: &Path) -> Result<()> {
        let mut files = self.finished_files().map_err(storage_error)?;
        files.sort_by_key(|(_, _, last_used)| *last_used);
        let mut total: u64 = files.iter().map(|(_, size, _)| size).sum();
        for (path, size, _) in files.iter().filter(|(path, _, _)| path != newest) {
            if total <= self.max_bytes {
                break;
            }
            fs::remove_file(path).map_err(storage_error)?;
            total -= size;
        }
        Ok(())
    }

    fn finished_files(&self) -> io::Result<Vec<(PathBuf, u64, SystemTime)>> {
        let mut files = Vec::new();
        for entry in fs::read_dir(&self.folder)? {
            let entry = entry?;
            if !is_unfinished(&entry.path()) {
                let details = entry.metadata()?;
                files.push((entry.path(), details.len(), details.modified()?));
            }
        }
        Ok(files)
    }

    fn delete_files(&self, is_affected: impl Fn(&Path) -> bool) -> Result<()> {
        for entry in fs::read_dir(&self.folder).map_err(storage_error)? {
            let path = entry.map_err(storage_error)?.path();
            if is_affected(&path) {
                fs::remove_file(path).map_err(storage_error)?;
            }
        }
        Ok(())
    }

    fn unfinished_path(&self) -> PathBuf {
        let number = self.next_unfinished.fetch_add(1, Ordering::Relaxed);
        self.folder.join(format!("{number}.{UNFINISHED}"))
    }
}

/// Becomes part of the cache only when every byte has arrived. Dropped earlier, it leaves nothing.
pub struct CacheWriter {
    file: File,
    path: PathBuf,
    name: String,
    missing: u64,
}

impl CacheWriter {
    /// Returns true once the file is complete.
    pub async fn append(&mut self, cache: &FileCache, piece: &[u8]) -> Result<bool> {
        self.file.write_all(piece).await.map_err(storage_error)?;
        self.missing = self
            .missing
            .checked_sub(piece.len() as u64)
            .ok_or_else(|| Error::unexpected("the file is larger than announced"))?;
        if self.missing > 0 {
            return Ok(false);
        }
        self.file.flush().await.map_err(storage_error)?;
        cache.finish(&self.path, &self.name)?;
        Ok(true)
    }
}

impl Drop for CacheWriter {
    fn drop(&mut self) {
        // A finished file has already moved away. Anything left over is deleted at the next start.
        let _ = fs::remove_file(&self.path);
    }
}

fn is_unfinished(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == UNFINISHED)
}

fn storage_error(cause: io::Error) -> Error {
    Error::Storage(cause.into())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn cache(max_bytes: u64) -> (tempfile::TempDir, FileCache) {
        let folder = tempfile::tempdir().unwrap();
        let cache = FileCache::open(folder.path().to_owned(), max_bytes).unwrap();
        (folder, cache)
    }

    fn set_age(path: &Path, seconds: u64) {
        let file = fs::File::options().append(true).open(path).unwrap();
        file.set_modified(SystemTime::now() - Duration::from_secs(seconds)).unwrap();
    }

    #[test]
    fn oldest_file_is_deleted_when_full() {
        let (_folder, cache) = cache(20);
        set_age(&cache.save("old", &[0; 10]).unwrap(), 60);
        set_age(&cache.save("recent", &[0; 10]).unwrap(), 30);
        cache.save("new", &[0; 10]).unwrap();
        assert_eq!(cache.find("old"), None);
    }

    #[test]
    fn used_file_stays_when_full() {
        let (_folder, cache) = cache(20);
        set_age(&cache.save("used", &[0; 10]).unwrap(), 60);
        set_age(&cache.save("unused", &[0; 10]).unwrap(), 30);
        cache.find("used");
        cache.save("new", &[0; 10]).unwrap();
        assert!(cache.find("used").is_some());
    }

    #[test]
    fn unwanted_file_is_deleted() {
        let (_folder, cache) = cache(20);
        cache.save("wanted", &[0; 5]).unwrap();
        cache.save("unwanted", &[0; 5]).unwrap();
        cache.keep_only(&HashSet::from(["wanted".to_owned()])).unwrap();
        assert_eq!(cache.find("unwanted"), None);
    }

    #[test]
    fn wanted_file_is_kept() {
        let (_folder, cache) = cache(20);
        cache.save("wanted", &[0; 5]).unwrap();
        cache.save("unwanted", &[0; 5]).unwrap();
        cache.keep_only(&HashSet::from(["wanted".to_owned()])).unwrap();
        assert!(cache.find("wanted").is_some());
    }

    #[test]
    fn changed_file_gets_another_name() {
        assert_ne!(cache_name("a.mp3", "1"), cache_name("a.mp3", "2"));
    }

    #[tokio::test]
    async fn incomplete_file_is_not_kept() {
        let (folder, cache) = cache(20);
        let mut writer = cache.write("song".into(), 10).await.unwrap();
        writer.append(&cache, &[0; 5]).await.unwrap();
        drop(writer);
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
    }
}
