//! The only place that knows how the HiBy R1 finds songs in a playlist.
//!
//! Read from a playlist the R1 wrote itself: one absolute path per line, `\` between names,
//! line feeds, no byte order mark, no `#EXTM3U`. How it reads umlauts is not tested yet; UTF-8
//! is assumed. The music folder on the card has the same folders as the one on Nextcloud.

/// Where the music folder on Nextcloud is on the R1's memory card, which it calls `a:`.
const MUSIC_ON_CARD: &str = "a:\\Music";
const SEPARATOR: &str = "\\";
const LINE_END: &str = "\n";

/// `songs` are paths on Nextcloud, inside `music_folder`.
pub fn playlist<'a>(songs: impl IntoIterator<Item = &'a str>, music_folder: &str) -> String {
    songs.into_iter().map(|song| on_card(song, music_folder) + LINE_END).collect()
}

fn on_card(song: &str, music_folder: &str) -> String {
    let inside_folder = song.strip_prefix(music_folder).and_then(|rest| rest.strip_prefix('/'));
    let names = inside_folder.unwrap_or(song).split('/');
    [MUSIC_ON_CARD].into_iter().chain(names).collect::<Vec<_>>().join(SEPARATOR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playlist_has_one_card_path_per_line() {
        let songs = ["Music/Toto/Toto IV/10 - Africa.flac", "Music/Falco/Falco 3/05. Jeanny.flac"];
        let expected = "a:\\Music\\Toto\\Toto IV\\10 - Africa.flac\n\
                        a:\\Music\\Falco\\Falco 3\\05. Jeanny.flac\n";
        assert_eq!(playlist(songs, "Music"), expected);
    }

    #[test]
    fn empty_playlist_is_an_empty_file() {
        assert_eq!(playlist([], "Music"), "");
    }

    #[test]
    fn deeper_music_folder_is_left_out() {
        assert_eq!(
            playlist(["Media/Music/Falco/Jeanny.flac"], "Media/Music"),
            "a:\\Music\\Falco\\Jeanny.flac\n"
        );
    }

    #[test]
    fn whole_path_is_kept_when_the_music_folder_is_everything() {
        assert_eq!(playlist(["Falco/Jeanny.flac"], ""), "a:\\Music\\Falco\\Jeanny.flac\n");
    }

    #[test]
    fn folder_with_a_similar_name_is_not_taken_for_the_music_folder() {
        assert_eq!(playlist(["Musical/Cats.mp3"], "Music"), "a:\\Music\\Musical\\Cats.mp3\n");
    }

    #[test]
    fn unusual_names_are_written_as_they_are() {
        let songs = ["Music/Männer #1/100% 🎵/Größe.flac"];
        assert_eq!(playlist(songs, "Music"), "a:\\Music\\Männer #1\\100% 🎵\\Größe.flac\n");
    }
}
