use std::ops::RangeInclusive;

use percent_encoding::percent_decode_str;
use reqwest::{
    Method, RequestBuilder, Response, StatusCode,
    header::{ETAG, HeaderName, HeaderValue, IF_MATCH, IF_NONE_MATCH, RANGE},
};
use url::Url;

use super::HttpClient;
use crate::{Error, Result};

const LIST_REQUEST: &str = r#"<?xml version="1.0"?>
<d:propfind xmlns:d="DAV:"><d:prop><d:getetag/><d:resourcetype/><d:getcontentlength/></d:prop></d:propfind>"#;

#[derive(Clone)]
pub struct Account {
    pub server: Url,
    pub login_name: String,
    pub user_id: String,
    pub app_password: String,
}

/// Reads and writes one user's files. Paths are plain text, relative to the user's root folder.
#[derive(Clone)]
pub struct NextcloudClient {
    http: HttpClient,
    account: Account,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub path: String,
    pub etag: String,
    pub kind: EntryKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EntryKind {
    Folder,
    File { size: u64 },
}

impl Entry {
    pub fn is_file(&self) -> bool {
        matches!(self.kind, EntryKind::File { .. })
    }
}

/// Nextcloud checks this itself, so nothing can change between the check and the upload.
#[derive(Debug, Clone, Copy)]
pub enum WriteCondition<'a> {
    New,
    Unchanged(&'a str),
}

pub struct FolderListing {
    pub folder: Entry,
    pub children: Vec<Entry>,
}

impl NextcloudClient {
    pub fn new(http: HttpClient, account: Account) -> Self {
        Self { http, account }
    }

    /// The login name can be an email address, but file addresses need the user's id.
    pub async fn fetch_user_id(&self) -> Result<String> {
        let request = self.api_request(Method::GET, "ocs/v2.php/cloud/user?format=json")?;
        let answer: serde_json::Value =
            self.http.send(request).await?.json().await.map_err(Error::unexpected)?;
        answer["ocs"]["data"]["id"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| Error::unexpected("the answer has no user id"))
    }

    pub async fn revoke_app_password(&self) -> Result<()> {
        let request = self.api_request(Method::DELETE, "ocs/v2.php/core/apppassword")?;
        self.http.send(request).await.map(drop)
    }

    pub async fn list_folder(&self, path: &str) -> Result<FolderListing> {
        let request =
            self.file_request(webdav("PROPFIND"), path)?.header("Depth", "1").body(LIST_REQUEST);
        let response = self.http.send(request).await.map_err(|error| name_missing(error, path))?;
        let xml = response.text().await.map_err(|cause| Error::Unreachable(cause.without_url()))?;
        self.parse_listing(&xml, path)
    }

    pub async fn read_range(&self, path: &str, range: RangeInclusive<u64>) -> Result<Vec<u8>> {
        let header = format!("bytes={}-{}", range.start(), range.end());
        let request = self.file_request(Method::GET, path)?.header(RANGE, header);
        let response = self.http.send(request).await.map_err(|error| name_missing(error, path))?;
        if response.status() != StatusCode::PARTIAL_CONTENT {
            return Err(Error::unexpected("the server ignored the requested range"));
        }
        let bytes =
            response.bytes().await.map_err(|cause| Error::Unreachable(cause.without_url()))?;
        Ok(bytes.into())
    }

    /// Returns Nextcloud's answer unchanged, so the player sees the real range headers.
    pub async fn open(&self, path: &str, range: Option<&HeaderValue>) -> Result<Response> {
        let mut request = self.file_request(Method::GET, path)?;
        if let Some(range) = range {
            request = request.header(RANGE, range);
        }
        self.http.send_unchecked(request).await
    }

    pub async fn download(&self, path: &str) -> Result<Vec<u8>> {
        let request = self.file_request(Method::GET, path)?;
        let response = self.http.send(request).await.map_err(|error| name_missing(error, path))?;
        let bytes =
            response.bytes().await.map_err(|cause| Error::Unreachable(cause.without_url()))?;
        Ok(bytes.into())
    }

    /// Returns the new ETag.
    pub async fn upload(
        &self,
        path: &str,
        content: Vec<u8>,
        condition: WriteCondition<'_>,
    ) -> Result<String> {
        let (header, value) = match condition {
            WriteCondition::New => (IF_NONE_MATCH, "*"),
            WriteCondition::Unchanged(etag) => (IF_MATCH, etag),
        };
        let request = self.file_request(Method::PUT, path)?.header(header, value).body(content);
        let response = self.http.send(request).await.map_err(name_conflict)?;
        // Without an ETag, the file counts as changed and is read again by the next refresh.
        let etag = response.headers().get(ETAG).and_then(|etag| etag.to_str().ok());
        Ok(etag.unwrap_or_default().to_owned())
    }

