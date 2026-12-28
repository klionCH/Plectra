use std::collections::{HashMap, HashSet};

use crate::{
    song::{Album, LibraryContent, Song},
    tags::Tags,
};

const VARIOUS_ARTISTS: &str = "Various artists";

pub struct StoredSong {
    pub id: i64,
    pub path: String,
    pub title: String,
    pub tags: Tags,
}

/// What makes two songs belong together. Without an album artist only the folder can tell two
/// albums with the same name apart.
#[derive(PartialEq, Eq, Hash)]
enum AlbumKey {
    ByArtist { album: String, artist: String },
    ByFolder { album: String, folder: String },
}

impl AlbumKey {
    fn of(song: &StoredSong) -> Self {
        let album = album_title(song).to_lowercase();
        match &song.tags.album_artist {
            Some(artist) => Self::ByArtist { album, artist: artist.to_lowercase() },
            None => Self::ByFolder { album, folder: folder(&song.path).to_owned() },
        }
    }
}

pub fn arrange(songs: Vec<StoredSong>) -> LibraryContent {
    let mut groups: HashMap<AlbumKey, Vec<StoredSong>> = HashMap::new();
    for song in songs {
        groups.entry(AlbumKey::of(&song)).or_default().push(song);
    }
    let mut albums: Vec<(Album, Vec<StoredSong>)> =
        groups.into_values().filter_map(into_album).collect();
    albums.sort_by_cached_key(|(album, _)| {
        let artist = album.artist.as_ref().map(|artist| artist.to_lowercase());
        (artist.is_none(), artist, album.title.to_lowercase(), album.id)
    });
    let mut content = LibraryContent::default();
    for (album, songs) in albums {
        content.songs.extend(songs.into_iter().map(|song| into_song(song, album.id)));
        content.albums.push(album);
    }
    content
}

/// The song each album starts with, in the order of the albums.
pub fn first_songs(content: &LibraryContent) -> Vec<i64> {
    let mut seen_albums = HashSet::new();
    content
        .songs
        .iter()
        .filter(|song| seen_albums.insert(song.album_id))
        .map(|song| song.id)
        .collect()
}

fn into_album(mut songs: Vec<StoredSong>) -> Option<(Album, Vec<StoredSong>)> {
    songs.sort_by(|a, b| {
        let position = |song: &StoredSong| (song.tags.disc, song.tags.track);
        position(a).cmp(&position(b)).then_with(|| a.path.cmp(&b.path))
    });
    let album = Album {
        id: songs.iter().map(|song| song.id).min()?,
        title: album_title(songs.first()?).to_owned(),
        artist: album_artist(&songs),
    };
    Some((album, songs))
}

fn album_artist(songs: &[StoredSong]) -> Option<String> {
    let first = &songs.first()?.tags;
    if first.album_artist.is_some() {
        return first.album_artist.clone();
    }
    let is_same = songs.iter().all(|song| song.tags.artist == first.artist);
    if is_same { first.artist.clone() } else { Some(VARIOUS_ARTISTS.to_owned()) }
}

/// Songs without an album tag are shown under the name of their folder.
fn album_title(song: &StoredSong) -> &str {
    let folder_name = || folder(&song.path).rsplit('/').next().unwrap_or_default();
    song.tags.album.as_deref().unwrap_or_else(folder_name)
}

fn folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

fn into_song(song: StoredSong, album_id: i64) -> Song {
    Song {
        id: song.id,
        album_id,
        title: song.title,
        artist: song.tags.artist,
        track: song.tags.track,
        seconds: song.tags.seconds,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(id: i64, path: &str, artist: &str, album: Option<&str>) -> StoredSong {
        let tags =
            Tags { artist: Some(artist.into()), album: album.map(Into::into), ..Tags::default() };
        StoredSong { id, path: path.into(), title: format!("Song {id}"), tags }
    }

    fn titles(content: &LibraryContent) -> Vec<&str> {
        content.albums.iter().map(|album| album.title.as_str()).collect()
    }

    #[test]
    fn each_album_starts_with_its_first_track() {
        let mut second = song(1, "A/Hits/2.mp3", "A", Some("Hits"));
        let mut first = song(2, "A/Hits/1.mp3", "A", Some("Hits"));
        second.tags.track = Some(2);
        first.tags.track = Some(1);
        assert_eq!(first_songs(&arrange(vec![second, first])), [2]);
    }

    #[test]
    fn every_album_has_a_first_song() {
        let content = arrange(vec![
            song(1, "A/Hits/1.mp3", "A", Some("Hits")),
            song(2, "B/Live/1.mp3", "B", Some("Live")),
            song(3, "B/Live/2.mp3", "B", Some("Live")),
        ]);
        assert_eq!(first_songs(&content), [1, 2]);
    }

    #[test]
    fn same_album_name_in_two_folders_makes_two_albums() {
        let content = arrange(vec![
            song(1, "A/Hits/1.mp3", "A", Some("Greatest Hits")),
            song(2, "B/Hits/1.mp3", "B", Some("Greatest Hits")),
        ]);
        assert_eq!(content.albums.len(), 2);
    }

    #[test]
    fn album_artist_joins_discs_in_different_folders() {
        let mut first = song(1, "X/CD1/1.mp3", "A", Some("Double"));
        let mut second = song(2, "X/CD2/1.mp3", "A feat. B", Some("Double"));
        first.tags.album_artist = Some("A".into());
        second.tags.album_artist = Some("A".into());
        assert_eq!(arrange(vec![first, second]).albums.len(), 1);
    }

    #[test]
    fn mixed_artists_are_named_various() {
        let content = arrange(vec![
            song(1, "Mix/1.mp3", "A", Some("Mix")),
            song(2, "Mix/2.mp3", "B", Some("Mix")),
        ]);
        assert_eq!(content.albums[0].artist.as_deref(), Some("Various artists"));
    }

    #[test]
    fn album_without_a_name_uses_the_folder() {
        assert_eq!(titles(&arrange(vec![song(1, "A/Demos/1.mp3", "A", None)])), ["Demos"]);
    }

    #[test]
    fn albums_are_sorted_by_artist() {
        let content =
            arrange(vec![song(1, "1/1.mp3", "b", Some("X")), song(2, "2/1.mp3", "A", Some("Y"))]);
        assert_eq!(titles(&content), ["Y", "X"]);
    }

    #[test]
    fn songs_follow_disc_then_track() {
        let place = |id, disc, track| {
            let mut song = song(id, &format!("A/{id}.mp3"), "A", Some("X"));
            song.tags.disc = Some(disc);
            song.tags.track = Some(track);
            song
        };
        let content = arrange(vec![place(1, 2, 1), place(2, 1, 2), place(3, 1, 1)]);
        let order: Vec<i64> = content.songs.iter().map(|song| song.id).collect();
        assert_eq!(order, [3, 2, 1]);
    }
}
