mod support;

use std::sync::Arc;

use plectra_core::{Error, MusicService, Playlist, PlaylistConflict, PlaylistEntry, SyncReport};
use support::{MemoryKeychain, MockLyrics, MockNextcloud, flac};
use tempfile::TempDir;

const FILE: &str = "Playlists/Mix.m3u8";

struct App {
    nextcloud: MockNextcloud,
    lyrics: MockLyrics,
    keychain: Arc<MemoryKeychain>,
    folder: TempDir,
    service: MusicService,
}

impl App {
    /// The library has the songs "a" and "b" by Käfer.
    async fn ready() -> Self {
        let nextcloud = MockNextcloud::start().await;
        for title in ["a", "b"] {
            let song = flac(&[("TITLE", title), ("ARTIST", "Käfer")], 60);
            nextcloud.put(&format!("Music/Größe #1/{title}.flac"), song);
        }
        let folder = tempfile::tempdir().unwrap();
        let keychain = Arc::new(MemoryKeychain::default());
        let lyrics = MockLyrics::start().await;
        let service =
            MusicService::open(folder.path(), keychain.clone(), &lyrics.address()).await.unwrap();
        service.start_sign_in(&nextcloud.address(), None).await.unwrap();
        nextcloud.approve_sign_in();
        service.finish_sign_in().await.unwrap();
        service.choose_folder("Music").await.unwrap();
        service.scan(|_| {}).await.unwrap();
        Self { nextcloud, lyrics, keychain, folder, service }
    }

    fn song(&self, title: &str) -> i64 {
        let songs = self.service.library().unwrap().songs;
        songs.into_iter().find(|song| song.title == title).unwrap().id
    }

    /// A playlist called "Mix" with the songs "a" and "b", already on Nextcloud.
    async fn mix(&self) -> Playlist {
        let songs = [self.song("a"), self.song("b")];
        let playlist = self.service.create_playlist("Mix", &songs).unwrap();
        self.sync().await;
        playlist
    }

    async fn sync(&self) -> SyncReport {
        self.service.sync_playlists().await.unwrap()
    }

    async fn refreshed(&self) -> Vec<Playlist> {
        self.sync().await;
        self.service.playlists().unwrap()
    }

    /// "Mix" is emptied here and gets another song somewhere else.
    async fn with_conflict() -> Self {
        let app = Self::ready().await;
        let mix = app.mix().await;
        app.service.save_playlist(&mix.file, &mix.version, &[]).unwrap();
        app.nextcloud.put(FILE, "elsewhere.mp3\n");
        app
    }

    fn import(&self, content: &str) -> Playlist {
        self.service.import_playlist("Old.m3u", content.as_bytes()).unwrap()
    }
}

fn songs(playlist: &Playlist) -> Vec<Option<i64>> {
    playlist.entries.iter().map(|item| item.song_id).collect()
}

fn entries(playlist: &Playlist) -> Vec<PlaylistEntry> {
    playlist.entries.iter().map(|item| item.entry.clone()).collect()
}

fn names(playlists: &[Playlist]) -> Vec<&str> {
    playlists.iter().map(|playlist| playlist.name.as_str()).collect()
}

#[tokio::test]
async fn new_playlist_is_written_to_nextcloud() {
    let app = App::ready().await;
    app.mix().await;
    let expected = "#EXTM3U\n#EXTINF:60,Käfer - a\n../Music/Größe #1/a.flac\n\
                    #EXTINF:60,Käfer - b\n../Music/Größe #1/b.flac\n";
    assert_eq!(app.nextcloud.text(FILE).unwrap(), expected);
}

#[tokio::test]
async fn new_playlist_knows_its_songs() {
    let app = App::ready().await;
    assert_eq!(songs(&app.mix().await), [Some(app.song("a")), Some(app.song("b"))]);
}