    /// Does nothing if the folder already exists.
    pub async fn create_folder(&self, path: &str) -> Result<()> {
        let request = self.file_request(webdav("MKCOL"), path)?;
        match self.http.send(request).await {
            Err(Error::Server { status: 405 }) => Ok(()),
            result => result.map(drop),
        }
    }

    /// Never replaces a file that already has the new name.
    pub async fn rename(&self, from: &str, to: &str) -> Result<()> {
        let request = self
            .file_request(webdav("MOVE"), from)?
            .header(HeaderName::from_static("destination"), self.file_url(to)?.as_str())
            .header(HeaderName::from_static("overwrite"), "F");
        let result = self.http.send(request).await.map(drop);
        result.map_err(|error| name_conflict(name_missing(error, from)))
    }

    pub async fn delete(&self, path: &str, etag: &str) -> Result<()> {
        let request = self.file_request(Method::DELETE, path)?.header(IF_MATCH, etag);
        self.http.send(request).await.map(drop).map_err(name_conflict)
    }

    fn api_request(&self, method: Method, address: &str) -> Result<RequestBuilder> {
        let url = self.account.server.join(address).map_err(Error::unexpected)?;
        Ok(self.signed_request(method, url).header("OCS-APIRequest", "true"))
    }

    fn file_request(&self, method: Method, path: &str) -> Result<RequestBuilder> {
        Ok(self.signed_request(method, self.file_url(path)?))
    }

    fn file_url(&self, path: &str) -> Result<Url> {
        let mut url = self.account.server.clone();
        url.path_segments_mut()
            .map_err(|()| Error::InvalidAddress)?
            .pop_if_empty()
            .extend(["remote.php", "dav", "files", &self.account.user_id])
            .extend(path.split('/').filter(|name| !name.is_empty()));
        Ok(url)
    }

    fn signed_request(&self, method: Method, url: Url) -> RequestBuilder {
        self.http
            .requests()
            .request(method, url)
            .basic_auth(&self.account.login_name, Some(&self.account.app_password))
    }

    fn parse_listing(&self, xml: &str, path: &str) -> Result<FolderListing> {
        let document = roxmltree::Document::parse(xml).map_err(Error::unexpected)?;
        let entries: Vec<Entry> = document
            .descendants()
            .filter(|node| node.has_tag_name(("DAV:", "response")))
            .map(|response| self.parse_entry(response))
            .collect::<Result<_>>()?;
        let (folders, children): (Vec<_>, Vec<_>) =
            entries.into_iter().partition(|entry| entry.path == path);
        let folder = folders
            .into_iter()
            .next()
            .ok_or_else(|| Error::unexpected("the listing does not contain the folder itself"))?;
        Ok(FolderListing { folder, children })
    }

    fn parse_entry(&self, response: roxmltree::Node) -> Result<Entry> {
        let text = |name| {
            response
                .descendants()
                .find(|node| node.has_tag_name(("DAV:", name)))
                .and_then(|node| node.text())
        };
        let href = text("href").ok_or_else(|| Error::unexpected("an entry has no address"))?;
        let is_folder =
            response.descendants().any(|node| node.has_tag_name(("DAV:", "collection")));
        let kind = if is_folder {
            EntryKind::Folder
        } else {
            let size = text("getcontentlength").and_then(|size| size.parse().ok());
            EntryKind::File { size: size.unwrap_or(0) }
        };
        Ok(Entry {
            path: self.path_from_href(href)?,
            etag: text("getetag").unwrap_or_default().to_owned(),
            kind,
        })
    }

    fn path_from_href(&self, href: &str) -> Result<String> {
        let decoded = percent_decode_str(href).decode_utf8().map_err(Error::unexpected)?;
        let root = format!("/remote.php/dav/files/{}", self.account.user_id);
        decoded
            .split_once(&root)
            .map(|(_, path)| path.trim_matches('/').to_owned())
            .ok_or_else(|| Error::unexpected("an entry is outside the user's files"))
    }
}

fn webdav(method: &str) -> Method {
    Method::from_bytes(method.as_bytes()).expect("WebDAV methods are valid")
}

fn name_conflict(error: Error) -> Error {
    match error {
        Error::Server { status: 412 } => Error::Conflict,
        other => other,
    }
}

fn name_missing(error: Error, path: &str) -> Error {
    match error {
        Error::Server { status: 404 } => Error::NotFound { path: path.to_owned() },
        other => other,
    }
}
