use chrono::Local;
use reqwest::header::{ACCEPT, USER_AGENT};
use reqwest::redirect::Policy;
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::models::{AppInfo, UpdateCheckResult};
use crate::storage::StorageManager;

pub const APP_NAME: &str = "WindowsPathManager";
pub const APP_IDENTIFIER: &str = "dev.portable.windows-path-manager";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEVELOPER_NAME: &str = "Aozora Kenzu";
pub const ORGANIZATION_NAME: &str = "AKZ Team";
pub const DEVELOPER_EMAIL: &str = "aozora@botsec.dev";
pub const WEBSITE_URL: &str = "https://botsec.dev";
pub const TELEGRAM_URL: &str = "https://t.me/AozoraKZ";
pub const GITHUB_REPO_URL: &str = "https://github.com/aozora-kenzu/Windows-Path-Manager";
pub const GITHUB_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/aozora-kenzu/Windows-Path-Manager/releases/latest";
pub const LICENSE_TEXT: &str = "MIT License (Copyright © 2026 Aozora Kenzu / AKZ Team)";
pub const BUILT_WITH_TEXT: &str = "Rust + Tauri v2 + React + TypeScript";

const ALLOWED_REPO_DOWNLOAD_PREFIX: &str = "/aozora-kenzu/windows-path-manager/releases/download/";
const MIN_EXE_SIZE_BYTES: usize = 100 * 1024;
const IMAGE_FILE_EXECUTABLE_IMAGE: u16 = 0x0002;
const IMAGE_FILE_DLL: u16 = 0x2000;

#[derive(Debug, Clone, Deserialize)]
pub struct GitHubAsset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

pub fn build_app_info(storage: &StorageManager) -> AppInfo {
    let app_folder = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_string_lossy().to_string()))
        .unwrap_or_default();

    AppInfo {
        name: APP_NAME.to_string(),
        version: format!("v{}", APP_VERSION),
        developer: DEVELOPER_NAME.to_string(),
        organization: ORGANIZATION_NAME.to_string(),
        email: DEVELOPER_EMAIL.to_string(),
        website: WEBSITE_URL.to_string(),
        telegram: TELEGRAM_URL.to_string(),
        github_repo: GITHUB_REPO_URL.to_string(),
        license: LICENSE_TEXT.to_string(),
        built_with: BUILT_WITH_TEXT.to_string(),
        app_folder,
        data_folder: storage.base_dir.to_string_lossy().to_string(),
    }
}

/// Remove any leftover `<exe>.old` left behind by a previous portable self-update.
pub fn cleanup_old_exe_on_startup() {
    let Ok(exe_path) = std::env::current_exe() else {
        return;
    };
    let old_path = append_exe_suffix(&exe_path, ".old");
    if !old_path.exists() {
        return;
    }
    std::thread::spawn(move || {
        for _ in 0..5 {
            if fs::remove_file(&old_path).is_ok() || !old_path.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    });
}

fn append_exe_suffix(path: &Path, suffix: &str) -> PathBuf {
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "WindowsPathManager.exe".to_string());
    path.with_file_name(format!("{}{}", file_name, suffix))
}

pub fn parse_semver(tag: &str) -> Option<(u64, u64, u64)> {
    let cleaned = tag.trim().trim_start_matches(['v', 'V']);
    let core = cleaned.split(['-', '+']).next()?.trim();
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

pub fn select_portable_exe_asset(assets: &[GitHubAsset]) -> Option<GitHubAsset> {
    if let Some(exact) = assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("WindowsPathManager.exe"))
    {
        return Some(exact.clone());
    }
    assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
        .cloned()
}

pub fn select_sha256_asset(
    assets: &[GitHubAsset],
    exe_asset: &GitHubAsset,
) -> Option<GitHubAsset> {
    let exact_name = format!("{}.sha256", exe_asset.name);
    if let Some(exact) = assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(&exact_name))
    {
        return Some(exact.clone());
    }
    assets
        .iter()
        .find(|a| {
            let lower = a.name.to_ascii_lowercase();
            lower == "sha256sums.txt" || lower == "checksums.txt"
        })
        .cloned()
}

