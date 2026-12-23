//! A small LRCLIB stand-in that answers searches from records added by the test.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

use axum::{
    Router,
    extract::State,
    http::{StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use plectra_core::Url;
use serde_json::{Value, json};
use tokio::net::TcpListener;

#[derive(Clone, Default)]
pub struct MockLyrics {
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Shared {
    address: Mutex<Option<Url>>,
    records: Mutex<Vec<Value>>,
    searches: AtomicUsize,
    is_off: AtomicBool,
}

/// One song as LRCLIB knows it.
pub struct LyricsRecord<'a> {
    pub artist: &'a str,
    pub title: &'a str,
    pub seconds: f64,
    pub plain: Option<&'a str>,
    pub timed: Option<&'a str>,
    pub is_instrumental: bool,
}

impl MockLyrics {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mock = Self::default();
        let address = format!("http://{}", listener.local_addr().unwrap());
        *mock.shared.address.lock().unwrap() = Some(Url::parse(&address).unwrap());
        let router = Router::new().fallback(answer).with_state(mock.clone());
        tokio::spawn(async move { axum::serve(listener, router).await });
        mock
    }

    pub fn address(&self) -> Url {
        self.shared.address.lock().unwrap().clone().unwrap()
    }

    pub fn add(&self, record: LyricsRecord) {
        self.shared.records.lock().unwrap().push(json!({
            "artistName": record.artist,
            "trackName": record.title,
            "duration": record.seconds,
            "plainLyrics": record.plain,
            "syncedLyrics": record.timed,
            "instrumental": record.is_instrumental,
        }));
    }

    pub fn searches(&self) -> usize {
        self.shared.searches.load(Ordering::SeqCst)
    }

    pub fn turn_off(&self) {
        self.shared.is_off.store(true, Ordering::SeqCst);
    }

    pub fn turn_on(&self) {
        self.shared.is_off.store(false, Ordering::SeqCst);
    }
}

impl<'a> LyricsRecord<'a> {
    /// Plain lyrics of a song that is 60 seconds long.
    pub fn plain(artist: &'a str, title: &'a str, text: &'a str) -> Self {
        Self {
            artist,
            title,
            seconds: 60.0,
            plain: Some(text),
            timed: None,
            is_instrumental: false,
        }
    }
}

async fn answer(State(mock): State<MockLyrics>, uri: Uri) -> Response {
    if mock.shared.is_off.load(Ordering::SeqCst) {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    if uri.path() != "/api/search" {
        return StatusCode::NOT_FOUND.into_response();
    }
    mock.shared.searches.fetch_add(1, Ordering::SeqCst);
    let query = url::form_urlencoded::parse(uri.query().unwrap_or_default().as_bytes());
    let wanted: Vec<(String, String)> = query.into_owned().collect();
    let asked =
        |name: &str| wanted.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone());
    let (title, artist) = (asked("track_name"), asked("artist_name"));
    let records = mock.shared.records.lock().unwrap();
    let found: Vec<&Value> = records
        .iter()
        .filter(|record| {
            Some(record["trackName"].as_str().unwrap()) == title.as_deref()
                && Some(record["artistName"].as_str().unwrap()) == artist.as_deref()
        })
        .collect();
    let body = serde_json::to_string(&found).unwrap();
    ([(header::CONTENT_TYPE, "application/json")], body).into_response()
}
