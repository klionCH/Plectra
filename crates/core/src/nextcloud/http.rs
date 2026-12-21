use std::time::Duration;

use reqwest::{Client, RequestBuilder, Response, StatusCode};

use super::tls::{self, RefusedCertificate};
use crate::{Error, Result};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Limits the wait for the next piece of data, so long songs are not cut off.
const READ_TIMEOUT: Duration = Duration::from_secs(30);
/// Shown by Nextcloud in the list of connected devices.
const DEVICE_NAME: &str = "Music Player";

/// Sends requests and turns every failure into an error the user can act on.
#[derive(Clone)]
pub struct HttpClient {
    client: Client,
    refused_certificate: RefusedCertificate,
}

impl HttpClient {
    pub fn new(approved_certificate: Option<String>) -> Result<Self> {
        let refused_certificate = RefusedCertificate::default();
        let tls = tls::client_config(approved_certificate, refused_certificate.clone())?;
        let client = Client::builder()
            .tls_backend_preconfigured(tls)
            .user_agent(DEVICE_NAME)
            .connect_timeout(CONNECT_TIMEOUT)
            .read_timeout(READ_TIMEOUT)
            .build()
            .map_err(|cause| Error::Internal(cause.into()))?;
        Ok(Self { client, refused_certificate })
    }

    pub fn requests(&self) -> &Client {
        &self.client
    }

    /// Returns any answer, including failed ones.
    pub async fn send_unchecked(&self, request: RequestBuilder) -> Result<Response> {
        request.send().await.map_err(|cause| self.connection_error(cause))
    }

    /// Returns only successful answers.
    pub async fn send(&self, request: RequestBuilder) -> Result<Response> {
        let response = self.send_unchecked(request).await?;
        match response.status() {
            status if status.is_success() => Ok(response),
            StatusCode::UNAUTHORIZED => Err(Error::Unauthorized),
            status => Err(Error::Server { status: status.as_u16() }),
        }
    }

    fn connection_error(&self, cause: reqwest::Error) -> Error {
        let refused = self.refused_certificate.lock().expect("certificate lock poisoned").take();
        match refused {
            Some(fingerprint) => Error::UntrustedCertificate { fingerprint },
            None => Error::Unreachable(cause.without_url()),
        }
    }
}
