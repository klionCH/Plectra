use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    pub id: i64,
    pub album_id: i64,
    pub title: String,
    pub artist: Option<String>,
    pub track: Option<u32>,
    pub seconds: Option<u32>,
}

/// `id` is also the id of one of its songs, whose cover stands for the whole album.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Album {
    pub id: i64,
    pub title: String,
    pub artist: Option<String>,
}

/// Songs are in playing order: by artist, album, disc and track.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct LibraryContent {
    pub albums: Vec<Album>,
    pub songs: Vec<Song>,
}
