use std::{fs, path::Path, sync::Arc};

use serde::Serialize;
use tokio::{
    sync::{Mutex, MutexGuard, RwLock, watch},
    task,
};
use url::Url;

use crate::{
    Error, ExportSummary, LibraryContent, Lyrics, Playlist, PlaylistEntry, Result, ScanProgress,
    ScanSummary, albums,
    covers::Covers,
    database::{Database, OnlineLyrics, StoredLyrics},
    export,
    file_cache::FileCache,
    lyrics_lookup::{LOOKUP_VERSION, LyricsLookup, SongQuery},
    nextcloud::{Account, EntryKind, HttpClient, NextcloudClient, PendingSignIn, find_server},
    playlist_sync::{PlaylistSync, SyncReport},
    playlists::Playlists,
    scanner::Scanner,
    settings::{ScanTime, Settings, SettingsFile},
    song_starts::SongStarts,
    songs::Songs,
    stream::{self, Media},
};

const SONG_CACHE_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const COVER_CACHE_BYTES: u64 = 256 * 1024 * 1024;
/// Room for the starts of about 250 albums.
const START_CACHE_BYTES: u64 = 256 * 1024 * 1024;

/// Keeps the app password safe. Each platform brings its own keychain.
pub trait CredentialStore: Send + Sync {
    fn load(&self, account: &str) -> Result<Option<String>>;
    fn save(&self, account: &str, password: &str) -> Result<()>;
    fn delete(&self, account: &str) -> Result<()>;
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "step", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LibraryState {
    SignedOut,
    NeedsFolder,
    Ready { stream_url: String },
}

/// What the settings show about the account and the library.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NextcloudSettings {
    pub server: Url,
    pub login_name: String,
    pub music_folder: Option<String>,
    pub scan_on_open: bool,
    pub last_scan: Option<ScanTime>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SignInPage {
    pub url: String,
}

/// The one entry point for every interface: the desktop app now, a web server later.
pub struct MusicService {
    settings: SettingsFile,
    credentials: Arc<dyn CredentialStore>,
    database: Arc<Database>,
    client: Arc<RwLock<Option<NextcloudClient>>>,
    songs: Songs,
    starts: Arc<SongStarts>,
    song_cache: Arc<FileCache>,
    cover_cache: Arc<FileCache>,
    stream_url: String,
    sign_in: Mutex<Option<StartedSignIn>>,
    cancel_sign_in: watch::Sender<()>,
    running_scan: Mutex<()>,
    running_sync: Mutex<()>,
    stop_reading: watch::Sender<()>,
    lyrics_lookup: LyricsLookup,
}

struct StartedSignIn {
    pending: PendingSignIn,
    http: HttpClient,
    server: url::Url,
    approved_certificate: Option<String>,
}

impl MusicService {
    /// `lyrics_server` is where songs without lyrics in their tags are looked up: LRCLIB.
    pub async fn open(
        folder: &Path,
        credentials: Arc<dyn CredentialStore>,
        lyrics_server: &Url,
    ) -> Result<Self> {
        fs::create_dir_all(folder).map_err(|cause| Error::Storage(cause.into()))?;
        let database = Arc::new(Database::open(&folder.join("library.db"))?);
        let client = Arc::new(RwLock::new(None));
        let song_cache = Arc::new(FileCache::open(folder.join("songs"), SONG_CACHE_BYTES)?);
        let cover_cache = Arc::new(FileCache::open(folder.join("covers"), COVER_CACHE_BYTES)?);
        let start_cache = Arc::new(FileCache::open(folder.join("starts"), START_CACHE_BYTES)?);
        let starts = Arc::new(SongStarts::new(start_cache));
        let songs = Songs::new(database.clone(), song_cache.clone(), starts.clone());
        let covers = Covers::new(database.clone(), cover_cache.clone());
        let media = Media { client: client.clone(), songs: songs.clone(), covers };
        Ok(Self {
            settings: SettingsFile::new(folder.join("settings.json")),
            credentials,
            database,
            client,
            songs,
            starts,
            song_cache,
            cover_cache,
            stream_url: stream::serve(media).await?,
            sign_in: Mutex::new(None),
            cancel_sign_in: watch::Sender::new(()),
            running_scan: Mutex::new(()),
            running_sync: Mutex::new(()),
            stop_reading: watch::Sender::new(()),
            lyrics_lookup: LyricsLookup::new(lyrics_server)?,
        })
    }

