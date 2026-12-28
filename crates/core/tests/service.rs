mod support;

use std::{io::Cursor, sync::Arc, time::Duration};

use plectra_core::{
    Error, LibraryState, Lyrics, MusicService, NextcloudSettings, ScanSummary, Song, TimedLine,
};
use support::{
    LOGIN_NAME, LyricsRecord, MemoryKeychain, MockLyrics, MockNextcloud, flac, flac_with_cover,
};
use tempfile::TempDir;

struct App {
    nextcloud: MockNextcloud,
    lyrics: MockLyrics,
    keychain: Arc<MemoryKeychain>,
    folder: TempDir,
    service: MusicService,
}

impl App {
    async fn signed_out() -> Self {
        Self::with_server(MockNextcloud::start().await).await
    }

    async fn with_server(nextcloud: MockNextcloud) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let keychain = Arc::new(MemoryKeychain::default());
        let lyrics = MockLyrics::start().await;
        let service =
            MusicService::open(folder.path(), keychain.clone(), &lyrics.address()).await.unwrap();
        Self { nextcloud, lyrics, keychain, folder, service }
    }

    async fn signed_in() -> Self {
        let app = Self::signed_out().await;
        app.sign_in(None).await;
        app
    }

    /// Signed in, with `Music` chosen as the music folder.
    async fn ready() -> Self {
        let app = Self::signed_in().await;
        app.service.choose_folder("Music").await.unwrap();
        app
    }

    async fn sign_in(&self, certificate: Option<String>) {
        self.service.start_sign_in(&self.nextcloud.address(), certificate).await.unwrap();
        self.nextcloud.approve_sign_in();
        self.service.finish_sign_in().await.unwrap();
    }

    async fn restarted(&self) -> MusicService {
        MusicService::open(self.folder.path(), self.keychain.clone(), &self.lyrics.address())
            .await
            .unwrap()
    }

    async fn scan(&self) -> ScanSummary {
        self.service.scan(|_| {}).await.unwrap()
    }

    fn songs(&self) -> Vec<Song> {
        self.service.library().unwrap().songs
    }

    fn titles(&self) -> Vec<String> {
        self.songs().into_iter().map(|song| song.title).collect()
    }

    async fn stream_url(&self) -> String {
        match self.service.state().await.unwrap() {
            LibraryState::Ready { stream_url } => stream_url,
            state => panic!("the library is not ready: {state:?}"),
        }
    }

    /// Adds one song to the library and returns its id.
    async fn add_song(&self, content: Vec<u8>) -> i64 {
        self.nextcloud.put("Music/Album/a.flac", content);
        self.scan().await;
        self.songs()[0].id
    }

    fn settings(&self) -> NextcloudSettings {
        self.service.nextcloud_settings().unwrap()
    }

    async fn cover(&self, song: i64) -> reqwest::Response {
        reqwest::get(format!("{}/covers/{song}", self.stream_url().await)).await.unwrap()
    }

    async fn cover_width(&self, song: i64) -> u32 {
        let jpeg = self.cover(song).await.bytes().await.unwrap();
        image::load_from_memory(&jpeg).unwrap().width()
    }

    async fn play(&self, song: i64, range: Option<&str>) -> reqwest::Response {
        let stream_url = self.stream_url().await;
        let mut request = reqwest::Client::new().get(format!("{stream_url}/songs/{song}"));
        if let Some(range) = range {
            request = request.header("Range", range);
        }
        request.send().await.unwrap()
    }
}

fn png(width: u32) -> Vec<u8> {
    let mut content = Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(width, width)
        .write_to(&mut content, image::ImageFormat::Png)
        .unwrap();
    content.into_inner()
}

fn by_käfer(title: &str) -> Vec<u8> {
    flac(&[("TITLE", title), ("ARTIST", "Käfer")], 60)
}

fn titled(title: &str) -> Vec<u8> {
    flac(&[("TITLE", title)], 60)
}

