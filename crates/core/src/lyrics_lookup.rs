//! Looks up lyrics on LRCLIB (lrclib.net) for songs that have none in their tags.

use std::time::Duration;

use serde::Deserialize;
use url::Url;

use crate::{Error, Lyrics, Result, nextcloud::HttpClient};

pub const LRCLIB_ADDRESS: &str = "https://lrclib.net";
/// Raise this when the choice of lyrics changes: songs looked up before are looked up again.
pub const LOOKUP_VERSION: u32 = 2;

/// A song may differ this much from the recording the lyrics were timed for.
const MAX_SECONDS_APART: f64 = 2.0;
const LOOKUP_TIMEOUT: Duration = Duration::from_secs(15);
/// Enough lines to compare how versions are timed, without letting extra lines at the end count.
const COMPARED_LINES: usize = 20;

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
        let fitting: Vec<&Record> =
            records.iter().filter(|record| fits(record, song.seconds)).collect();
        let timed = fitting.iter().filter_map(|record| TimedVersion::of(record, song.seconds));
        let best_timed = most_agreed(&timed.collect::<Vec<_>>());
        Ok(best_timed.or_else(|| fitting.iter().find_map(|record| with_text(&record.plain_lyrics))))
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

/// One upload of timed lyrics. Uploads of the same song are often timed differently.
struct TimedVersion {
    seconds_apart: u32,
    times: Vec<f64>,
    text: String,
}

impl TimedVersion {
    fn of(record: &Record, seconds: Option<u32>) -> Option<Self> {
        let text = with_text(&record.synced_lyrics)?;
        let seconds_apart = match (record.duration, seconds) {
            (Some(duration), Some(seconds)) => (duration - f64::from(seconds)).abs().round() as u32,
            _ => 0,
        };
        Some(Self { seconds_apart, times: Lyrics::parse(&text).line_times(), text })
    }

    /// How far its lines typically start from those of another version.
    fn distance(&self, other: &Self) -> f64 {
        let pairs = self.times.iter().zip(&other.times).take(COMPARED_LINES);
        median(pairs.map(|(one, another)| (one - another).abs()).collect())
    }
}

/// Of the versions closest in length, the one whose timing most others agree with. A single
/// carelessly timed upload then cannot win just by being listed first.
fn most_agreed(versions: &[TimedVersion]) -> Option<String> {
    let closest = versions.iter().map(|version| version.seconds_apart).min()?;
    let disagreement = |version: &TimedVersion| {
        let others = versions.iter().filter(|other| !std::ptr::eq(*other, version));
        median(others.map(|other| version.distance(other)).collect())
    };
    versions
        .iter()
        .filter(|version| version.seconds_apart == closest)
        .min_by(|one, other| disagreement(one).total_cmp(&disagreement(other)))
        .map(|version| version.text.clone())
}

/// Nothing to compare counts as no agreement at all.
fn median(mut values: Vec<f64>) -> f64 {
    if values.is_empty() {
        return f64::INFINITY;
    }
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len().is_multiple_of(2) {
        (values[middle - 1] + values[middle]) / 2.0
    } else {
        values[middle]
    }
}

fn with_text(lyrics: &Option<String>) -> Option<String> {
    lyrics.as_ref().filter(|text| !text.trim().is_empty()).cloned()
}
