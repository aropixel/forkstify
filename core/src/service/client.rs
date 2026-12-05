//! Talking to the service (0040): its address, the tokens kept for the
//! profile, the calls under `/v1` with the frame they need — the bearer
//! token refreshed when it runs out, `Forkstify-Version`, the errors read
//! from `application/problem+json`.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use std::time::Duration;

/// The app's OAuth client on every service (0040).
pub const CLIENT_ID: &str = "forkstify-app";

/// A call that did not go: the HTTP status (0 when the service could not
/// be reached), and why, in words.
#[derive(Debug, Clone, PartialEq)]
pub struct Failed {
    pub status: u16,
    pub why: String,
}

impl From<Failed> for String {
    fn from(failed: Failed) -> String {
        failed.why
    }
}

fn failed(status: u16, why: impl Into<String>) -> Failed {
    Failed { status, why: why.into() }
}

/// What the service's address must look like: HTTPS, or plain HTTP for a
/// development address only (0045, 10). No trailing slash.
pub fn normalize(address: &str) -> Result<String, String> {
    let address = address.trim().trim_end_matches('/');
    let (scheme, rest) = address
        .split_once("://")
        .ok_or_else(|| format!("{address}: an address begins with https://"))?;
    let host = rest.split(['/', ':']).next().unwrap_or("");
    if host.is_empty() {
        return Err(format!("{address}: no host"));
    }
    match scheme {
        "https" => Ok(address.to_string()),
        "http" if development(host) => Ok(address.to_string()),
        "http" => Err(format!("{address}: a service is reached over HTTPS — plain HTTP is for a development address only")),
        _ => Err(format!("{address}: an address begins with https://")),
    }
}

fn development(host: &str) -> bool {
    host == "localhost" || host.ends_with(".local") || host.ends_with(".localhost") || host.starts_with("127.") || host == "[::1]"
}

/// The tokens of the profile's account, in `service.toml` (0045, 7).
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Credentials {
    pub address: String,
    pub access_token: String,
    /// Unix seconds.
    pub expires_at: u64,
    pub refresh_token: String,
}

fn credentials_path() -> PathBuf {
    crate::config::state_dir().join("service.toml")
}

pub fn credentials() -> Option<Credentials> {
    toml::from_str(&std::fs::read_to_string(credentials_path()).ok()?).ok()
}

/// Written readable by its owner only: the refresh token is the account.
pub fn save_credentials(credentials: &Credentials) -> Result<(), String> {
    use std::io::Write;
    #[cfg(unix)]
    use std::os::unix::fs::OpenOptionsExt;
    let path = credentials_path();
    let text = toml::to_string(credentials).map_err(|e| e.to_string())?;
    let partial = path.with_extension("toml.partial");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options.open(&partial).map_err(|e| format!("{}: {e}", partial.display()))?;
    file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    std::fs::rename(&partial, &path).map_err(|e| e.to_string())
}

pub fn forget_credentials() {
    let _ = std::fs::remove_file(credentials_path());
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(60))
        .user_agent(&format!("forkstify/{}", crate::sync::VERSION))
        .build()
}

/// Why a call failed, in words: the problem's `detail` or `title` when the
/// service sent one, the status's meaning for the frame's own refusals.
fn read_failure(error: ureq::Error) -> Failed {
    match error {
        ureq::Error::Status(status, response) => {
            let body: Value = response.into_json().unwrap_or(Value::Null);
            let said = body["detail"].as_str().or(body["title"].as_str()).or(body["error_description"].as_str()).map(String::from);
            let why = match status {
                401 => "signed out by the service — forkstify service sign-in".to_string(),
                426 => "this forkstify is too old for the service — update it".to_string(),
                429 => "the service asks to slow down — the rest goes at the next round".to_string(),
                _ => said.unwrap_or_else(|| format!("the service answered {status}")),
            };
            failed(status, why)
        }
        ureq::Error::Transport(transport) => failed(0, format!("the service is out of reach ({transport})")),
    }
}