    /// Works without a connection, so the saved library shows up even when Nextcloud is off.
    pub async fn state(&self) -> Result<LibraryState> {
        let Some(settings) = self.settings.load()? else {
            return Ok(LibraryState::SignedOut);
        };
        let is_connected = self.client.read().await.is_some();
        if !is_connected && !self.restore_client(&settings).await? {
            return Ok(LibraryState::SignedOut);
        }
        Ok(match settings.music_folder {
            Some(_) => LibraryState::Ready { stream_url: self.stream_url.clone() },
            None => LibraryState::NeedsFolder,
        })
    }

    async fn restore_client(&self, settings: &Settings) -> Result<bool> {
        let name = keychain_name(&settings.server, &settings.login_name);
        let Some(app_password) = self.with_keychain(move |keychain| keychain.load(&name)).await?
        else {
            return Ok(false);
        };
        let account = Account {
            server: settings.server.clone(),
            login_name: settings.login_name.clone(),
            user_id: settings.user_id.clone(),
            app_password,
        };
        let http = HttpClient::new(settings.approved_certificate.clone())?;
        *self.client.write().await = Some(NextcloudClient::new(http, account));
        Ok(true)
    }

    /// Returns the page where the user approves the sign-in. Then call [`Self::finish_sign_in`].
    pub async fn start_sign_in(
        &self,
        address: &str,
        approved_certificate: Option<String>,
    ) -> Result<SignInPage> {
        let http = HttpClient::new(approved_certificate.clone())?;
        let server = find_server(&http, address).await?;
        let pending = PendingSignIn::start(http.clone(), &server).await?;
        let page = SignInPage { url: pending.page.to_string() };
        let started = StartedSignIn { pending, http, server, approved_certificate };
        *self.sign_in.lock().await = Some(started);
        Ok(page)
    }

    /// Waits for the approval in the browser and saves the new account.
    pub async fn finish_sign_in(&self) -> Result<()> {
        let mut cancelled = self.cancel_sign_in.subscribe();
        let started = self.sign_in.lock().await.take().ok_or(Error::SignInCancelled)?;
        let approval = tokio::select! {
            approval = started.pending.finish() => approval?,
            _ = cancelled.changed() => return Err(Error::SignInCancelled),
        };
        let mut account = Account {
            server: started.server,
            user_id: approval.login_name.clone(),
            login_name: approval.login_name,
            app_password: approval.app_password,
        };
        account.user_id =
            NextcloudClient::new(started.http.clone(), account.clone()).fetch_user_id().await?;
        self.save_account(&account, started.approved_certificate).await?;
        *self.client.write().await = Some(NextcloudClient::new(started.http, account));
        Ok(())
    }

    async fn save_account(
        &self,
        account: &Account,
        approved_certificate: Option<String>,
    ) -> Result<()> {
        let name = keychain_name(&account.server, &account.login_name);
        let password = account.app_password.clone();
        self.with_keychain(move |keychain| keychain.save(&name, &password)).await?;
        self.settings.save(&Settings {
            server: account.server.clone(),
            login_name: account.login_name.clone(),
            user_id: account.user_id.clone(),
            approved_certificate,
            music_folder: None,
            scan_on_open: true,
            last_scan: None,
        })
    }

    pub async fn cancel_sign_in(&self) {
        self.sign_in.lock().await.take();
        self.cancel_sign_in.send_replace(());
    }

    /// Forgets the account on this device. The app password is also revoked if Nextcloud answers;
    /// being offline must not keep anyone signed in. Playlist changes that were not uploaded are lost.
    pub async fn sign_out(&self) -> Result<()> {
        let _nothing_is_read = self.stop_reading().await;
        if let Some(settings) = self.settings.load()? {
            let name = keychain_name(&settings.server, &settings.login_name);
            self.with_keychain(move |keychain| keychain.delete(&name)).await?;
        }
        self.settings.delete()?;
        self.database.clear_library()?;
        self.database.clear_playlists()?;
        self.songs.stop_preparing();
        self.song_cache.clear()?;
        self.cover_cache.clear()?;
        self.starts.clear()?;
        if let Some(client) = self.client.write().await.take() {
            tokio::spawn(async move { client.revoke_app_password().await });
        }
        Ok(())
    }

