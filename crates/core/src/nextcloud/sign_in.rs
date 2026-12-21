use std::time::Duration;

use reqwest::StatusCode;
use serde::Deserialize;
use tokio::time;
use url::Url;

use super::HttpClient;
use crate::{Error, Result};

const POLL_INTERVAL: Duration = Duration::from_secs(1);
/// Phones pause the app while the browser is open, which can cut the connection.
const MAX_FAILURES_IN_A_ROW: u32 = 10;
/// Nextcloud forgets an unfinished sign-in after 20 minutes.
const SIGN_IN_LIFETIME: Duration = Duration::from_secs(20 * 60);

/// A Login Flow v2 that waits for the user to approve it in the browser.
pub struct PendingSignIn {
    http: HttpClient,
    pub page: Url,
    poll: Poll,
}

#[derive(Deserialize)]
struct Poll {
    token: String,
    endpoint: Url,
}

#[derive(Deserialize)]
struct StartedFlow {
    poll: Poll,
    login: Url,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPassword {
    pub login_name: String,
    pub app_password: String,
}

/// Checks that a Nextcloud answers at `address` and returns where it really lives.
pub async fn find_server(http: &HttpClient, address: &str) -> Result<Url> {
    let typed = parse_address(address)?;
    let status_page = typed.join("status.php").map_err(|_| Error::InvalidAddress)?;
    let response = http.send_unchecked(http.requests().get(status_page)).await?;
    if !response.status().is_success() {
        return Err(Error::NotNextcloud);
    }
    // Redirects, such as http to https, are followed once here instead of on every request.
    let server = response.url().join(".").map_err(Error::unexpected)?;
    let status: serde_json::Value = response.json().await.map_err(|_| Error::NotNextcloud)?;
    if status.get("installed") == Some(&true.into()) {
        Ok(server)
    } else {
        Err(Error::NotNextcloud)
    }
}

/// Without a scheme the address is taken as https. Falling back to http silently would send the
/// password unencrypted without the user knowing.
fn parse_address(address: &str) -> Result<Url> {
    let address = address.trim().trim_end_matches('/');
    let address = address.strip_suffix("/index.php").unwrap_or(address);
    let with_scheme =
        if address.contains("://") { format!("{address}/") } else { format!("https://{address}/") };
    let url = Url::parse(&with_scheme).map_err(|_| Error::InvalidAddress)?;
    if is_web_address(&url) { Ok(url) } else { Err(Error::InvalidAddress) }
}

fn is_web_address(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https") && url.username().is_empty()
}

impl PendingSignIn {
    pub async fn start(http: HttpClient, server: &Url) -> Result<Self> {
        let endpoint = server.join("index.php/login/v2").map_err(Error::unexpected)?;
        let response = http.send(http.requests().post(endpoint)).await?;
        let flow: StartedFlow = response.json().await.map_err(Error::unexpected)?;
        // The page is handed to the operating system, which would also open other kinds of links.
        if !is_web_address(&flow.login) {
            return Err(Error::unexpected("the sign-in page is not a web address"));
        }
        Ok(Self { http, page: flow.login, poll: flow.poll })
    }

    /// Waits until the user has approved the sign-in in the browser.
    pub async fn finish(&self) -> Result<AppPassword> {
        time::timeout(SIGN_IN_LIFETIME, self.poll_until_approved())
            .await
            .unwrap_or(Err(Error::SignInExpired))
    }

    async fn poll_until_approved(&self) -> Result<AppPassword> {
        let mut failures = 0;
        loop {
            let request = self
                .http
                .requests()
                .post(self.poll.endpoint.clone())
                .form(&[("token", &self.poll.token)]);
            let failure = match self.http.send_unchecked(request).await {
                Ok(response) => match response.status() {
                    StatusCode::OK => return response.json().await.map_err(Error::unexpected),
                    StatusCode::NOT_FOUND => None,
                    status => Some(Error::Server { status: status.as_u16() }),
                },
                Err(error @ Error::Unreachable(_)) => Some(error),
                Err(error) => return Err(error),
            };
            failures = if failure.is_some() { failures + 1 } else { 0 };
            if let Some(error) = failure.filter(|_| failures > MAX_FAILURES_IN_A_ROW) {
                return Err(error);
            }
            time::sleep(POLL_INTERVAL).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_without_scheme_uses_https() {
        assert_eq!(parse_address("cloud.local").unwrap().as_str(), "https://cloud.local/");
    }

    #[test]
    fn plain_http_is_kept_when_typed() {
        assert_eq!(
            parse_address("http://10.0.0.2:8080").unwrap().as_str(),
            "http://10.0.0.2:8080/"
        );
    }

    #[test]
    fn subfolder_is_kept() {
        let address = parse_address(" https://home.local/nextcloud/index.php/ ").unwrap();
        assert_eq!(address.as_str(), "https://home.local/nextcloud/");
    }

    #[test]
    fn other_schemes_are_refused() {
        assert!(matches!(parse_address("file:///etc"), Err(Error::InvalidAddress)));
    }
}