/// The app keeps the first megabyte of an album's first song.
const SAVED_START: usize = 1024 * 1024;

fn long_song(title: &str) -> Vec<u8> {
    lengthened(titled(title))
}

/// Large enough for a saved start. Every byte differs from its neighbours, so a wrong order shows.
fn lengthened(mut song: Vec<u8>) -> Vec<u8> {
    song.extend((0..3 * SAVED_START).map(|position| (position % 251) as u8));
    song
}

/// Everything that arrives before the answer breaks off.
async fn received_until_failure(mut answer: reqwest::Response) -> Vec<u8> {
    let mut received = Vec::new();
    while let Ok(Some(piece)) = answer.chunk().await {
        received.extend_from_slice(&piece);
    }
    received
}

#[tokio::test]
async fn new_app_starts_signed_out() {
    let app = App::signed_out().await;
    assert_eq!(app.service.state().await.unwrap(), LibraryState::SignedOut);
}

#[tokio::test]
async fn sign_in_leads_to_choosing_a_folder() {
    let app = App::signed_in().await;
    assert_eq!(app.service.state().await.unwrap(), LibraryState::NeedsFolder);
}

#[tokio::test]
async fn sign_in_survives_a_restart() {
    let app = App::signed_in().await;
    assert_eq!(app.restarted().await.state().await.unwrap(), LibraryState::NeedsFolder);
}

#[tokio::test]
async fn app_password_is_not_written_to_disk() {
    let app = App::signed_in().await;
    let settings = std::fs::read_to_string(app.folder.path().join("settings.json")).unwrap();
    assert!(!settings.contains(support::APP_PASSWORD));
}

#[tokio::test]
async fn sign_in_can_be_cancelled_while_waiting() {
    let app = App::signed_out().await;
    app.service.start_sign_in(&app.nextcloud.address(), None).await.unwrap();
    let (result, ()) = tokio::join!(app.service.finish_sign_in(), app.service.cancel_sign_in());
    assert!(matches!(result, Err(Error::SignInCancelled)));
}

#[tokio::test]
async fn sign_in_survives_a_short_interruption() {
    let app = App::signed_out().await;
    app.service.start_sign_in(&app.nextcloud.address(), None).await.unwrap();
    app.nextcloud.turn_off();
    let come_back = async {
        tokio::time::sleep(Duration::from_millis(200)).await;
        app.nextcloud.turn_on();
        app.nextcloud.approve_sign_in();
    };
    let (result, ()) = tokio::join!(app.service.finish_sign_in(), come_back);
    assert!(result.is_ok());
}

#[tokio::test]
async fn address_without_a_server_is_unreachable() {
    let app = App::signed_out().await;
    let result = app.service.start_sign_in("http://127.0.0.1:1", None).await;
    assert!(matches!(result, Err(Error::Unreachable(_))));
}

#[tokio::test]
async fn self_signed_certificate_is_refused() {
    let app = App::with_server(MockNextcloud::start_with_self_signed_certificate().await).await;
    let result = app.service.start_sign_in(&app.nextcloud.address(), None).await;
    assert!(matches!(result, Err(Error::UntrustedCertificate { .. })));
}

#[tokio::test]
async fn approved_certificate_allows_sign_in() {
    let app = App::with_server(MockNextcloud::start_with_self_signed_certificate().await).await;
    let refusal = app.service.start_sign_in(&app.nextcloud.address(), None).await.unwrap_err();
    let Error::UntrustedCertificate { fingerprint } = refusal else {
        panic!("expected a refused certificate, got {refusal:?}");
    };
    app.sign_in(Some(fingerprint)).await;
    assert_eq!(app.service.state().await.unwrap(), LibraryState::NeedsFolder);
}