    /// Returns the paths of the folders directly inside `path`, sorted by name.
    pub async fn list_folders(&self, path: &str) -> Result<Vec<String>> {
        let listing = self.client().await?.list_folder(path).await?;
        let mut folders: Vec<String> = listing
            .children
            .into_iter()
            .filter(|entry| entry.kind == EntryKind::Folder)
            .map(|entry| entry.path)
            .collect();
        folders.sort_by_key(|path| path.to_lowercase());
        Ok(folders)
    }

    pub async fn choose_folder(&self, path: &str) -> Result<()> {
        let _nothing_is_read = self.stop_reading().await;
        let settings = self.settings.load()?.ok_or(Error::SignedOut)?;
        if settings.music_folder.as_deref() == Some(path) {
            return Ok(());
        }
        self.database.clear_library()?;
        self.settings.update(|settings| {
            settings.music_folder = Some(path.to_owned());
            settings.last_scan = None;
        })
    }

    pub fn nextcloud_settings(&self) -> Result<NextcloudSettings> {
        let settings = self.settings.load()?.ok_or(Error::SignedOut)?;
        Ok(NextcloudSettings {
            server: settings.server,
            login_name: settings.login_name,
            music_folder: settings.music_folder,
            scan_on_open: settings.scan_on_open,
            last_scan: settings.last_scan,
        })
    }

    pub fn set_scan_on_open(&self, scan_on_open: bool) -> Result<()> {
        self.settings.update(|settings| settings.scan_on_open = scan_on_open)
    }

    pub fn library(&self) -> Result<LibraryContent> {
        Ok(albums::arrange(self.database.songs()?))
    }

    /// Lyrics in the song's tags come first. Otherwise they are looked up online, once per song
    /// and way of choosing them.
    pub async fn lyrics(&self, song: i64) -> Result<Lyrics> {
        let stored = self.database.lyrics(song, LOOKUP_VERSION)?.ok_or(Error::SongGone)?;
        if let Some(text) = &stored.embedded {
            return Ok(Lyrics::parse(text));
        }
        let online = match stored.online {
            OnlineLyrics::NotLookedUp => self.look_up_lyrics(song, &stored).await?,
            OnlineLyrics::NotFound => None,
            OnlineLyrics::Found(text) => Some(text),
        };
        Ok(online.map_or(Lyrics::None, |text| Lyrics::parse(&text)))
    }

    /// A song without an artist is not looked up: its title alone would find the wrong song.
    async fn look_up_lyrics(&self, song: i64, stored: &StoredLyrics) -> Result<Option<String>> {
        let found = match &stored.artist {
            Some(artist) => {
                let query = SongQuery { artist, title: &stored.title, seconds: stored.seconds };
                self.lyrics_lookup.find(&query).await?
            }
            None => None,
        };
        self.database.save_online_lyrics(song, found.as_deref(), LOOKUP_VERSION)?;
        Ok(found)
    }

    /// Downloads the song that comes next, so it starts at once and survives a lost connection.
    pub async fn prepare_song(&self, song: i64) -> Result<()> {
        self.songs.prepare(song, self.client().await?)
    }

    /// Saves the beginning of every album, so albums start without waiting for Nextcloud.
    pub async fn prepare_album_starts(&self) -> Result<()> {
        let client = self.client().await?;
        let first_songs = albums::first_songs(&self.library()?);
        let mut files = Vec::with_capacity(first_songs.len());
        for song in first_songs {
            files.extend(self.database.song_file(song)?);
        }
        self.starts.prepare(&files, &client).await
    }

