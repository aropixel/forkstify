//! Signing in through the browser (0040, 0045 §7): the service's own page
//! asks for the password, the code comes back to a listener on
//! `127.0.0.1`, PKCE binds it to this run. No password goes through the
//! app.
use super::client::{normalize, save_credentials, token, Credentials, CLIENT_ID};
use base64::Engine;
use rand::Rng;
use sha2::Digest;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

/// How long the browser has to come back.
const WAIT: Duration = Duration::from_secs(300);

fn random(length: usize) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
    let mut rng = rand::thread_rng();
    (0..length).map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char).collect()
}

/// RFC 7636's S256.
pub fn challenge(verifier: &str) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(verifier.as_bytes()))
}

pub fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                match std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|hex| u8::from_str_radix(hex, 16).ok()).ok_or(()) {
                    Ok(byte) => {
                        out.push(byte);
                        i += 2;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            other => out.push(other),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// The query of a request line, `GET /callback?code=…&state=… HTTP/1.1`.
fn query_of(request_line: &str) -> Option<(String, Vec<(String, String)>)> {
    let target = request_line.split_whitespace().nth(1)?;
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let pairs = query
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            (decode(key), decode(value))
        })
        .collect();
    Some((path.to_string(), pairs))
}

/// What the machine is called on the account's page: its hostname, and
/// the profile when it is not the only one.
fn device_name() -> String {
    let host = std::fs::read_to_string("/etc/hostname")
        .ok()
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty())
        .or_else(|| std::env::var("HOSTNAME").ok())
        .unwrap_or_else(|| "A computer".to_string());
    match crate::profile::active().as_str() {
        "default" => host,
        profile => format!("{host} ({profile})"),
    }
}

fn answer(stream: &mut TcpStream, status: &str, text: &str) {
    let page = format!(
        "<!doctype html><meta charset=utf-8><title>forkstify</title>\
         <body style=\"font-family:sans-serif;background:#1a1b26;color:#c0caf5;padding:3em\"><p>{text}</p>"
    );
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}",
        page.len()
    );
}

/// Wait for the browser's return on the listener; the code, once the
/// state matches.
fn wait_for_code(listener: &TcpListener, state: &str) -> Result<String, String> {
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let deadline = Instant::now() + WAIT;
    while Instant::now() < deadline {
        let mut stream = match listener.accept() {
            Ok((stream, _)) => stream,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
            Err(e) => return Err(e.to_string()),
        };
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut buffer = [0u8; 8192];
        let mut read = 0;
        while read < buffer.len() {
            match stream.read(&mut buffer[read..]) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    read += n;
                    if buffer[..read].windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
            }
        }
        let request = String::from_utf8_lossy(&buffer[..read]).to_string();
        let Some((path, pairs)) = query_of(request.lines().next().unwrap_or("")) else { continue };
        if path != "/callback" {
            answer(&mut stream, "404 Not Found", "Nothing here.");
            continue;
        }
        let get = |key: &str| pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone());
        if get("state").as_deref() != Some(state) {
            answer(&mut stream, "400 Bad Request", "This sign-in was not started by this forkstify. Start it again from the app.");
            return Err("the browser came back from another sign-in — start again".to_string());
        }
        if let Some(error) = get("error") {
            let said = get("error_description").unwrap_or_else(|| error.clone());
            answer(&mut stream, "200 OK", "The sign-in did not go through. You can close this tab.");
            return Err(format!("the service refused the sign-in ({said})"));
        }
        let Some(code) = get("code") else {
            answer(&mut stream, "400 Bad Request", "No code came back.");
            return Err("the browser came back with no code".to_string());
        };
        answer(&mut stream, "200 OK", "forkstify is signed in. You can close this tab.");
        return Ok(code);
    }
    Err("the sign-in waited five minutes for the browser — start again".to_string())
}

/// The whole sign-in: the address checked, the browser opened on the
/// service's page (`show` gets the address too, for whoever has to open
/// it by hand), the code exchanged for tokens, the tokens kept.
pub fn sign_in(address: &str, show: impl FnOnce(&str)) -> Result<Credentials, String> {
    let address = normalize(address)?;
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("no local port for the sign-in ({e})"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let redirect = format!("http://127.0.0.1:{port}/callback");
    let verifier = random(64);
    let state = random(24);
    let url = format!(
        "{address}/oauth/authorize?response_type=code&client_id={CLIENT_ID}&redirect_uri={}&scope=sync&state={state}\
         &code_challenge={}&code_challenge_method=S256&device_name={}&platform={}&app_version={}",
        encode(&redirect),
        challenge(&verifier),
        encode(&device_name()),
        std::env::consts::OS,
        crate::sync::VERSION,
    );
    show(&url);
    let _ = std::process::Command::new("xdg-open")
        .arg(&url)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    let code = wait_for_code(&listener, &state)?;
    let credentials = token(
        &address,
        &[
            ("grant_type", "authorization_code"),
            ("client_id", CLIENT_ID),
            ("redirect_uri", &redirect),
            ("code", &code),
            ("code_verifier", &verifier),
        ],
    )?;
    save_credentials(&credentials)?;
    Ok(credentials)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 7636, appendix B.
    #[test]
    fn the_challenge_is_rfc_7636s() {
        assert_eq!(challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn the_callback_reads_its_query() {
        let (path, pairs) = query_of("GET /callback?code=a%2Bb%3D&state=xyz HTTP/1.1").unwrap();
        assert_eq!(path, "/callback");
        assert_eq!(pairs, vec![("code".to_string(), "a+b=".to_string()), ("state".to_string(), "xyz".to_string())]);
        assert_eq!(encode("http://127.0.0.1:5/callback"), "http%3A%2F%2F127.0.0.1%3A5%2Fcallback");
    }
}