#[tokio::test]
async fn approving_one_certificate_does_not_allow_another() {
    let app = App::with_server(MockNextcloud::start_with_self_signed_certificate().await).await;
    let other = Some("AA:BB".to_owned());
    let result = app.service.start_sign_in(&app.nextcloud.address(), other).await;
    assert!(matches!(result, Err(Error::UntrustedCertificate { .. })));
}

#[tokio::test]
async fn sign_out_removes_the_password() {
    let app = App::signed_in().await;
    app.service.sign_out().await.unwrap();
    assert!(app.keychain.is_empty());
}

#[tokio::test]
async fn sign_out_empties_the_library() {
    let app = App::ready().await;
    app.nextcloud.put("Music/a.flac", titled("A"));
    app.scan().await;
    app.service.sign_out().await.unwrap();
    assert_eq!(app.songs(), []);
}

#[tokio::test]
async fn folders_are_listed_without_files() {
    let app = App::signed_in().await;
    app.nextcloud.put("Musik & Töne/a.flac", titled("A"));
    app.nextcloud.put("notes.txt", "text");
    assert_eq!(app.service.list_folders("").await.unwrap(), ["Musik & Töne"]);
}

#[tokio::test]
async fn scan_reads_tags() {
    let app = App::ready().await;
    let tags =
        [("TITLE", "Größer"), ("ARTIST", "Käfer"), ("ALBUM", "Straße"), ("TRACKNUMBER", "3")];
    app.nextcloud.put("Music/x.flac", flac(&tags, 215));
    app.scan().await;
    let expected = Song {
        id: 1,
        album_id: 1,
        title: "Größer".into(),
        artist: Some("Käfer".into()),
        track: Some(3),
        seconds: Some(215),
    };
    assert_eq!(app.songs(), [expected]);
}

#[tokio::test]
async fn song_without_tags_is_named_after_its_file() {
    let app = App::ready().await;
    app.nextcloud.put("Music/01 - Unbekannt.mp3", "no tags in here");
    app.scan().await;
    assert_eq!(app.titles(), ["01 - Unbekannt"]);
}

#[tokio::test]
async fn unusual_names_are_scanned() {
    let app = App::ready().await;
    let path = "Music/100% Käse #1/AC?DC & Söhne/🎵 50% + #2.flac";
    app.nextcloud.put(path, flac(&[], 60));
    app.scan().await;
    assert_eq!(app.titles(), ["🎵 50% + #2"]);
}

#[tokio::test]
async fn unusual_names_can_be_played() {
    let app = App::ready().await;
    let content = flac(&[], 60);
    app.nextcloud.put("Music/100% Käse #1/🎵 50% + #2.flac", content.clone());
    app.scan().await;
    let answer = app.play(app.songs()[0].id, None).await;
    assert_eq!(answer.bytes().await.unwrap(), content);
}

#[tokio::test]
async fn unchanged_library_needs_one_request() {
    let app = App::ready().await;
    app.nextcloud.put("Music/A/B/a.flac", titled("A"));
    app.scan().await;
    let before = app.nextcloud.listings() + app.nextcloud.downloads();
    app.scan().await;
    assert_eq!(app.nextcloud.listings() + app.nextcloud.downloads(), before + 1);
}

#[tokio::test]
async fn only_changed_songs_are_read_again() {
    let app = App::ready().await;
    app.nextcloud.put("Music/a.flac", titled("A"));
    app.nextcloud.put("Music/b.flac", titled("B"));
    app.scan().await;
    app.nextcloud.put("Music/b.flac", titled("B2"));
    assert_eq!(app.scan().await, ScanSummary { updated: 1, removed: 0, skipped: 0 });
}

#[tokio::test]
async fn deleted_folder_disappears_while_others_stay() {
    let app = App::ready().await;
    app.nextcloud.put("Music/Gone/a.flac", titled("A"));
    app.nextcloud.put("Music/Stays/Deep/b.flac", titled("B"));
    app.scan().await;
    app.nextcloud.remove("Music/Gone/a.flac");
    app.scan().await;
    assert_eq!(app.titles(), ["B"]);
}