/// Only allow release asset URLs belonging to this repository on GitHub over HTTPS.
pub fn is_allowed_download_url(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    if parsed.scheme() != "https" {
        return false;
    }
    let Some(host) = parsed.host_str().map(|h| h.to_ascii_lowercase()) else {
        return false;
    };
    if host != "github.com" {
        return false;
    }
    let path_lower = parsed.path().to_ascii_lowercase();
    path_lower.starts_with(ALLOWED_REPO_DOWNLOAD_PREFIX) && !path_lower.contains("..")
}

/// Allow redirects from GitHub release downloads to GitHub's signed object storage hosts only.
pub fn is_allowed_redirect_url(url: &reqwest::Url) -> bool {
    if url.scheme() != "https" {
        return false;
    }
    let Some(host) = url.host_str().map(|h| h.to_ascii_lowercase()) else {
        return false;
    };
    if host == "github.com" {
        let path_lower = url.path().to_ascii_lowercase();
        return path_lower.starts_with(ALLOWED_REPO_DOWNLOAD_PREFIX) && !path_lower.contains("..");
    }
    host == "objects.githubusercontent.com"
        || host == "release-assets.githubusercontent.com"
        || host == "github-releases.githubusercontent.com"
}

fn build_download_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    let policy = Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.error("Too many redirects while downloading update");
        }
        if !is_allowed_redirect_url(attempt.url()) {
            let bad_host = attempt.url().host_str().unwrap_or("<unknown>").to_string();
            return attempt.error(format!(
                "Blocked unsafe redirect host during update: {}",
                bad_host
            ));
        }
        attempt.follow()
    });

    reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .redirect(policy)
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {}", e))
}

/// Pure-Rust FIPS 180-4 SHA-256 implementation (zero external crate dependency).
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(((data.len() + 9 + 63) / 64) * 64);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{:08x}", word));
    }
    out
}

/// Parse a `.sha256` checksum text (single hash or `SHA256SUMS` format) and return lowercase 64-char hex.
pub fn parse_expected_sha256(
    content: &str,
    expected_filename: Option<&str>,
) -> Result<String, String> {
    let mut fallback: Option<String> = None;

    for raw_line in content.lines() {
        let line = raw_line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(hash_token) = parts.next() else {
            continue;
        };
        if hash_token.len() != 64 || !hash_token.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let hash_lower = hash_token.to_ascii_lowercase();
        if let Some(file_token) = parts.next() {
            let cleaned_file = file_token
                .trim_start_matches('*')
                .trim_start_matches("./")
                .trim_start_matches(".\\");
            if let Some(target) = expected_filename {
                if cleaned_file.eq_ignore_ascii_case(target) {
                    return Ok(hash_lower);
                }
            }
        }
        if fallback.is_none() {
            fallback = Some(hash_lower);
        }
    }

    fallback.ok_or_else(|| {
        "Downloaded .sha256 file does not contain a valid SHA-256 digest.".to_string()
    })
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }
    haystack.windows(needle.len()).any(|w| w == needle)
}

