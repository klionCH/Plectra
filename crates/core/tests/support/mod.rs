//! A small Nextcloud stand-in. It keeps its files in memory and accepts one account.
#![allow(dead_code, unused_imports)]

mod flac;
mod memory_keychain;
mod mock_lyrics;
mod tls_listener;

use std::{
    collections::{BTreeMap, BTreeSet, hash_map::DefaultHasher},
    hash::{Hash, Hasher},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

use axum::{
    Router,
    body::{Body, Bytes},
    extract::State,
    http::{HeaderMap, Method, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use percent_encoding::{NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use serde_json::json;
use tokio::net::TcpListener;

pub use flac::{flac, flac_with_cover};
pub use memory_keychain::MemoryKeychain;
pub use mock_lyrics::{LyricsRecord, MockLyrics};
use tls_listener::TlsListener;

/// Differs from the user id on purpose: people can sign in with their email address.
pub const LOGIN_NAME: &str = "mira@example.com";
pub const USER_ID: &str = "mira k";
pub const APP_PASSWORD: &str = "test-app-password";
/// `mira@example.com:test-app-password`
const AUTHORIZATION: &str = "Basic bWlyYUBleGFtcGxlLmNvbTp0ZXN0LWFwcC1wYXNzd29yZA==";
const FILES: &str = "/remote.php/dav/files/";

#[derive(Clone, Default)]
pub struct MockNextcloud {
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Shared {
    address: Mutex<String>,
    files: Mutex<BTreeMap<String, Vec<u8>>>,
    created_folders: Mutex<BTreeSet<String>>,
    is_off: AtomicBool,
    broken_files: Mutex<BTreeSet<String>>,
    approved: AtomicBool,
    password_revoked: AtomicBool,
    listings: AtomicUsize,
    downloads: AtomicUsize,
}

impl MockNextcloud {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        Self::serve_on(listener).await
    }

    pub async fn serve_on(listener: TcpListener) -> Self {
        let mock = Self::default();
        *mock.shared.address.lock().unwrap() = format!("http://{}", listener.local_addr().unwrap());
        let router = mock.router();
        tokio::spawn(async move { axum::serve(listener, router).await });
        mock
    }

    pub async fn start_with_self_signed_certificate() -> Self {
        let listener = TlsListener::bind().await;
        let mock = Self::default();
        *mock.shared.address.lock().unwrap() = format!("https://{}", listener.address());
        let router = mock.router();
        tokio::spawn(async move { axum::serve(listener, router).await });
        mock
    }

    pub fn address(&self) -> String {
        self.shared.address.lock().unwrap().clone()
    }

    /// What the user does in the browser.
    pub fn approve_sign_in(&self) {
        self.shared.approved.store(true, Ordering::SeqCst);
    }

    pub fn revoke_password(&self) {
        self.shared.password_revoked.store(true, Ordering::SeqCst);
    }

    /// Every request fails from now on.
    pub fn turn_off(&self) {
        self.shared.is_off.store(true, Ordering::SeqCst);
    }

    pub fn turn_on(&self) {
        self.shared.is_off.store(false, Ordering::SeqCst);
    }

    pub fn put(&self, path: &str, content: impl Into<Vec<u8>>) {
        self.shared.files.lock().unwrap().insert(path.to_owned(), content.into());
    }

    pub fn text(&self, path: &str) -> Option<String> {
        let files = self.shared.files.lock().unwrap();
        files.get(path).map(|content| String::from_utf8(content.clone()).unwrap())
    }

    pub fn remove(&self, path: &str) {
        self.shared.files.lock().unwrap().remove(path);
    }

    pub fn break_file(&self, path: &str) {
        self.shared.broken_files.lock().unwrap().insert(path.to_owned());
    }

    pub fn repair_file(&self, path: &str) {
        self.shared.broken_files.lock().unwrap().remove(path);
    }

    pub fn listings(&self) -> usize {
        self.shared.listings.load(Ordering::SeqCst)
    }

    pub fn downloads(&self) -> usize {
        self.shared.downloads.load(Ordering::SeqCst)
    }

    fn router(&self) -> Router {
        Router::new().fallback(answer).with_state(self.clone())
    }
}

async fn answer(
    State(mock): State<MockNextcloud>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let path = percent_decode_str(uri.path()).decode_utf8().unwrap().into_owned();
    if mock.shared.is_off.load(Ordering::SeqCst) {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    match path.as_str() {
        "/status.php" => json_answer(json!({ "installed": true })),
        "/index.php/login/v2" => mock.start_login(),
        "/login" => {
            mock.approve_sign_in();
            "Signed in. You can close this page.".into_response()
        }
        "/poll" => mock.poll(),
        _ if !mock.is_authorized(&headers) => StatusCode::UNAUTHORIZED.into_response(),
        "/ocs/v2.php/cloud/user" => json_answer(json!({ "ocs": { "data": { "id": USER_ID } } })),
        "/ocs/v2.php/core/apppassword" if method == Method::DELETE => {
            mock.revoke_password();
            StatusCode::OK.into_response()
        }
        _ => mock.answer_file_request(&method, &path, &headers, body),
    }
}

impl MockNextcloud {
    fn start_login(&self) -> Response {
        let address = self.address();
        json_answer(json!({
            "poll": { "token": "poll-token", "endpoint": format!("{address}/poll") },
            "login": format!("{address}/login"),
        }))
    }

    fn poll(&self) -> Response {
        if !self.shared.approved.load(Ordering::SeqCst) {
            return StatusCode::NOT_FOUND.into_response();
        }
        json_answer(json!({
            "server": self.address(),
            "loginName": LOGIN_NAME,
            "appPassword": APP_PASSWORD,
        }))
    }

    fn is_authorized(&self, headers: &HeaderMap) -> bool {
        !self.shared.password_revoked.load(Ordering::SeqCst)
            && headers.get(header::AUTHORIZATION).is_some_and(|value| value == AUTHORIZATION)
    }

    fn answer_file_request(
        &self,
        method: &Method,
        path: &str,
        headers: &HeaderMap,
        body: Bytes,
    ) -> Response {
        let Some(path) = path.strip_prefix(&format!("{FILES}{USER_ID}")) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let path = path.trim_matches('/');
        match method.as_str() {
            "PROPFIND" => self.list(path),
            "GET" => self.download(path, headers),
            "MKCOL" => self.create_folder(path),
            _ if !self.meets_conditions(path, headers) => {
                StatusCode::PRECONDITION_FAILED.into_response()
            }
            "PUT" => self.upload(path, body),
            "MOVE" => self.rename(path, headers),
            "DELETE" => self.delete(path),
            _ => StatusCode::METHOD_NOT_ALLOWED.into_response(),
        }
    }

    fn meets_conditions(&self, path: &str, headers: &HeaderMap) -> bool {
        let files = self.shared.files.lock().unwrap();
        let current = files.get(path).map(quoted_etag);
        let is_new = !headers.contains_key(header::IF_NONE_MATCH) || current.is_none();
        let expected = headers.get(header::IF_MATCH).map(|etag| etag.to_str().unwrap().to_owned());
        is_new && (expected.is_none() || expected == current)
    }

    fn create_folder(&self, path: &str) -> Response {
        let is_new = !self.has_folder(path);
        self.shared.created_folders.lock().unwrap().insert(path.to_owned());
        if is_new { StatusCode::CREATED } else { StatusCode::METHOD_NOT_ALLOWED }.into_response()
    }

    fn has_folder(&self, path: &str) -> bool {
        let files = self.shared.files.lock().unwrap();
        self.shared.created_folders.lock().unwrap().contains(path)
            || files.keys().any(|file| file.starts_with(&format!("{path}/")))
    }

    fn upload(&self, path: &str, content: Bytes) -> Response {
        if self.shared.broken_files.lock().unwrap().contains(path) {
            return StatusCode::FORBIDDEN.into_response();
        }
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        if !folder.is_empty() && !self.has_folder(folder) {
            return StatusCode::CONFLICT.into_response();
        }
        self.put(path, content.to_vec());
        (StatusCode::CREATED, [(header::ETAG, quoted_etag(&content.to_vec()))]).into_response()
    }

    fn rename(&self, path: &str, headers: &HeaderMap) -> Response {
        let destination = headers["destination"].to_str().unwrap();
        let destination = percent_decode_str(destination).decode_utf8().unwrap().into_owned();
        let (_, target) = destination.split_once(&format!("{FILES}{USER_ID}/")).unwrap();
        let mut files = self.shared.files.lock().unwrap();
        if files.contains_key(target) && headers["overwrite"] == "F" {
            return StatusCode::PRECONDITION_FAILED.into_response();
        }
        let Some(content) = files.remove(path) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        files.insert(target.to_owned(), content);
        StatusCode::CREATED.into_response()
    }

    fn delete(&self, path: &str) -> Response {
        self.remove(path);
        StatusCode::NO_CONTENT.into_response()
    }

    fn list(&self, folder: &str) -> Response {
        self.shared.listings.fetch_add(1, Ordering::SeqCst);
        let exists = folder.is_empty() || self.has_folder(folder);
        let files = self.shared.files.lock().unwrap();
        let prefix = if folder.is_empty() { String::new() } else { format!("{folder}/") };
        let mut folders = BTreeSet::new();
        let mut entries = String::new();
        for (path, content) in files.iter() {
            let Some(rest) = path.strip_prefix(&prefix) else { continue };
            match rest.split_once('/') {
                Some((name, _)) => {
                    folders.insert(format!("{prefix}{name}"));
                }
                None => entries += &file_entry(path, content),
            }
        }
        if !exists {
            return StatusCode::NOT_FOUND.into_response();
        }
        folders.insert(folder.to_owned());
        for path in folders {
            entries += &folder_entry(&path, &files);
        }
        let body = format!(
            r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:">{entries}</d:multistatus>"#
        );
        (StatusCode::MULTI_STATUS, body).into_response()
    }

    fn download(&self, path: &str, headers: &HeaderMap) -> Response {
        self.shared.downloads.fetch_add(1, Ordering::SeqCst);
        if self.shared.broken_files.lock().unwrap().contains(path) {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
        let files = self.shared.files.lock().unwrap();
        let Some(content) = files.get(path) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        let file_type =
            [(header::CONTENT_TYPE, content_type(path)), (header::ACCEPT_RANGES, "bytes")];
        let Some((start, end)) = requested_range(headers, content.len()) else {
            return (file_type, content.clone()).into_response();
        };
        let range = format!("bytes {start}-{end}/{}", content.len());
        let part = content[start..=end].to_vec();
        (StatusCode::PARTIAL_CONTENT, file_type, [(header::CONTENT_RANGE, range)], part)
            .into_response()
    }
}

fn requested_range(headers: &HeaderMap, size: usize) -> Option<(usize, usize)> {
    let range = headers.get(header::RANGE)?.to_str().ok()?.strip_prefix("bytes=")?;
    let (start, end) = range.split_once('-')?;
    let end = end.parse().unwrap_or(size - 1).min(size - 1);
    Some((start.parse().ok()?, end))
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("flac") => "audio/flac",
        Some("mp3") => "audio/mpeg",
        Some("ogg" | "opus") => "audio/ogg",
        _ => "application/octet-stream",
    }
}

fn json_answer(value: serde_json::Value) -> Response {
    ([(header::CONTENT_TYPE, "application/json")], Body::from(value.to_string())).into_response()
}

fn file_entry(path: &str, content: &[u8]) -> String {
    let size =
        format!("<d:getcontentlength>{}</d:getcontentlength><d:resourcetype/>", content.len());
    entry(path, &etag(&content), &size)
}

/// Like Nextcloud, a folder's ETag changes whenever anything below it changes.
fn folder_entry(path: &str, files: &BTreeMap<String, Vec<u8>>) -> String {
    let inside = |file: &str| path.is_empty() || file.starts_with(&format!("{path}/"));
    let content: Vec<_> = files.iter().filter(|(file, _)| inside(file)).collect();
    let kind = "<d:resourcetype><d:collection/></d:resourcetype>";
    entry(&format!("{path}/"), &etag(&content), kind)
}

fn entry(path: &str, etag: &str, properties: &str) -> String {
    let address: Vec<String> = format!("{FILES}{USER_ID}/{path}")
        .split('/')
        .map(|name| utf8_percent_encode(name, NON_ALPHANUMERIC).to_string())
        .collect();
    format!(
        "<d:response><d:href>{}</d:href><d:propstat><d:prop><d:getetag>&quot;{etag}&quot;</d:getetag>\
         {properties}</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>",
        address.join("/")
    )
}

fn quoted_etag(content: &Vec<u8>) -> String {
    format!("\"{}\"", etag(&content))
}

fn etag(content: &impl Hash) -> String {
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}