#[tokio::test]
async fn changed_song_keeps_its_id() {
    let app = App::ready().await;
    app.nextcloud.put("Music/a.flac", titled("A"));
    app.scan().await;
    let id = app.songs()[0].id;
    app.nextcloud.put("Music/a.flac", titled("A2"));
    app.scan().await;
    assert_eq!(app.songs()[0].id, id);
}

#[tokio::test]
async fn unreadable_song_is_tried_again_by_the_next_scan() {
    let app = App::ready().await;
    app.nextcloud.put("Music/A/a.flac", titled("A"));
    app.nextcloud.break_file("Music/A/a.flac");
    app.scan().await;
    app.nextcloud.repair_file("Music/A/a.flac");
    app.scan().await;
    assert_eq!(app.titles(), ["A"]);
}

#[tokio::test]
async fn missing_music_folder_keeps_the_saved_library() {
    let app = App::ready().await;
    app.nextcloud.put("Music/a.flac", titled("A"));
    app.scan().await;
    app.nextcloud.remove("Music/a.flac");
    let _ = app.service.scan(|_| {}).await;
    assert_eq!(app.titles(), ["A"]);
}

#[tokio::test]
async fn revoked_password_is_reported() {
    let app = App::ready().await;
    app.nextcloud.revoke_password();
    assert!(matches!(app.service.scan(|_| {}).await, Err(Error::Unauthorized)));
}

#[tokio::test]
async fn large_song_is_not_downloaded_whole_for_its_tags() {
    let app = App::ready().await;
    let mut song = titled("Long");
    song.resize(5_000_000, 0);
    app.nextcloud.put("Music/long.flac", song);
    app.scan().await;
    assert!(app.nextcloud.downloads() <= 3, "{} downloads", app.nextcloud.downloads());
}

#[tokio::test]
async fn seeking_returns_the_requested_part() {
    let app = App::ready().await;
    let content = titled("A");
    app.nextcloud.put("Music/a.flac", content.clone());
    app.scan().await;
    let answer = app.play(app.songs()[0].id, Some("bytes=10-19")).await;
    assert_eq!(answer.bytes().await.unwrap(), content[10..20]);
}

#[tokio::test]
async fn seeking_reports_the_position_to_the_player() {
    let app = App::ready().await;
    let content = titled("A");
    app.nextcloud.put("Music/a.flac", content.clone());
    app.scan().await;
    let answer = app.play(app.songs()[0].id, Some("bytes=10-")).await;
    let expected = format!("bytes 10-{}/{}", content.len() - 1, content.len());
    assert_eq!(answer.headers()["content-range"], expected);
}

#[tokio::test]
async fn songs_need_the_secret_address() {
    let app = App::ready().await;
    app.nextcloud.put("Music/a.flac", titled("A"));
    app.scan().await;
    let stream_url = app.stream_url().await;
    let (address, _secret) = stream_url.rsplit_once('/').unwrap();
    let answer =
        reqwest::get(format!("{address}/guess/songs/{}", app.songs()[0].id)).await.unwrap();
    assert_eq!(answer.status(), 404);
}

#[tokio::test]
async fn choosing_another_folder_replaces_the_library() {
    let app = App::ready().await;
    app.nextcloud.put("Music/a.flac", titled("A"));
    app.nextcloud.put("Other/b.flac", titled("B"));
    app.scan().await;
    app.service.choose_folder("Other").await.unwrap();
    app.scan().await;
    assert_eq!(app.titles(), ["B"]);
}

#[tokio::test]
async fn settings_name_the_signed_in_account() {
    let app = App::signed_in().await;
    assert_eq!(app.settings().login_name, LOGIN_NAME);
}

#[tokio::test]
async fn settings_name_the_music_folder() {
    let app = App::ready().await;
    assert_eq!(app.settings().music_folder.as_deref(), Some("Music"));
}

