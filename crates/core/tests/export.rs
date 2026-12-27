mod support;

use std::{fs, path::PathBuf, sync::Arc};

use plectra_core::{Error, ExportSummary, MusicService, Playlist};
use support::{MemoryKeychain, MockLyrics, MockNextcloud, flac};
use tempfile::TempDir;

struct App {
    nextcloud: MockNextcloud,
    _lyrics: MockLyrics,
    _folder: TempDir,
    export: TempDir,
    service: MusicService,
}

impl App {
    /// The library has the songs "a" and "b".
    async fn ready() -> Self {
        let nextcloud = MockNextcloud::start().await;
        for title in ["a", "b"] {
            let song = flac(&[("TITLE", title), ("ARTIST", "Käfer")], 60);
            nextcloud.put(&format!("Music/Größe #1/{title}.flac"), song);
        }
        let folder = tempfile::tempdir().unwrap();
        let lyrics = MockLyrics::start().await;
        let keychain = Arc::new(MemoryKeychain::default());
        let service = MusicService::open(folder.path(), keychain, &lyrics.address()).await.unwrap();
        service.start_sign_in(&nextcloud.address(), None).await.unwrap();
        nextcloud.approve_sign_in();
        service.finish_sign_in().await.unwrap();
        service.choose_folder("Music").await.unwrap();
        service.scan(|_| {}).await.unwrap();
        let export = tempfile::tempdir().unwrap();
        Self { nextcloud, _lyrics: lyrics, _folder: folder, export, service }
    }

    fn playlist(&self, titles: &[&str]) -> Playlist {
        let library = self.service.library().unwrap().songs;
        let id = |title: &&str| library.iter().find(|song| song.title == *title).unwrap().id;
        let songs: Vec<i64> = titles.iter().map(id).collect();
        self.service.create_playlist("Mix", &songs).unwrap()
    }

    fn import(&self, content: &str) -> Playlist {
        self.service.import_playlist("Mix.m3u", content.as_bytes()).unwrap()
    }

    fn target(&self) -> PathBuf {
        self.export.path().join("Mix.m3u")
    }

    fn export(&self, playlist: &Playlist) -> Result<ExportSummary, Error> {
        self.service.export_playlist(&playlist.file, &self.target())
    }

    fn exported(&self) -> String {
        fs::read_to_string(self.target()).unwrap()
    }
}

#[tokio::test]
async fn playlist_points_to_the_songs_on_the_card() {
    let app = App::ready().await;
    let mix = app.playlist(&["b", "a"]);
    app.export(&mix).unwrap();
    assert_eq!(app.exported(), "a:\\Music\\Größe #1\\b.flac\na:\\Music\\Größe #1\\a.flac\n");
}

#[tokio::test]
async fn missing_songs_are_left_out() {
    let app = App::ready().await;
    let mix = app.import("gone.flac\n../Music/Größe #1/a.flac\n");
    app.export(&mix).unwrap();
    assert_eq!(app.exported(), "a:\\Music\\Größe #1\\a.flac\n");
}

#[tokio::test]
async fn missing_songs_are_counted() {
    let app = App::ready().await;
    let mix = app.import("gone.flac\nalso gone.mp3\n");
    assert_eq!(app.export(&mix).unwrap(), ExportSummary { missing: 2 });
}

#[tokio::test]
async fn earlier_export_is_replaced() {
    let app = App::ready().await;
    let mix = app.playlist(&["a"]);
    fs::write(app.target(), "old").unwrap();
    app.export(&mix).unwrap();
    assert_eq!(app.exported(), "a:\\Music\\Größe #1\\a.flac\n");
}

#[tokio::test]
async fn export_works_without_nextcloud() {
    let app = App::ready().await;
    let mix = app.playlist(&["a"]);
    app.nextcloud.turn_off();
    assert!(app.export(&mix).is_ok());
}

#[tokio::test]
async fn folder_that_is_gone_is_reported() {
    let app = App::ready().await;
    let mix = app.playlist(&["a"]);
    let target = app.export.path().join("not there").join("Mix.m3u");
    let result = app.service.export_playlist(&mix.file, &target);
    assert!(matches!(result, Err(Error::ExportFailed(_))));
}