/// Validate Windows PE structure (DOS header, `PE\0\0`, target arch, executable flags, optional header, section bounds).
pub fn validate_pe_bytes(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() < MIN_EXE_SIZE_BYTES {
        return Err(format!(
            "Downloaded file is too small ({} bytes) to be a valid portable executable.",
            bytes.len()
        ));
    }
    if &bytes[..2] != b"MZ" {
        return Err("Downloaded file does not have a valid Windows PE (MZ) header.".to_string());
    }

    let pe_offset = read_u32_le(bytes, 0x3C)
        .ok_or_else(|| "Downloaded executable has a truncated DOS header.".to_string())?
        as usize;

    if pe_offset < 0x40 || pe_offset.checked_add(24).map_or(true, |end| end > bytes.len()) {
        return Err("Downloaded executable has an invalid PE header offset (e_lfanew).".to_string());
    }

    if &bytes[pe_offset..pe_offset + 4] != b"PE\0\0" {
        return Err("Downloaded file does not contain a valid PE signature (PE\\0\\0).".to_string());
    }

    let machine = read_u16_le(bytes, pe_offset + 4).unwrap_or(0);
    let num_sections = read_u16_le(bytes, pe_offset + 6).unwrap_or(0) as usize;
    let opt_header_size = read_u16_le(bytes, pe_offset + 20).unwrap_or(0) as usize;
    let characteristics = read_u16_le(bytes, pe_offset + 22).unwrap_or(0);

    #[cfg(target_arch = "x86_64")]
    let expected_machine: u16 = 0x8664;
    #[cfg(target_arch = "x86")]
    let expected_machine: u16 = 0x014C;
    #[cfg(target_arch = "aarch64")]
    let expected_machine: u16 = 0xAA64;

    if machine != expected_machine {
        return Err(format!(
            "Downloaded executable architecture (0x{:04X}) does not match this Windows build (0x{:04X}).",
            machine, expected_machine
        ));
    }

    if (characteristics & IMAGE_FILE_EXECUTABLE_IMAGE) == 0 {
        return Err("Downloaded PE file is not marked as an executable image.".to_string());
    }
    if (characteristics & IMAGE_FILE_DLL) != 0 {
        return Err("Downloaded PE file is a DLL rather than a standalone executable.".to_string());
    }
    if num_sections == 0 {
        return Err("Downloaded PE executable contains zero sections.".to_string());
    }
    if opt_header_size < 2 {
        return Err("Downloaded PE executable is missing its Optional Header.".to_string());
    }

    let opt_offset = pe_offset + 24;
    let sections_offset = opt_offset
        .checked_add(opt_header_size)
        .ok_or_else(|| "PE Optional Header size overflow.".to_string())?;
    let sections_end = sections_offset
        .checked_add(num_sections.saturating_mul(40))
        .ok_or_else(|| "PE section table size overflow.".to_string())?;
    if sections_end > bytes.len() {
        return Err("Downloaded PE executable is truncated inside the section headers.".to_string());
    }

    let opt_magic = read_u16_le(bytes, opt_offset).unwrap_or(0);
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    let expected_magic: u16 = 0x020B;
    #[cfg(target_arch = "x86")]
    let expected_magic: u16 = 0x010B;

    if opt_magic != expected_magic {
        return Err(format!(
            "Downloaded PE executable has unexpected Optional Header magic (0x{:04X}).",
            opt_magic
        ));
    }

    for idx in 0..num_sections {
        let sh = sections_offset + idx * 40;
        let size_of_raw_data = read_u32_le(bytes, sh + 16).unwrap_or(0) as usize;
        let ptr_to_raw_data = read_u32_le(bytes, sh + 20).unwrap_or(0) as usize;
        if size_of_raw_data > 0
            && ptr_to_raw_data > 0
            && ptr_to_raw_data
                .checked_add(size_of_raw_data)
                .map_or(true, |end| end > bytes.len())
        {
            return Err(format!(
                "Downloaded PE executable appears truncated (section #{} exceeds file length).",
                idx + 1
            ));
        }
    }

    Ok(())
}

/// Verify the PE binary carries WindowsPathManager application identity markers.
pub fn verify_app_identity_in_pe(bytes: &[u8]) -> Result<(), String> {
    let utf16_name: Vec<u8> = APP_NAME
        .encode_utf16()
        .flat_map(|u| u.to_le_bytes())
        .collect();
    if contains_subslice(bytes, &utf16_name) || contains_subslice(bytes, APP_IDENTIFIER.as_bytes())
    {
        return Ok(());
    }
    Err(format!(
        "Downloaded executable failed identity check: missing {} build signature.",
        APP_NAME
    ))
}

pub async fn check_app_update() -> Result<UpdateCheckResult, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {}", e))?;

    let resp = client
        .get(GITHUB_LATEST_RELEASE_API)
        .header(USER_AGENT, format!("{}/{}", APP_NAME, APP_VERSION))
        .header(ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Failed to reach GitHub Releases: {}", e))?;

    let checked_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let current_version = format!("v{}", APP_VERSION);

    if resp.status().as_u16() == 404 {
        return Ok(UpdateCheckResult {
            current_version: current_version.clone(),
            latest_version: current_version.clone(),
            has_update: false,
            release_url: format!("{}/releases", GITHUB_REPO_URL),
            release_notes: String::new(),
            asset_name: None,
            asset_download_url: None,
            asset_sha256_url: None,
            asset_size: None,
            checked_at,
            status_message: format!("No GitHub release published yet ({})", current_version),
        });
    }

    if !resp.status().is_success() {
        return Err(format!("GitHub API returned HTTP {}", resp.status()));
    }

    let release: GitHubRelease = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse GitHub release JSON: {}", e))?;

    let has_update = is_newer_version(APP_VERSION, &release.tag_name);
    let latest_version = if release.tag_name.starts_with(['v', 'V']) {
        format!("v{}", release.tag_name.trim_start_matches(['v', 'V']))
    } else {
        format!("v{}", release.tag_name)
    };
    let asset = select_portable_exe_asset(&release.assets);
    let sha256_asset = asset
        .as_ref()
        .and_then(|exe| select_sha256_asset(&release.assets, exe));

    let status_message = if has_update {
        format!("Update available: {} -> {}", current_version, latest_version)
    } else {
        format!("{} {} is up to date", APP_NAME, current_version)
    };

    Ok(UpdateCheckResult {
        current_version,
        latest_version,
        has_update,
        release_url: release.html_url,
        release_notes: release.body,
        asset_name: asset.as_ref().map(|a| a.name.clone()),
        asset_download_url: asset.as_ref().map(|a| a.browser_download_url.clone()),
        asset_sha256_url: sha256_asset.as_ref().map(|a| a.browser_download_url.clone()),
        asset_size: asset.as_ref().map(|a| a.size),
        checked_at,
        status_message,
    })
}