#[tokio::test]
async fn new_account_scans_on_open() {
    let app = App::signed_in().await;
    assert!(app.settings().scan_on_open);
}

#[tokio::test]
async fn turning_off_scan_on_open_survives_a_restart() {
    let app = App::signed_in().await;
    app.service.set_scan_on_open(false).unwrap();
    let restarted = app.restarted().await;
    assert!(!restarted.nextcloud_settings().unwrap().scan_on_open);
}

#[tokio::test]
async fn unscanned_library_has_no_last_scan() {
    let app = App::ready().await;
    assert_eq!(app.settings().last_scan, None);
}

#[tokio::test]
async fn finished_scan_is_remembered() {
    let app = App::ready().await;
    app.nextcloud.put("Music/a.flac", titled("A"));
    app.scan().await;
    assert!(app.settings().last_scan.is_some());
}

#[tokio::test]
async fn failed_scan_keeps_the_last_scan() {
    let app = App::ready().await;
    app.nextcloud.put("Music/a.flac", titled("A"));
    app.scan().await;
    let last_scan = app.settings().last_scan;
    app.nextcloud.turn_off();
    app.service.scan(|_| {}).await.unwrap_err();
    assert_eq!(app.settings().last_scan, last_scan);
}

#[tokio::test]
async fn choosing_another_folder_forgets_the_last_scan() {
    let app = App::ready().await;
    app.nextcloud.put("Music/a.flac", titled("A"));
    app.scan().await;
    app.service.choose_folder("Other").await.unwrap();
    assert_eq!(app.settings().last_scan, None);
}

#[tokio::test]
async fn whole_nextcloud_can_be_the_music_folder() {
    let app = App::signed_in().await;
    app.nextcloud.put("Deep/er/a.flac", titled("A"));
    app.service.choose_folder("").await.unwrap();
    app.scan().await;
    app.scan().await;
    assert_eq!(app.titles(), ["A"]);
}

#[tokio::test]
async fn lyrics_in_the_song_are_read() {
    let app = App::ready().await;
    let song = app.add_song(flac(&[("LYRICS", "Über den Wolken")], 60)).await;
    let expected = Lyrics::Plain { text: "Über den Wolken".into() };
    assert_eq!(app.service.lyrics(song).await.unwrap(), expected);
}

#[tokio::test]
async fn timed_lyrics_in_the_song_are_read() {
    let app = App::ready().await;
    let song = app.add_song(flac(&[("LYRICS", "[00:01.50]Hello")], 60)).await;
    let expected = Lyrics::Timed { lines: vec![TimedLine { seconds: 1.5, text: "Hello".into() }] };
    assert_eq!(app.service.lyrics(song).await.unwrap(), expected);
}

#[tokio::test]
async fn song_without_lyrics_anywhere_has_none() {
    let app = App::ready().await;
    let song = app.add_song(by_käfer("Größe #1")).await;
    assert_eq!(app.service.lyrics(song).await.unwrap(), Lyrics::None);
}

#[tokio::test]
async fn lyrics_of_an_unknown_song_are_refused() {
    let app = App::ready().await;
    assert!(matches!(app.service.lyrics(404).await, Err(Error::SongGone)));
}

#[tokio::test]
async fn lyrics_are_looked_up_online() {
    let app = App::ready().await;
    app.lyrics.add(LyricsRecord::plain("Käfer", "Größe #1", "Über 100% 🎵"));
    let song = app.add_song(by_käfer("Größe #1")).await;
    let expected = Lyrics::Plain { text: "Über 100% 🎵".into() };
    assert_eq!(app.service.lyrics(song).await.unwrap(), expected);
}

#[tokio::test]
async fn timed_lyrics_online_are_preferred() {
    let app = App::ready().await;
    app.lyrics.add(LyricsRecord::plain("Käfer", "A", "plain"));
    app.lyrics
        .add(LyricsRecord {
            timed: Some("[00:01]timed"), ..LyricsRecord::plain("Käfer", "A", "")
        });
    let song = app.add_song(by_käfer("A")).await;
    let expected = Lyrics::Timed { lines: vec![TimedLine { seconds: 1.0, text: "timed".into() }] };
    assert_eq!(app.service.lyrics(song).await.unwrap(), expected);
}

