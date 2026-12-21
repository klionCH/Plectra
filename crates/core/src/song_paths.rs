//! Connects the paths in a playlist with the songs in the library.

use std::collections::HashMap;

use crate::albums::StoredSong;

/// Enough to tell "Album/01.flac" from the "01.flac" of every other album.
const NAMES_THAT_MUST_MATCH: usize = 2;

pub struct SongPaths<'a> {
    by_path: HashMap<&'a str, &'a StoredSong>,
    by_file_name: HashMap<String, Vec<&'a StoredSong>>,
}

impl<'a> SongPaths<'a> {
    pub fn new(songs: &'a [StoredSong]) -> Self {
        let mut by_file_name: HashMap<String, Vec<&StoredSong>> = HashMap::new();
        for song in songs {
            by_file_name.entry(names_from_end(&song.path).remove(0)).or_default().push(song);
        }
        Self {
            by_path: songs.iter().map(|song| (song.path.as_str(), song)).collect(),
            by_file_name,
        }
    }

    /// Finds the song at exactly this place.
    pub fn at(&self, folder: &str, location: &str) -> Option<&'a StoredSong> {
        self.by_path.get(resolve(folder, location)?.as_str()).copied()
    }

    /// Finds a song whose path ends alike, for playlists made on another device. Returns nothing
    /// if several songs fit equally well, because a missing song is better than a wrong one.
    pub fn like(&self, location: &str) -> Option<&'a StoredSong> {
        let wanted = names_from_end(location);
        let matching_names = |song: &StoredSong| {
            let names = names_from_end(&song.path);
            names.iter().zip(&wanted).take_while(|(name, wanted)| name == wanted).count()
        };
        let candidates = self.by_file_name.get(wanted.first()?)?;
        let best = candidates.iter().map(|song| matching_names(song)).max()?;
        let mut fitting = candidates.iter().filter(|song| matching_names(song) == best);
        let song = fitting.next()?;
        let is_only_one = fitting.next().is_none();
        (is_only_one && best >= wanted.len().min(NAMES_THAT_MUST_MATCH)).then_some(*song)
    }
}

/// Returns the way from a folder to a file, such as `../Music/a.flac`.
pub fn relative_path(folder: &str, path: &str) -> String {
    let from: Vec<&str> = names(folder).collect();
    let to: Vec<&str> = names(path).collect();
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut way = vec![".."; from.len() - shared];
    if way.is_empty() {
        // Without this, a file name starting with # would be read as a comment.
        way.push(".");
    }
    way.extend(&to[shared..]);
    way.join("/")
}

/// Returns `None` for paths that lead out of the user's files.
fn resolve(folder: &str, location: &str) -> Option<String> {
    let location = location.replace('\\', "/");
    let start = if location.starts_with('/') { "" } else { folder };
    let mut path: Vec<&str> = names(start).collect();
    for name in names(&location) {
        match name {
            "." => {}
            ".." => drop(path.pop()?),
            name => path.push(name),
        }
    }
    Some(path.join("/"))
}

fn names(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|name| !name.is_empty())
}

/// The file name comes first, then its folder and so on. Upper and lower case count as the same.
fn names_from_end(path: &str) -> Vec<String> {
    path.rsplit(['/', '\\'])
        .filter(|name| !matches!(*name, "" | "." | ".."))
        .map(str::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tags::Tags;

    fn songs(paths: &[&str]) -> Vec<StoredSong> {
        let song = |(id, path): (usize, &&str)| StoredSong {
            id: id as i64,
            path: (*path).into(),
            title: String::new(),
            tags: Tags::default(),
        };
        paths.iter().enumerate().map(song).collect()
    }

    fn similar(paths: &[&str], location: &str) -> Option<i64> {
        SongPaths::new(&songs(paths)).like(location).map(|song| song.id)
    }

    fn exact(path: &str, location: &str) -> bool {
        SongPaths::new(&songs(&[path])).at("Playlists", location).is_some()
    }

    #[test]
    fn path_leads_out_of_the_playlist_folder() {
        assert_eq!(relative_path("Playlists", "Music/Käfer/#1.flac"), "../Music/Käfer/#1.flac");
    }

    #[test]
    fn path_inside_the_same_folder_starts_with_a_dot() {
        assert_eq!(relative_path("Playlists", "Playlists/#1.flac"), "./#1.flac");
    }

    #[test]
    fn written_path_is_found_again() {
        let path = "Meine Musik/50% #1 🎵/ä ö.flac";
        assert!(exact(path, &relative_path("Playlists", path)));
    }

    #[test]
    fn backslashes_are_understood() {
        assert!(exact("Music/A/1.flac", r"..\Music\A\1.flac"));
    }

    #[test]
    fn path_out_of_the_users_files_finds_nothing() {
        assert!(!exact("Music/A/1.flac", "../../Music/A/1.flac"));
    }

    #[test]
    fn song_from_another_device_is_found_by_its_last_folders() {
        assert_eq!(similar(&["M/A/X/1.flac", "M/B/X/1.flac"], r"D:\Musik\b\x\1.FLAC"), Some(1));
    }

    #[test]
    fn unclear_match_finds_nothing() {
        assert_eq!(similar(&["M/A/X/1.flac", "M/B/X/1.flac"], "X/1.flac"), None);
    }

    #[test]
    fn same_file_name_in_another_folder_is_not_enough() {
        assert_eq!(similar(&["M/A/X/1.flac"], "Y/1.flac"), None);
    }

    #[test]
    fn file_name_alone_is_enough_if_nothing_else_is_known() {
        assert_eq!(similar(&["M/A/X/Bus.flac"], "Bus.flac"), Some(0));
    }
}