fn swap_portable_binary(current_exe: &Path, new_exe: &Path) -> Result<(), String> {
    let old_exe = append_exe_suffix(current_exe, ".old");
    if old_exe.exists() {
        let _ = fs::remove_file(&old_exe);
    }

    fs::rename(current_exe, &old_exe)
        .map_err(|e| format!("Cannot stage running executable for replacement: {}", e))?;

    if let Err(err) = fs::rename(new_exe, current_exe) {
        let _ = fs::rename(&old_exe, current_exe);
        return Err(format!("Failed to install downloaded executable: {}", err));
    }

    Ok(())
}

/// Roll back a swapped portable binary from `<exe>.old` back to `<exe>` if relaunch fails.
pub fn rollback_portable_binary(current_exe: &Path) -> Result<(), String> {
    let old_exe = append_exe_suffix(current_exe, ".old");
    if !old_exe.exists() {
        return Err("Backup executable (.old) is missing; cannot roll back.".to_string());
    }
    let failed_exe = append_exe_suffix(current_exe, ".failed");
    if failed_exe.exists() {
        let _ = fs::remove_file(&failed_exe);
    }
    if current_exe.exists() {
        fs::rename(current_exe, &failed_exe)
            .map_err(|e| format!("Failed to move faulty executable aside during rollback: {}", e))?;
    }
    if let Err(err) = fs::rename(&old_exe, current_exe) {
        let _ = fs::rename(&failed_exe, current_exe);
        return Err(format!("Failed to restore previous executable: {}", err));
    }
    let _ = fs::remove_file(&failed_exe);
    Ok(())
}

/// Download the new portable `.exe` from GitHub, verify integrity & PE identity, and atomically swap.
pub async fn download_and_replace_exe(
    download_url: &str,
    sha256_url: Option<&str>,
    expected_size: Option<u64>,
) -> Result<PathBuf, String> {
    if !is_allowed_download_url(download_url) {
        return Err(
            "Blocked update download URL: must be HTTPS from aozora-kenzu/Windows-Path-Manager Releases."
                .to_string(),
        );
    }

    let current_exe =
        std::env::current_exe().map_err(|e| format!("Cannot resolve current exe path: {}", e))?;
    let new_exe = append_exe_suffix(&current_exe, ".new");

    let client = build_download_client(180)?;

    let expected_sha256 = if let Some(hash_url) = sha256_url {
        if !is_allowed_download_url(hash_url) {
            return Err(
                "Blocked checksum URL: must be HTTPS from aozora-kenzu/Windows-Path-Manager Releases."
                    .to_string(),
            );
        }
        let hash_resp = client
            .get(hash_url)
            .header(USER_AGENT, format!("{}/{}", APP_NAME, APP_VERSION))
            .send()
            .await
            .map_err(|e| format!("Failed to download SHA-256 checksum file: {}", e))?;
        if !hash_resp.status().is_success() {
            return Err(format!(
                "SHA-256 checksum download failed with HTTP {}",
                hash_resp.status()
            ));
        }
        let hash_text = hash_resp
            .text()
            .await
            .map_err(|e| format!("Failed to read SHA-256 checksum file: {}", e))?;
        let expected_file = download_url.rsplit('/').next();
        Some(parse_expected_sha256(&hash_text, expected_file)?)
    } else {
        None
    };

    let resp = client
        .get(download_url)
        .header(USER_AGENT, format!("{}/{}", APP_NAME, APP_VERSION))
        .send()
        .await
        .map_err(|e| format!("Failed to download update: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Download failed with HTTP {}", resp.status()));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed while reading update bytes: {}", e))?;

    if let Some(size) = expected_size {
        if size > 0 && bytes.len() as u64 != size {
            return Err(format!(
                "Downloaded executable size mismatch: expected {} bytes, got {} bytes.",
                size,
                bytes.len()
            ));
        }
    }

    if let Some(expected_hash) = expected_sha256 {
        let actual_hash = sha256_hex(&bytes);
        if actual_hash != expected_hash {
            return Err(format!(
                "SHA-256 verification failed! Expected {}, got {}.",
                expected_hash, actual_hash
            ));
        }
    }

    validate_pe_bytes(&bytes)?;
    verify_app_identity_in_pe(&bytes)?;

    fs::write(&new_exe, &bytes)
        .map_err(|e| format!("Failed to write staged update file: {}", e))?;

    if let Err(err) = swap_portable_binary(&current_exe, &new_exe) {
        let _ = fs::remove_file(&new_exe);
        return Err(err);
    }

    Ok(current_exe)
}