#[tokio::test]
async fn timing_most_versions_agree_on_is_chosen() {
    let app = App::ready().await;
    let timed = |text| LyricsRecord { timed: Some(text), ..LyricsRecord::plain("Käfer", "A", "") };
    app.lyrics.add(timed("[00:01]late\n[00:09]late"));
    app.lyrics.add(timed("[00:01]agreed\n[00:06]agreed"));
    app.lyrics.add(timed("[00:01]also agreed\n[00:06]also agreed"));
    let song = app.add_song(by_käfer("A")).await;
    assert_eq!(app.service.lyrics(song).await.unwrap().line_times(), [1.0, 6.0]);
}

#[tokio::test]
async fn version_closest_in_length_is_chosen() {
    let app = App::ready().await;
    let timed = |text, seconds| LyricsRecord {
        timed: Some(text),
        seconds,
        ..LyricsRecord::plain("Käfer", "A", "")
    };
    app.lyrics.add(timed("[00:02]longer", 61.5));
    app.lyrics.add(timed("[00:03]exact", 60.0));
    let song = app.add_song(by_käfer("A")).await;
    assert_eq!(app.service.lyrics(song).await.unwrap().line_times(), [3.0]);
}

#[tokio::test]
async fn lyrics_in_the_song_are_not_looked_up_online() {
    let app = App::ready().await;
    let song = app.add_song(flac(&[("ARTIST", "Käfer"), ("LYRICS", "own")], 60)).await;
    app.service.lyrics(song).await.unwrap();
    assert_eq!(app.lyrics.searches(), 0);
}

#[tokio::test]
async fn online_lyrics_are_looked_up_once() {
    let app = App::ready().await;
    let song = app.add_song(by_käfer("A")).await;
    app.service.lyrics(song).await.unwrap();
    app.service.lyrics(song).await.unwrap();
    assert_eq!(app.lyrics.searches(), 1);
}

#[tokio::test]
async fn online_lyrics_of_a_much_longer_recording_are_ignored() {
    let app = App::ready().await;
    app.lyrics.add(LyricsRecord { seconds: 300.0, ..LyricsRecord::plain("Käfer", "A", "live") });
    let song = app.add_song(by_käfer("A")).await;
    assert_eq!(app.service.lyrics(song).await.unwrap(), Lyrics::None);
}

#[tokio::test]
async fn instrumental_has_no_lyrics() {
    let app = App::ready().await;
    app.lyrics
        .add(LyricsRecord { is_instrumental: true, ..LyricsRecord::plain("Käfer", "A", "x") });
    let song = app.add_song(by_käfer("A")).await;
    assert_eq!(app.service.lyrics(song).await.unwrap(), Lyrics::None);
}

#[tokio::test]
async fn song_without_artist_is_not_looked_up_online() {
    let app = App::ready().await;
    let song = app.add_song(titled("A")).await;
    app.service.lyrics(song).await.unwrap();
    assert_eq!(app.lyrics.searches(), 0);
}

#[tokio::test]
async fn failed_lookup_is_reported() {
    let app = App::ready().await;
    app.lyrics.turn_off();
    let song = app.add_song(by_käfer("A")).await;
    assert!(matches!(app.service.lyrics(song).await, Err(Error::LyricsLookup(_))));
}

#[tokio::test]
async fn failed_lookup_is_tried_again() {
    let app = App::ready().await;
    app.lyrics.add(LyricsRecord::plain("Käfer", "A", "later"));
    app.lyrics.turn_off();
    let song = app.add_song(by_käfer("A")).await;
    let _ = app.service.lyrics(song).await;
    app.lyrics.turn_on();
    let expected = Lyrics::Plain { text: "later".into() };
    assert_eq!(app.service.lyrics(song).await.unwrap(), expected);
}

