//! Looks up lyrics on LRCLIB (lrclib.net) for songs that have none in their tags.

use std::time::Duration;

use serde::Deserialize;
use url::Url;

use crate::{Error, Result, nextcloud::HttpClient};

pub const LRCLIB_ADDRESS: &str = "https://lrclib.net";

/// A song may differ this much from the recording the lyrics were timed for.
const MAX_SECONDS_APART: f64 = 2.0;
const LOOKUP_TIMEOUT: Duration = Duration::from_secs(15);

pub struct LyricsLookup {
    http: HttpClient,
    search: Url,
}

/// What LRCLIB needs to find a song.
pub struct SongQuery<'a> {
    pub artist: &'a str,
    pub title: &'a str,
    pub seconds: Option<u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    duration: Option<f64>,
    #[serde(default)]
    instrumental: bool,
    plain_lyrics: Option<String>,
    synced_lyrics: Option<String>,
}

impl LyricsLookup {
    pub fn new(address: &Url) -> Result<Self> {
        let search = address.join("api/search").map_err(|cause| Error::Internal(cause.into()))?;
        Ok(Self { http: HttpClient::new(None)?, search })
    }

    /// Prefers lyrics with times, so they can follow the music. Returns `None` if nothing fits.
    pub async fn find(&self, song: &SongQuery<'_>) -> Result<Option<String>> {
        let records =
            self.search(song).await.map_err(|cause| Error::LyricsLookup(cause.without_url()))?;
        let fitting = || records.iter().filter(|record| fits(record, song.seconds));
        let timed = fitting().find_map(|record| with_text(&record.synced_lyrics));
        Ok(timed.or_else(|| fitting().find_map(|record| with_text(&record.plain_lyrics))))
    }

    async fn search(&self, song: &SongQuery<'_>) -> reqwest::Result<Vec<Record>> {
        let mut address = self.search.clone();
        address
            .query_pairs_mut()
            .append_pair("track_name", song.title)
            .append_pair("artist_name", song.artist);
        let request = self.http.requests().get(address).timeout(LOOKUP_TIMEOUT);
        request.send().await?.error_for_status()?.json().await
    }
}

fn fits(record: &Record, seconds: Option<u32>) -> bool {
    let is_same_length = match (record.duration, seconds) {
        (Some(duration), Some(seconds)) => {
            (duration - f64::from(seconds)).abs() <= MAX_SECONDS_APART
        }
        _ => true,
    };
    !record.instrumental && is_same_length
}

fn with_text(lyrics: &Option<String>) -> Option<String> {
    lyrics.as_ref().filter(|text| !text.trim().is_empty()).cloned()
}