#[tokio::test]
async fn unusual_names_can_be_used() {
    let app = App::ready().await;
    app.service.create_playlist("Größe 100% #1 🎵", &[]).unwrap();
    assert_eq!(names(&app.refreshed().await), ["Größe 100% #1 🎵"]);
}

#[tokio::test]
async fn name_is_taken_whatever_the_case() {
    let app = App::ready().await;
    app.mix().await;
    let result = app.service.create_playlist("mix", &[]);
    assert!(matches!(result, Err(Error::PlaylistExists { .. })));
}

#[tokio::test]
async fn songs_are_added_at_the_end() {
    let app = App::ready().await;
    app.service.create_playlist("Mix", &[app.song("b")]).unwrap();
    let playlist = app.service.add_to_playlist("Mix.m3u8", &[app.song("a")]).unwrap();
    assert_eq!(songs(&playlist), [Some(app.song("b")), Some(app.song("a"))]);
}

#[tokio::test]
async fn new_order_is_saved() {
    let app = App::ready().await;
    let mix = app.mix().await;
    let reversed: Vec<_> = entries(&mix).into_iter().rev().collect();
    app.service.save_playlist(&mix.file, &mix.version, &reversed).unwrap();
    assert_eq!(songs(&app.refreshed().await[0]), [Some(app.song("b")), Some(app.song("a"))]);
}

#[tokio::test]
async fn saving_twice_in_a_row_works() {
    let app = App::ready().await;
    let mix = app.mix().await;
    let saved = app.service.save_playlist(&mix.file, &mix.version, &[]).unwrap();
    assert!(app.service.save_playlist(&mix.file, &saved.version, &entries(&mix)).is_ok());
}

#[tokio::test]
async fn missing_song_stays_in_the_playlist() {
    let app = App::ready().await;
    app.mix().await;
    app.nextcloud.remove("Music/Größe #1/a.flac");
    app.service.scan(|_| {}).await.unwrap();
    assert_eq!(songs(&app.service.playlists().unwrap()[0]), [None, Some(app.song("b"))]);
}

#[tokio::test]
async fn renamed_playlist_keeps_its_songs() {
    let app = App::ready().await;
    let mix = app.mix().await;
    let renamed = app.service.rename_playlist(&mix.file, "Für später").await.unwrap();
    assert_eq!((renamed.name.as_str(), songs(&renamed)), ("Für später", songs(&mix)));
}

#[tokio::test]
async fn renaming_never_replaces_another_playlist() {
    let app = App::ready().await;
    let mix = app.mix().await;
    app.nextcloud.put("Playlists/Other.m3u8", "x.mp3\n");
    let result = app.service.rename_playlist(&mix.file, "Other").await;
    assert!(matches!(result, Err(Error::PlaylistExists { .. })));
}

#[tokio::test]
async fn name_can_change_from_lower_to_upper_case() {
    let app = App::ready().await;
    let mix = app.mix().await;
    assert_eq!(app.service.rename_playlist(&mix.file, "MIX").await.unwrap().name, "MIX");
}

#[tokio::test]
async fn deleted_playlist_is_gone_from_nextcloud() {
    let app = App::ready().await;
    let mix = app.mix().await;
    app.service.delete_playlist(&mix.file, &mix.version).await.unwrap();
    assert_eq!(app.nextcloud.text(FILE), None);
}

#[tokio::test]
async fn playlist_changed_elsewhere_is_not_deleted() {
    let app = App::ready().await;
    let mix = app.mix().await;
    app.nextcloud.put(FILE, "elsewhere.mp3\n");
    let _ = app.service.delete_playlist(&mix.file, &mix.version).await;
    assert!(app.nextcloud.text(FILE).is_some());
}

#[tokio::test]
async fn only_playlists_can_be_deleted() {
    let app = App::ready().await;
    let result = app.service.delete_playlist("../Music/Größe #1/a.flac", "*").await;
    assert!(matches!(result, Err(Error::PlaylistGone { .. })));
}