#[tokio::test]
async fn image_in_the_folder_is_the_cover() {
    let app = App::ready().await;
    app.nextcloud.put("Music/Album/Cover.png", png(50));
    let song = app.add_song(flac_with_cover(&png(20))).await;
    assert_eq!(app.cover_width(song).await, 50);
}

#[tokio::test]
async fn picture_inside_the_song_is_the_cover() {
    let app = App::ready().await;
    let song = app.add_song(flac_with_cover(&png(20))).await;
    assert_eq!(app.cover_width(song).await, 20);
}

#[tokio::test]
async fn image_above_disc_folders_is_the_cover() {
    let app = App::ready().await;
    app.nextcloud.put("Music/Album/CD1/a.flac", titled("A"));
    app.nextcloud.put("Music/Album/folder.png", png(30));
    app.scan().await;
    assert_eq!(app.cover_width(app.songs()[0].id).await, 30);
}

#[tokio::test]
async fn large_cover_is_made_smaller() {
    let app = App::ready().await;
    let song = app.add_song(flac_with_cover(&png(2000))).await;
    assert_eq!(app.cover_width(song).await, 640);
}

#[tokio::test]
async fn damaged_cover_counts_as_missing() {
    let app = App::ready().await;
    app.nextcloud.put("Music/Album/cover.jpg", "not an image");
    let song = app.add_song(titled("A")).await;
    assert_eq!(app.cover(song).await.status(), 404);
}

#[tokio::test]
async fn missing_cover_is_looked_for_only_once() {
    let app = App::ready().await;
    let song = app.add_song(titled("A")).await;
    app.cover(song).await;
    let before = app.nextcloud.downloads();
    app.cover(song).await;
    assert_eq!(app.nextcloud.downloads(), before);
}

#[tokio::test]
async fn failed_cover_download_is_tried_again() {
    let app = App::ready().await;
    app.nextcloud.put("Music/Album/cover.png", png(50));
    let song = app.add_song(titled("A")).await;
    app.nextcloud.break_file("Music/Album/cover.png");
    app.cover(song).await;
    app.nextcloud.repair_file("Music/Album/cover.png");
    assert_eq!(app.cover_width(song).await, 50);
}

#[tokio::test]
async fn saved_cover_is_shown_without_nextcloud() {
    let app = App::ready().await;
    let song = app.add_song(flac_with_cover(&png(20))).await;
    app.cover(song).await.bytes().await.unwrap();
    app.nextcloud.turn_off();
    assert_eq!(app.cover_width(song).await, 20);
}

#[tokio::test]
async fn played_song_plays_again_without_nextcloud() {
    let app = App::ready().await;
    let content = titled("A");
    let song = app.add_song(content.clone()).await;
    app.play(song, Some("bytes=0-")).await.bytes().await.unwrap();
    app.nextcloud.turn_off();
    assert_eq!(app.play(song, None).await.bytes().await.unwrap(), content);
}

#[tokio::test]
async fn saved_song_can_be_sought() {
    let app = App::ready().await;
    let content = titled("A");
    let song = app.add_song(content.clone()).await;
    app.play(song, None).await.bytes().await.unwrap();
    app.nextcloud.turn_off();
    let part = app.play(song, Some("bytes=10-19")).await.bytes().await.unwrap();
    assert_eq!(part, content[10..20]);
}

#[tokio::test]
async fn part_of_a_song_is_not_saved_as_the_whole() {
    let app = App::ready().await;
    let song = app.add_song(titled("A")).await;
    app.play(song, Some("bytes=10-")).await.bytes().await.unwrap();
    app.nextcloud.turn_off();
    assert!(!app.play(song, None).await.status().is_success());
}

