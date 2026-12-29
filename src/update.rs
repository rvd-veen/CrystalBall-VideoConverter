//! Manual update check against GitHub Releases.

use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

pub const LATEST_URL: &str = "https://api.github.com/repos/rvd-veen/MemoryBall-VideoMaker/releases/latest";
const AGENT: &str = "MomentReel";
/// Installer file names, preferred first. Releases carry the old one for versions up to 2.2.2.
const INSTALLERS: [&str; 3] = ["MomentReel-Setup-", "MemoryBall-VideoMaker-Setup-", "CrystalBall-Video-Converter-Setup-"];

#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub installer: Option<Installer>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Installer {
    pub url: String,
    pub size: u64,
    /// Lowercase hex, from the `digest` GitHub lists for the file.
    pub sha256: Option<String>,
}

fn agent(timeout: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .tls_config(TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build())
        .timeout_global(Some(Duration::from_secs(timeout)))
        .build()
        .into()
}

fn parts(version: &str) -> Option<Vec<u64>> {
    version.trim_start_matches('v').split('.').map(|p| p.parse().ok()).collect()
}

pub fn is_newer(latest: &str, current: &str) -> Option<bool> {
    Some(parts(latest)? > parts(current)?)
}

pub fn parse(json: &str) -> Result<Release, String> {
    let value: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let version = value["tag_name"].as_str().ok_or("tag_name")?.trim_start_matches('v').to_string();
    let assets: Vec<_> = value["assets"].as_array().into_iter().flatten().collect();
    let installer = INSTALLERS.iter().find_map(|prefix| {
        assets.iter().find_map(|a| {
            let name = a["name"].as_str()?;
            if !(name.starts_with(prefix) && name.ends_with(".exe")) {
                return None;
            }
            Some(Installer {
                url: a["browser_download_url"].as_str()?.to_string(),
                size: a["size"].as_u64()?,
                sha256: a["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).map(str::to_lowercase),
            })
        })
    });
    Ok(Release { version, installer })
}

pub fn latest() -> Result<Release, String> {
    let body = agent(20).get(LATEST_URL).header("User-Agent", AGENT).call()
        .map_err(|e| e.to_string())?
        .body_mut().read_to_string().map_err(|e| e.to_string())?;
    parse(&body)
}

/// Why a downloaded installer was thrown away.
#[derive(Debug, PartialEq)]
pub enum Rejected {
    Incomplete,
    Checksum,
}

/// SHA-256 of a file as lowercase hex.
pub fn sha256(path: &Path) -> std::io::Result<String> {
    let mut hasher = Sha256::new();
    std::io::copy(&mut std::fs::File::open(path)?, &mut hasher)?;
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Removes the file unless it has the announced size and SHA-256.
pub fn verify(path: &Path, size: u64, expected: &str) -> Result<Option<Rejected>, String> {
    let rejected = if std::fs::metadata(path).map_err(|e| e.to_string())?.len() != size || size < 1 << 20 {
        Some(Rejected::Incomplete)
    } else if !sha256(path).map_err(|e| e.to_string())?.eq_ignore_ascii_case(expected) {
        Some(Rejected::Checksum)
    } else {
        None
    };
    if rejected.is_some() {
        let _ = std::fs::remove_file(path);
    }
    Ok(rejected)
}

/// Downloads the installer and checks it; `Some` says why it was rejected.
pub fn download(url: &str, size: u64, expected: &str, path: &Path) -> Result<Option<Rejected>, String> {
    if !url.starts_with("https://") {
        return Err("HTTPS".into());
    }
    let response = agent(300).get(url).header("User-Agent", AGENT).call().map_err(|e| e.to_string())?;
    let mut reader = response.into_body().into_reader().take(size + 1);
    let mut file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    std::io::copy(&mut reader, &mut file).and_then(|_| file.sync_all()).map_err(|e| {
        let _ = std::fs::remove_file(path);
        e.to_string()
    })?;
    drop(file);
    verify(path, size, expected)
}