#[tokio::test]
async fn playlists_from_other_programs_are_shown() {
    let app = App::ready().await;
    app.nextcloud.put("Playlists/car.m3u", "..\\Music\\Größe #1\\a.flac\r\n");
    app.nextcloud.put("Playlists/notes.txt", "x");
    assert_eq!(songs(&app.refreshed().await[0]), [Some(app.song("a"))]);
}

#[tokio::test]
async fn playlist_deleted_elsewhere_disappears() {
    let app = App::ready().await;
    app.mix().await;
    app.nextcloud.remove(FILE);
    assert!(app.refreshed().await.is_empty());
}

#[tokio::test]
async fn missing_playlists_folder_means_no_playlists() {
    let app = App::ready().await;
    assert!(app.refreshed().await.is_empty());
}

#[tokio::test]
async fn unchanged_playlists_are_not_downloaded_again() {
    let app = App::ready().await;
    app.mix().await;
    let downloads = app.nextcloud.downloads();
    app.refreshed().await;
    assert_eq!(app.nextcloud.downloads(), downloads);
}

#[tokio::test]
async fn playlists_are_shown_without_nextcloud() {
    let app = App::ready().await;
    app.mix().await;
    app.nextcloud.turn_off();
    let _ = app.service.sync_playlists().await;
    assert_eq!(names(&app.service.playlists().unwrap()), ["Mix"]);
}

#[tokio::test]
async fn imported_playlist_finds_its_songs() {
    let app = App::ready().await;
    let playlist = app.import("D:\\Musik\\größe #1\\b.flac\r\nD:\\gone.mp3\r\n");
    assert_eq!(songs(&playlist), [Some(app.song("b")), None]);
}

#[tokio::test]
async fn imported_playlist_gets_a_number_if_its_name_is_taken() {
    let app = App::ready().await;
    app.import("a.flac");
    assert_eq!(app.import("a.flac").name, "Old 2");
}

#[tokio::test]
async fn file_without_songs_is_not_imported() {
    let app = App::ready().await;
    let result = app.service.import_playlist("Old.m3u", b"#EXTM3U\n");
    assert!(matches!(result, Err(Error::NoSongsInFile)));
}

#[tokio::test]
async fn sign_out_forgets_the_playlists() {
    let app = App::ready().await;
    app.mix().await;
    app.service.sign_out().await.unwrap();
    assert!(app.service.playlists().unwrap().is_empty());
}

#[tokio::test]
async fn new_playlist_is_there_without_nextcloud() {
    let app = App::ready().await;
    app.nextcloud.turn_off();
    app.service.create_playlist("Mix", &[app.song("a")]).unwrap();
    assert_eq!(names(&app.service.playlists().unwrap()), ["Mix"]);
}

#[tokio::test]
async fn change_waits_for_nextcloud() {
    let app = App::ready().await;
    app.nextcloud.turn_off();
    app.service.create_playlist("Mix", &[]).unwrap();
    let _ = app.service.sync_playlists().await;
    app.nextcloud.turn_on();
    app.sync().await;
    assert!(app.nextcloud.text(FILE).is_some());
}

#[tokio::test]
async fn waiting_change_survives_a_restart() {
    let app = App::ready().await;
    app.service.create_playlist("Mix", &[]).unwrap();
    let restarted =
        MusicService::open(app.folder.path(), app.keychain.clone(), &app.lyrics.address())
            .await
            .unwrap();
    assert!(!restarted.playlists().unwrap()[0].is_uploaded);
}

#[tokio::test]
async fn uploaded_playlist_is_marked() {
    let app = App::ready().await;
    app.mix().await;
    assert!(app.service.playlists().unwrap()[0].is_uploaded);
}

