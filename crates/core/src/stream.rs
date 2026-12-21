use std::{net::Ipv4Addr, path::Path as FilePath, sync::Arc};

use axum::{
    Router,
    body::Body,
    extract::{Path, Request, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use tokio::{net::TcpListener, sync::RwLock};
use tower_http::services::ServeFile;

use crate::{
    Error, Result,
    covers::Covers,
    nextcloud::NextcloudClient,
    songs::{SongFile, Songs},
    tags,
};

/// The address changes with every start of the app, so this never shows an outdated cover for long.
const COVER_LIFETIME: HeaderValue = HeaderValue::from_static("private, max-age=86400");
const COVER_TYPE: HeaderValue = HeaderValue::from_static("image/jpeg");

/// What the interface may load, without it ever seeing the Nextcloud password.
#[derive(Clone)]
pub struct Media {
    pub client: Arc<RwLock<Option<NextcloudClient>>>,
    pub songs: Songs,
    pub covers: Covers,
}

/// Serves `<base>/songs/<id>` and `<base>/covers/<song id>` to this device only.
///
/// The random part of the address keeps other programs and web pages from reading the music.
pub async fn serve(media: Media) -> Result<String> {
    let secret = random_secret()?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.map_err(internal_error)?;
    let port = listener.local_addr().map_err(internal_error)?.port();
    let router = Router::new()
        .route(&format!("/{secret}/songs/{{song}}"), get(answer_song))
        .route(&format!("/{secret}/covers/{{song}}"), get(answer_cover))
        .with_state(media);
    tokio::spawn(async move { axum::serve(listener, router).await });
    Ok(format!("http://{}:{port}/{secret}", Ipv4Addr::LOCALHOST))
}

async fn answer_song(
    State(media): State<Media>,
    Path(song): Path<i64>,
    request: Request,
) -> Response {
    media.song(song, request).await.unwrap_or_else(failure)
}

async fn answer_cover(
    State(media): State<Media>,
    Path(song): Path<i64>,
    request: Request,
) -> Response {
    media.cover(song, request).await.unwrap_or_else(failure)
}

impl Media {
    async fn song(&self, song: i64, request: Request) -> Result<Response> {
        match self.songs.find(song)? {
            SongFile::Saved { file, path } => {
                serve_file(&file, tags::content_type(&path), request).await
            }
            SongFile::Remote(file) => {
                let client = self.client.read().await.clone().ok_or(Error::SignedOut)?;
                self.songs.stream(&client, &file, request.headers().get(header::RANGE)).await
            }
        }
    }

    async fn cover(&self, song: i64, request: Request) -> Result<Response> {
        let client = self.client.read().await.clone();
        let Some(file) = self.covers.find(song, client.as_ref()).await? else {
            return Ok(StatusCode::NOT_FOUND.into_response());
        };
        let mut response = serve_file(&file, COVER_TYPE, request).await?;
        response.headers_mut().insert(header::CACHE_CONTROL, COVER_LIFETIME);
        Ok(response)
    }
}

/// Answers range requests, so seeking works in saved songs too.
async fn serve_file(
    file: &FilePath,
    content_type: HeaderValue,
    request: Request,
) -> Result<Response> {
    let response = ServeFile::new(file).try_call(request).await.map_err(internal_error)?;
    let mut response = response.map(Body::new);
    response.headers_mut().insert(header::CONTENT_TYPE, content_type);
    Ok(response)
}

fn failure(error: Error) -> Response {
    let status = match error {
        Error::NotFound { .. } => StatusCode::NOT_FOUND,
        _ => StatusCode::BAD_GATEWAY,
    };
    status.into_response()
}

fn random_secret() -> Result<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(internal_error)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn internal_error(cause: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Error {
    Error::Internal(cause.into())
}