/// The token endpoint, for a code or a refresh token. The answer as
/// credentials.
pub fn token(address: &str, form: &[(&str, &str)]) -> Result<Credentials, Failed> {
    let response = agent()
        .post(&format!("{address}/oauth/token"))
        .send_form(form)
        .map_err(read_failure)?;
    let body: Value = response.into_json().map_err(|e| failed(0, format!("the service's answer is unreadable ({e})")))?;
    let field = |name: &str| body[name].as_str().map(String::from).ok_or_else(|| failed(0, format!("no {name} in the service's answer")));
    Ok(Credentials {
        address: address.to_string(),
        access_token: field("access_token")?,
        expires_at: now() + body["expires_in"].as_u64().unwrap_or(3600),
        refresh_token: field("refresh_token")?,
    })
}

/// A signed-in conversation with the service.
pub struct Client {
    credentials: Credentials,
    agent: ureq::Agent,
}

impl Client {
    /// The profile's account. Not signed in, or signed in on another
    /// service than the configuration names: an error that says what to do.
    pub fn open(address: &str) -> Result<Client, String> {
        let credentials = credentials()
            .filter(|c| c.address == address)
            .ok_or_else(|| format!("not signed in to {address} — forkstify service sign-in {address}"))?;
        Ok(Client { credentials, agent: agent() })
    }

    pub fn address(&self) -> &str {
        &self.credentials.address
    }

    fn refresh(&mut self) -> Result<(), Failed> {
        let fresh = token(
            &self.credentials.address,
            &[
                ("grant_type", "refresh_token"),
                ("client_id", CLIENT_ID),
                ("refresh_token", &self.credentials.refresh_token),
            ],
        )
        .map_err(|f| match f.status {
            // a refresh token revoked or expired: the machine was signed out
            400 | 401 => failed(401, "signed out by the service — forkstify service sign-in"),
            _ => f,
        })?;
        save_credentials(&fresh).map_err(|why| failed(0, why))?;
        self.credentials = fresh;
        Ok(())
    }

    /// One call; the token refreshed first when it is about to run out,
    /// and once more if the service still refuses it.
    fn call(&mut self, method: &str, path: &str, body: Option<&Value>) -> Result<ureq::Response, Failed> {
        if self.credentials.expires_at <= now() + 60 {
            self.refresh()?;
        }
        let mut retried = false;
        loop {
            let request = self
                .agent
                .request(method, &format!("{}{path}", self.credentials.address))
                .set("Authorization", &format!("Bearer {}", self.credentials.access_token))
                .set("Forkstify-Version", crate::sync::VERSION)
                .set("Accept", "application/json");
            let result = match body {
                Some(body) => request.send_json(body.clone()),
                None => request.call(),
            };
            match result {
                Ok(response) => return Ok(response),
                Err(ureq::Error::Status(401, _)) if !retried => {
                    retried = true;
                    self.refresh()?;
                }
                Err(error) => return Err(read_failure(error)),
            }
        }
    }

    pub fn json(&mut self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, Failed> {
        let response = self.call(method, path, body)?;
        if response.status() == 204 {
            return Ok(Value::Null);
        }
        response.into_json().map_err(|e| failed(0, format!("the service's answer is unreadable ({e})")))
    }

    pub fn get(&mut self, path: &str) -> Result<Value, Failed> {
        self.json("GET", path, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_http_is_for_development_only() {
        assert_eq!(normalize("https://example.net/").unwrap(), "https://example.net");
        assert_eq!(normalize("http://service.forkstify.local").unwrap(), "http://service.forkstify.local");
        assert_eq!(normalize("http://127.0.0.1:8000").unwrap(), "http://127.0.0.1:8000");
        assert!(normalize("http://example.net").is_err());
        assert!(normalize("example.net").is_err());
        assert!(normalize("ftp://example.net").is_err());
    }
}