#[tokio::test]
async fn choosing_another_folder_keeps_waiting_changes() {
    let app = App::ready().await;
    app.service.create_playlist("Mix", &[]).unwrap();
    app.service.choose_folder("").await.unwrap();
    assert_eq!(names(&app.service.playlists().unwrap()), ["Mix"]);
}

#[tokio::test]
async fn old_entries_do_not_replace_newer_ones() {
    let app = App::ready().await;
    let mix = app.mix().await;
    app.nextcloud.put(FILE, "elsewhere.mp3\n");
    app.sync().await;
    let result = app.service.save_playlist(&mix.file, &mix.version, &[]);
    assert!(matches!(result, Err(Error::PlaylistChanged)));
}

#[tokio::test]
async fn conflict_leaves_the_other_version_on_nextcloud() {
    let app = App::with_conflict().await;
    app.sync().await;
    assert_eq!(app.nextcloud.text(FILE).unwrap(), "elsewhere.mp3\n");
}

#[tokio::test]
async fn conflict_uploads_the_version_from_this_device_as_a_copy() {
    let app = App::with_conflict().await;
    app.sync().await;
    assert_eq!(app.nextcloud.text("Playlists/Mix 2.m3u8").unwrap(), "#EXTM3U\n");
}

#[tokio::test]
async fn conflict_is_reported() {
    let app = App::with_conflict().await;
    let expected = PlaylistConflict { name: "Mix".into(), copy: "Mix 2".into() };
    assert_eq!(app.sync().await.conflicts, [expected]);
}

#[tokio::test]
async fn same_new_name_on_both_sides_keeps_both() {
    let app = App::ready().await;
    app.nextcloud.put(FILE, "elsewhere.mp3\n");
    app.service.create_playlist("Mix", &[]).unwrap();
    assert_eq!(names(&app.refreshed().await), ["Mix", "Mix 2"]);
}

#[tokio::test]
async fn upload_whose_answer_was_lost_is_not_a_conflict() {
    let app = App::ready().await;
    app.service.create_playlist("Mix", &[]).unwrap();
    app.nextcloud.put(FILE, "#EXTM3U\n");
    assert_eq!(names(&app.refreshed().await), ["Mix"]);
}

#[tokio::test]
async fn changes_one_after_another_are_not_a_conflict() {
    let app = App::ready().await;
    app.mix().await;
    app.service.add_to_playlist("Mix.m3u8", &[app.song("a")]).unwrap();
    app.sync().await;
    app.service.add_to_playlist("Mix.m3u8", &[app.song("b")]).unwrap();
    assert_eq!(names(&app.refreshed().await), ["Mix"]);
}

#[tokio::test]
async fn changed_playlist_that_was_deleted_elsewhere_is_uploaded_again() {
    let app = App::with_conflict().await;
    app.nextcloud.remove(FILE);
    app.sync().await;
    assert_eq!(app.nextcloud.text(FILE).unwrap(), "#EXTM3U\n");
}

#[tokio::test]
async fn refused_playlist_does_not_hold_up_the_others() {
    let app = App::ready().await;
    app.nextcloud.break_file(FILE);
    app.service.create_playlist("Mix", &[]).unwrap();
    app.service.create_playlist("Other", &[]).unwrap();
    app.sync().await;
    assert!(app.nextcloud.text("Playlists/Other.m3u8").is_some());
}

#[tokio::test]
async fn refused_playlist_is_reported() {
    let app = App::ready().await;
    app.nextcloud.break_file(FILE);
    app.service.create_playlist("Mix", &[]).unwrap();
    assert_eq!(app.sync().await.refused, ["Mix"]);
}

#[tokio::test]
async fn playlist_that_was_never_uploaded_can_be_renamed_without_nextcloud() {
    let app = App::ready().await;
    app.nextcloud.turn_off();
    let playlist = app.service.create_playlist("Mix", &[]).unwrap();
    assert_eq!(app.service.rename_playlist(&playlist.file, "New").await.unwrap().name, "New");
}