    pub async fn scan(&self, on_progress: impl Fn(ScanProgress)) -> Result<ScanSummary> {
        let _only_one_scan = self.running_scan.lock().await;
        let mut stopped = self.stop_reading.subscribe();
        let settings = self.settings.load()?.ok_or(Error::SignedOut)?;
        let folder = settings.music_folder.ok_or(Error::NoMusicFolder)?;
        let client = self.client().await?;
        let scanner = Scanner::new(&client, &self.database);
        let summary = tokio::select! {
            summary = scanner.scan(&folder, on_progress) => summary?,
            _ = stopped.changed() => return Err(Error::ScanStopped),
        };
        self.settings.update(|settings| settings.last_scan = Some(ScanTime::now()))?;
        Ok(summary)
    }

    /// Songs that are not in the library are marked as missing.
    pub fn playlists(&self) -> Result<Vec<Playlist>> {
        self.local_playlists().all()
    }

    /// Like all changes to the entries, this takes effect on this device at once. The next
    /// [`Self::sync_playlists`] brings it to Nextcloud.
    pub fn create_playlist(&self, name: &str, songs: &[i64]) -> Result<Playlist> {
        self.local_playlists().create(name, songs)
    }

    pub fn add_to_playlist(&self, file: &str, songs: &[i64]) -> Result<Playlist> {
        self.local_playlists().add(file, songs)
    }

    /// Replaces the entries, unless they are no longer the given version.
    pub fn save_playlist(
        &self,
        file: &str,
        version: &str,
        entries: &[PlaylistEntry],
    ) -> Result<Playlist> {
        self.local_playlists().save(file, version, entries)
    }

    pub fn import_playlist(&self, file_name: &str, content: &[u8]) -> Result<Playlist> {
        self.local_playlists().import(file_name, content)
    }

    /// Uploads the changes from this device and downloads those from elsewhere.
    pub async fn sync_playlists(&self) -> Result<SyncReport> {
        let _only_one_sync = self.running_sync.lock().await;
        let mut stopped = self.stop_reading.subscribe();
        let client = self.client().await?;
        let sync = PlaylistSync::new(&client, &self.database);
        tokio::select! {
            report = sync.run() => report,
            _ = stopped.changed() => Err(Error::ScanStopped),
        }
    }

    /// Changes the file on Nextcloud right away, unless it was never uploaded.
    pub async fn rename_playlist(&self, file: &str, name: &str) -> Result<Playlist> {
        let _no_sync = self.running_sync.lock().await;
        PlaylistSync::new(&self.client().await?, &self.database).rename(file, name).await
    }

    /// Deletes the file on Nextcloud right away, because this cannot be undone.
    pub async fn delete_playlist(&self, file: &str, version: &str) -> Result<()> {
        let _no_sync = self.running_sync.lock().await;
        PlaylistSync::new(&self.client().await?, &self.database).delete(file, version).await
    }

    /// Saves the playlist at `target` in the format of the HiBy R1. Works without Nextcloud.
    pub fn export_playlist(&self, file: &str, target: &Path) -> Result<ExportSummary> {
        let settings = self.settings.load()?.ok_or(Error::SignedOut)?;
        let music_folder = settings.music_folder.ok_or(Error::NoMusicFolder)?;
        let playlist = self.local_playlists().find(file)?;
        export::export(&playlist, &self.database.songs()?, &music_folder, target)
    }

    fn local_playlists(&self) -> Playlists<'_> {
        Playlists::new(&self.database)
    }

    /// Nothing is read from Nextcloud again until the returned guards are dropped.
    async fn stop_reading(&self) -> (MutexGuard<'_, ()>, MutexGuard<'_, ()>) {
        self.stop_reading.send_replace(());
        (self.running_scan.lock().await, self.running_sync.lock().await)
    }

    /// Keychains may show a password prompt, which must not hold up anything else.
    async fn with_keychain<T: Send + 'static>(
        &self,
        action: impl FnOnce(&dyn CredentialStore) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let credentials = self.credentials.clone();
        task::spawn_blocking(move || action(credentials.as_ref())).await?
    }

    async fn client(&self) -> Result<NextcloudClient> {
        self.client.read().await.clone().ok_or(Error::SignedOut)
    }
}

fn keychain_name(server: &url::Url, login_name: &str) -> String {
    format!("{login_name} at {server}")
}
