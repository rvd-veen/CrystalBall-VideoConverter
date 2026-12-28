//! Manual update check against GitHub Releases.

use std::io::Read;
use std::path::Path;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

pub const LATEST_URL: &str = "https://api.github.com/repos/rvd-veen/CrystalBall-VideoConverter/releases/latest";
const AGENT: &str = "CrystalBallVideoConverter";

#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    pub installer: Option<(String, u64)>,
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
    let installer = value["assets"].as_array().into_iter().flatten().find_map(|a| {
        let name = a["name"].as_str()?;
        if !(name.starts_with("CrystalBall-Video-Converter-Setup-") && name.ends_with(".exe")) {
            return None;
        }
        Some((a["browser_download_url"].as_str()?.to_string(), a["size"].as_u64()?))
    });
    Ok(Release { version, installer })
}

pub fn latest() -> Result<Release, String> {
    let body = agent(20).get(LATEST_URL).header("User-Agent", AGENT).call()
        .map_err(|e| e.to_string())?
        .body_mut().read_to_string().map_err(|e| e.to_string())?;
    parse(&body)
}

/// Downloads the installer. Returns false when the file is smaller or larger than announced.
pub fn download(url: &str, size: u64, path: &Path) -> Result<bool, String> {
    if !url.starts_with("https://") {
        return Err("HTTPS".into());
    }
    let response = agent(300).get(url).header("User-Agent", AGENT).call().map_err(|e| e.to_string())?;
    let mut reader = response.into_body().into_reader().take(size + 1);
    let mut file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let written = std::io::copy(&mut reader, &mut file).and_then(|n| file.sync_all().map(|_| n)).map_err(|e| {
        let _ = std::fs::remove_file(path);
        e.to_string()
    })?;
    let complete = written == size && size >= 1 << 20;
    if !complete {
        let _ = std::fs::remove_file(path);
    }
    Ok(complete)
}