pub fn open_external_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("mailto:")) {
        return Err("Only https:// or mailto: URLs are permitted.".to_string());
    }
    Command::new("explorer.exe")
        .arg(trimmed)
        .spawn()
        .map_err(|e| format!("Failed to open URL: {}", e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_synthetic_pe(with_identity: bool, truncate_section: bool) -> Vec<u8> {
        let mut buf = vec![0u8; 150 * 1024];
        buf[0] = b'M';
        buf[1] = b'Z';
        let pe_off: u32 = 0x80;
        buf[0x3C..0x40].copy_from_slice(&pe_off.to_le_bytes());

        let p = pe_off as usize;
        buf[p..p + 4].copy_from_slice(b"PE\0\0");
        #[cfg(target_arch = "x86_64")]
        let (machine, magic): (u16, u16) = (0x8664, 0x020B);
        #[cfg(target_arch = "x86")]
        let (machine, magic): (u16, u16) = (0x014C, 0x010B);
        #[cfg(target_arch = "aarch64")]
        let (machine, magic): (u16, u16) = (0xAA64, 0x020B);

        buf[p + 4..p + 6].copy_from_slice(&machine.to_le_bytes());
        buf[p + 6..p + 8].copy_from_slice(&1u16.to_le_bytes());
        let opt_size: u16 = 0xF0;
        buf[p + 20..p + 22].copy_from_slice(&opt_size.to_le_bytes());
        buf[p + 22..p + 24].copy_from_slice(&IMAGE_FILE_EXECUTABLE_IMAGE.to_le_bytes());

        let opt = p + 24;
        buf[opt..opt + 2].copy_from_slice(&magic.to_le_bytes());

        let sh = opt + opt_size as usize;
        buf[sh..sh + 5].copy_from_slice(b".text");
        let raw_size: u32 = if truncate_section {
            (buf.len() as u32) + 4096
        } else {
            4096
        };
        let raw_ptr: u32 = 0x400;
        buf[sh + 16..sh + 20].copy_from_slice(&raw_size.to_le_bytes());
        buf[sh + 20..sh + 24].copy_from_slice(&raw_ptr.to_le_bytes());

        if with_identity {
            let marker: Vec<u8> = APP_NAME
                .encode_utf16()
                .flat_map(|u| u.to_le_bytes())
                .collect();
            buf[0x500..0x500 + marker.len()].copy_from_slice(&marker);
        }

        buf
    }

    #[test]
    fn semver_parsing_and_comparison_work() {
        assert_eq!(parse_semver("v0.1.0"), Some((0, 1, 0)));
        assert_eq!(parse_semver("1.2.3-beta.1"), Some((1, 2, 3)));
        assert!(is_newer_version("0.1.0", "v0.1.1"));
        assert!(is_newer_version("v0.1.0", "0.2.0"));
        assert!(!is_newer_version("0.1.0", "v0.1.0"));
        assert!(!is_newer_version("0.2.0", "v0.1.9"));
    }

    #[test]
    fn sha256_matches_nist_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn parse_expected_sha256_handles_single_and_multi_line_formats() {
        let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let other = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let single = format!("{}  WindowsPathManager.exe\r\n", digest.to_uppercase());
        assert_eq!(
            parse_expected_sha256(&single, Some("WindowsPathManager.exe")).unwrap(),
            digest
        );

        let multi = format!(
            "{}  other.zip\n{}  *WindowsPathManager.exe\n",
            other, digest
        );
        assert_eq!(
            parse_expected_sha256(&multi, Some("WindowsPathManager.exe")).unwrap(),
            digest
        );
        assert!(parse_expected_sha256("not-a-hash", None).is_err());
    }

    #[test]
    fn asset_selection_prefers_exact_portable_exe_and_sha256() {
        let base = format!("{}/releases/download/v0.2.0", GITHUB_REPO_URL);
        let assets = vec![
            GitHubAsset {
                name: "other.exe".into(),
                browser_download_url: format!("{}/other.exe", base),
                size: 1000,
            },
            GitHubAsset {
                name: "WindowsPathManager.exe".into(),
                browser_download_url: format!("{}/WindowsPathManager.exe", base),
                size: 2000,
            },
            GitHubAsset {
                name: "WindowsPathManager.exe.sha256".into(),
                browser_download_url: format!("{}/WindowsPathManager.exe.sha256", base),
                size: 90,
            },
        ];
        let chosen = select_portable_exe_asset(&assets).unwrap();
        assert_eq!(chosen.name, "WindowsPathManager.exe");
        let sha = select_sha256_asset(&assets, &chosen).unwrap();
        assert_eq!(sha.name, "WindowsPathManager.exe.sha256");
    }

    #[test]
    fn allowed_download_url_restricts_to_this_github_repo_only() {
        let gh_host = ["github", ".", "com"].concat();
        let valid_url = format!(
            "{}/releases/download/v0.2.0/WindowsPathManager.exe",
            GITHUB_REPO_URL
        );
        assert!(is_allowed_download_url(&valid_url));

        let other_repo = format!(
            "https://{}/other-owner/other-repo/releases/download/v1.0.0/WindowsPathManager.exe",
            gh_host
        );
        assert!(!is_allowed_download_url(&other_repo));

        let plain_http = valid_url.replacen("https://", "http://", 1);
        assert!(!is_allowed_download_url(&plain_http));

        let foreign_host = ["example", ".", "invalid"].concat();
        let foreign = format!("https://{}/WindowsPathManager.exe", foreign_host);
        assert!(!is_allowed_download_url(&foreign));

        let cdn_host = ["objects", ".", "githubusercontent", ".", "com"].concat();
        let cdn = reqwest::Url::parse(&format!(
            "https://{}/github-production-release-asset/123",
            cdn_host
        ))
        .unwrap();
        assert!(is_allowed_redirect_url(&cdn));

        let foreign_redirect =
            reqwest::Url::parse(&format!("https://{}/payload.exe", foreign_host)).unwrap();
        assert!(!is_allowed_redirect_url(&foreign_redirect));
    }

    #[test]
    fn validate_pe_and_identity_reject_corrupt_or_foreign_executables() {
        let mut mz_only = vec![0u8; 150 * 1024];
        mz_only[0] = b'M';
        mz_only[1] = b'Z';
        assert!(validate_pe_bytes(&mz_only).is_err());

        let truncated = build_synthetic_pe(true, true);
        assert!(validate_pe_bytes(&truncated).is_err());

        let foreign_pe = build_synthetic_pe(false, false);
        assert!(validate_pe_bytes(&foreign_pe).is_ok());
        assert!(verify_app_identity_in_pe(&foreign_pe).is_err());

        let valid_pe = build_synthetic_pe(true, false);
        assert!(validate_pe_bytes(&valid_pe).is_ok());
        assert!(verify_app_identity_in_pe(&valid_pe).is_ok());
    }

    #[test]
    fn swap_and_rollback_portable_binary_recover_original_exe() {
        let dir = std::env::temp_dir().join(format!("wpm_upd_swap_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let cur = dir.join("App.exe");
        let new_f = dir.join("App.exe.new");
        fs::write(&cur, b"old_bin").unwrap();
        fs::write(&new_f, b"new_bin").unwrap();

        swap_portable_binary(&cur, &new_f).unwrap();
        assert_eq!(fs::read(&cur).unwrap(), b"new_bin");
        assert_eq!(fs::read(dir.join("App.exe.old")).unwrap(), b"old_bin");

        rollback_portable_binary(&cur).unwrap();
        assert_eq!(fs::read(&cur).unwrap(), b"old_bin");
        assert!(!dir.join("App.exe.old").exists());

        let _ = fs::remove_dir_all(dir);
    }
}
