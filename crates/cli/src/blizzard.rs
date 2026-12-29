//! Minimal Blizzard API client: OAuth token and the commodities snapshot.
//!
//! Secrets never leave this module: the token type has no `Debug`/`Display`,
//! and errors carry only HTTP status codes, not request bodies.

use std::error::Error;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

const TOKEN_URL: &str = "https://oauth.battle.net/token";
// EU is hardcoded for the prototype; region becomes a config field later.
const COMMODITIES_URL: &str = "https://eu.api.blizzard.com/data/wow/auctions/commodities";
const NAMESPACE: &str = "dynamic-eu";

/// Snapshots are tens of MB; refuse anything absurdly large.
const MAX_SNAPSHOT_BYTES: u64 = 500 * 1024 * 1024;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub struct AccessToken(String);

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
}

pub fn fetch_token(client_id: &str, client_secret: &str) -> Result<AccessToken> {
    let body: TokenResponse = ureq::post(TOKEN_URL)
        .send_form([
            ("grant_type", "client_credentials"),
            ("client_id", client_id),
            ("client_secret", client_secret),
        ])?
        .body_mut()
        .read_json()?;
    Ok(AccessToken(body.access_token))
}

/// What happened to a snapshot download.
pub enum Saved {
    New(PathBuf, u64),
    AlreadyHave(PathBuf),
}

/// Downloads the commodities snapshot into `dir`, named after `Last-Modified`.
/// If a file with that name exists, the body is not downloaded again.
pub fn save_commodities(token: &AccessToken, dir: &Path) -> Result<Saved> {
    let response = ureq::get(COMMODITIES_URL)
        .query("namespace", NAMESPACE)
        .header("Authorization", format!("Bearer {}", token.0))
        .call()?;

    let last_modified = response
        .headers()
        .get("last-modified")
        .ok_or("response has no Last-Modified header")?
        .to_str()?
        .to_owned();

    fs::create_dir_all(dir)?;
    let path = dir.join(format!("commodities_{}.json", file_safe(&last_modified)));
    if path.exists() {
        return Ok(Saved::AlreadyHave(path));
    }

    // Write to a temp file first, so an interrupted download never looks complete.
    let partial = path.with_extension("json.part");
    let mut reader = response
        .into_body()
        .into_with_config()
        .limit(MAX_SNAPSHOT_BYTES)
        .reader();
    let bytes = io::copy(&mut reader, &mut File::create(&partial)?)?;
    fs::rename(&partial, &path)?;
    Ok(Saved::New(path, bytes))
}

/// "Tue, 29 Dec 2026 20:05:12 GMT" -> "Tue-29-Dec-2026-20-05-12-GMT"
fn file_safe(s: &str) -> String {
    s.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_safe_turns_http_date_into_name() {
        assert_eq!(
            file_safe("Tue, 29 Dec 2026 20:05:12 GMT"),
            "Tue-29-Dec-2026-20-05-12-GMT"
        );
    }
}