#[tokio::test]
async fn changed_song_is_not_played_from_the_old_copy() {
    let app = App::ready().await;
    let song = app.add_song(titled("Old")).await;
    app.play(song, None).await.bytes().await.unwrap();
    let changed = titled("New");
    app.add_song(changed.clone()).await;
    assert_eq!(app.play(song, None).await.bytes().await.unwrap(), changed);
}

#[tokio::test]
async fn prepared_song_plays_without_nextcloud() {
    let app = App::ready().await;
    let song = app.add_song(titled("A")).await;
    app.service.prepare_song(song).await.unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    app.nextcloud.turn_off();
    assert!(app.play(song, None).await.status().is_success());
}

#[tokio::test]
async fn sign_out_deletes_saved_songs() {
    let app = App::ready().await;
    let song = app.add_song(titled("A")).await;
    app.play(song, None).await.bytes().await.unwrap();
    app.service.sign_out().await.unwrap();
    assert_eq!(std::fs::read_dir(app.folder.path().join("songs")).unwrap().count(), 0);
}

#[tokio::test]
async fn album_start_plays_while_nextcloud_is_unreachable() {
    let app = App::ready().await;
    let content = long_song("A");
    let song = app.add_song(content.clone()).await;
    app.service.prepare_album_starts().await.unwrap();
    app.nextcloud.turn_off();
    let received = received_until_failure(app.play(song, None).await).await;
    assert_eq!(received, content[..SAVED_START]);
}

#[tokio::test]
async fn song_with_a_saved_start_plays_whole() {
    let app = App::ready().await;
    let content = long_song("A");
    let song = app.add_song(content.clone()).await;
    app.service.prepare_album_starts().await.unwrap();
    let answer = app.play(song, None).await;
    assert_eq!(answer.bytes().await.unwrap(), content);
}

#[tokio::test]
async fn song_with_a_saved_start_reports_the_whole_range() {
    let app = App::ready().await;
    let content = long_song("A");
    let song = app.add_song(content.clone()).await;
    app.service.prepare_album_starts().await.unwrap();
    let answer = app.play(song, Some("bytes=0-")).await;
    let expected = format!("bytes 0-{}/{}", content.len() - 1, content.len());
    assert_eq!(answer.headers()["content-range"], expected);
}

#[tokio::test]
async fn song_with_a_saved_start_can_still_seek() {
    let app = App::ready().await;
    let content = long_song("A");
    let song = app.add_song(content.clone()).await;
    app.service.prepare_album_starts().await.unwrap();
    let answer = app.play(song, Some("bytes=2000000-2000009")).await;
    assert_eq!(answer.bytes().await.unwrap(), content[2_000_000..2_000_010]);
}

#[tokio::test]
async fn album_start_is_downloaded_once() {
    let app = App::ready().await;
    app.add_song(long_song("A")).await;
    app.service.prepare_album_starts().await.unwrap();
    let before = app.nextcloud.downloads();
    app.service.prepare_album_starts().await.unwrap();
    assert_eq!(app.nextcloud.downloads(), before);
}

#[tokio::test]
async fn small_song_gets_no_saved_start() {
    let app = App::ready().await;
    app.add_song(titled("A")).await;
    let before = app.nextcloud.downloads();
    app.service.prepare_album_starts().await.unwrap();
    assert_eq!(app.nextcloud.downloads(), before);
}

#[tokio::test]
async fn only_the_first_song_of_an_album_gets_a_saved_start() {
    let app = App::ready().await;
    app.nextcloud.put("Music/Album/1.flac", flac(&[("TITLE", "A"), ("TRACKNUMBER", "1")], 60));
    let second = flac(&[("TITLE", "B"), ("TRACKNUMBER", "2")], 60);
    app.nextcloud.put("Music/Album/2.flac", lengthened(second));
    app.scan().await;
    let before = app.nextcloud.downloads();
    app.service.prepare_album_starts().await.unwrap();
    assert_eq!(app.nextcloud.downloads(), before);
}
