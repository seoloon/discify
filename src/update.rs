// SPDX-License-Identifier: GPL-3.0-only
//! Silent self-update from GitHub Releases: ask for the latest release, and
//! if it is newer download its `discify.exe`, verify the SHA-256 digest GitHub
//! publishes for the asset, and swap the files. The running process keeps the
//! old code; the new version starts at the next launch, or at once through
//! `restart`.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::Foundation::Uri;
use windows::Storage::Streams::DataReader;
use windows::Web::Http::{HttpClient, HttpStatusCode};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegGetValueW, RegSetKeyValueW};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
use windows::core::{HSTRING, w};

use crate::error::{Error, Result};
use crate::{tray, update_prompt};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const LATEST: &str = "https://api.github.com/repos/seoloon/discify/releases/latest";
/// Assets are only accepted from this repository.
const DOWNLOADS: &str = "https://github.com/seoloon/discify/releases/download/";
const ASSET: &str = "discify.exe";
const MAX_SIZE: u64 = 100 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Idle,
    Checking,
    UpToDate,
    /// Installed on disk, used from the next launch.
    Ready(String),
    Failed(String),
}

static STATUS: Mutex<Status> = Mutex::new(Status::Idle);
/// Where the update was installed (read before the running exe was renamed).
static INSTALLED: OnceLock<PathBuf> = OnceLock::new();
static RESTART: AtomicBool = AtomicBool::new(false);
/// The restarted process waits for the old one, named by this argument.
const WAIT_PID: &str = "--wait-pid";

pub fn status() -> Status {
    STATUS.lock().expect("update status lock poisoned").clone()
}

/// The line shown under the version in Settings > System.
pub fn status_text(s: &Status) -> String {
    match s {
        Status::Idle => "Updates come from GitHub Releases.".into(),
        Status::Checking => "Checking for updates…".into(),
        Status::UpToDate => "You're up to date.".into(),
        Status::Ready(v) => format!("Version {v} is installed. Restart now, or it starts at the next launch."),
        Status::Failed(e) => format!("Update failed: {e}"),
    }
}

/// Check and install on a background thread, then `update_prompt::finished`
/// runs on the UI thread. No-op while a check runs, or once an update is
/// installed (the `.old` file is then the running exe and cannot be replaced
/// again).
pub fn check() {
    {
        let mut s = STATUS.lock().expect("update status lock poisoned");
        if matches!(*s, Status::Checking | Status::Ready(_)) {
            return;
        }
        *s = Status::Checking;
    }
    std::thread::spawn(move || {
        let end = match run() {
            Ok(Some(version)) => Status::Ready(version),
            Ok(None) => Status::UpToDate,
            Err(e) => {
                eprintln!("update: {e}");
                Status::Failed(e.to_string())
            }
        };
        *STATUS.lock().expect("update status lock poisoned") = end;
        let _ = slint::invoke_from_event_loop(update_prompt::finished);
    });
}

/// Quit; `relaunch` then starts the installed version. UI thread only.
pub fn restart() {
    if INSTALLED.get().is_some() {
        RESTART.store(true, Ordering::Relaxed);
        tray::quit();
    }
}

/// After the event loop: start the new version if `restart` asked for it.
pub fn relaunch() {
    if let (true, Some(exe)) = (RESTART.load(Ordering::Relaxed), INSTALLED.get())
        && let Err(e) = std::process::Command::new(exe).args([WAIT_PID, &std::process::id().to_string()]).spawn()
    {
        eprintln!("update: cannot restart: {e}");
    }
}

/// First thing at startup: let the process being replaced exit, so that its
/// global shortcuts are free and its `.exe.old` can be deleted.
pub fn wait_for_previous() {
    let mut args = std::env::args().skip_while(|a| a != WAIT_PID).skip(1);
    let Some(pid) = args.next().and_then(|p| p.parse().ok()) else { return };
    // Fails when the process is already gone: nothing to wait for.
    if let Ok(process) = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) } {
        unsafe {
            WaitForSingleObject(process, 10_000);
            let _ = CloseHandle(process);
        }
    }
}

/// Delete what a previous update left next to the exe, and tell Windows'
/// installed-apps list which version is now there.
pub fn cleanup() {
    if let Ok(exe) = std::env::current_exe() {
        sync_installed_version(&exe);
        let _ = std::fs::remove_file(exe.with_extension("exe.old"));
        let _ = std::fs::remove_file(exe.with_extension("exe.new"));
    }
}

/// The installer (installer/discify.nsi) wrote the version it installed; a
/// self-update must bring it up to date. Only the installed copy may write it.
fn sync_installed_version(exe: &Path) {
    let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Discify");
    let mut buf = [0u16; 1024];
    let mut size = size_of_val(&buf) as u32;
    let read = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, key, w!("InstallLocation"), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut size))
    };
    if read.is_err() {
        return; // not installed
    }
    let location = String::from_utf16_lossy(&buf[..(size as usize / 2).saturating_sub(1)]);
    if !is_installed_copy(exe, &location) {
        return;
    }
    let version = HSTRING::from(VERSION);
    let bytes = (version.len() as u32 + 1) * 2; // UTF-16 incl. NUL
    let written = unsafe {
        RegSetKeyValueW(HKEY_CURRENT_USER, key, w!("DisplayVersion"), REG_SZ.0, Some(version.as_ptr().cast()), bytes)
    };
    if let Err(e) = written.ok() {
        eprintln!("update: installed version not recorded: {e}");
    }
}

/// Whether `exe` lives in the folder `location` (Windows paths ignore case).
fn is_installed_copy(exe: &Path, location: &str) -> bool {
    let wanted = location.trim_matches('"').trim_end_matches('\\');
    !wanted.is_empty() && exe.parent().is_some_and(|dir| dir.to_string_lossy().eq_ignore_ascii_case(wanted))
}

/// The installed version, or `None` when there is nothing newer.
fn run() -> Result<Option<String>> {
    let client = HttpClient::new()?;
    // GitHub's API refuses requests without a User-Agent.
    client.DefaultRequestHeaders()?.UserAgent()?.TryParseAdd(&HSTRING::from("discify"))?;
    // 404: no release published yet.
    let Some(body) = get(&client, LATEST)? else { return Ok(None) };
    let Some(release) = newer_release(&body, VERSION)? else { return Ok(None) };
    let bytes = get(&client, &release.url)?.ok_or_else(|| fail("download not found"))?;
    if sha256(&bytes)? != release.sha256 {
        return Err(fail("the download does not match its checksum"));
    }
    let exe = std::env::current_exe()?;
    install(&exe, &bytes)?;
    let _ = INSTALLED.set(exe);
    Ok(Some(release.version))
}

fn fail(message: &str) -> Error {
    Error::Update(message.into())
}

/// Body of a GET (redirects followed, system proxy and TLS); `None` on 404.
fn get(client: &HttpClient, url: &str) -> Result<Option<Vec<u8>>> {
    let response = client.GetAsync(&Uri::CreateUri(&HSTRING::from(url))?)?.join()?;
    if response.StatusCode()? == HttpStatusCode::NotFound {
        return Ok(None);
    }
    response.EnsureSuccessStatusCode()?;
    let buffer = response.Content()?.ReadAsBufferAsync()?.join()?;
    let mut bytes = vec![0; buffer.Length()? as usize];
    DataReader::FromBuffer(&buffer)?.ReadBytes(&mut bytes)?;
    Ok(Some(bytes))
}

#[derive(Debug, PartialEq)]
struct Release {
    version: String,
    url: String,
    /// Lowercase hex.
    sha256: String,
}

/// `x.y.z`, with or without a leading `v`.
fn parse_version(tag: &str) -> Option<[u32; 3]> {
    let mut parts = tag.strip_prefix('v').unwrap_or(tag).split('.').map(|p| p.parse().ok());
    let version = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(version)
}

/// The release described by GitHub's JSON, if it is newer than `current`.
/// A newer release without a verifiable asset from this repository is an error.
fn newer_release(json: &[u8], current: &str) -> Result<Option<Release>> {
    let v: serde_json::Value = serde_json::from_slice(json)?;
    let tag = v["tag_name"].as_str().ok_or_else(|| fail("unexpected answer from GitHub"))?;
    let latest = parse_version(tag).ok_or_else(|| fail("the release tag is not a version"))?;
    if Some(latest) <= parse_version(current) {
        return Ok(None);
    }
    let asset = v["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|a| a["name"] == ASSET))
        .ok_or_else(|| fail("the release has no discify.exe"))?;
    let url = asset["browser_download_url"].as_str().filter(|u| u.starts_with(DOWNLOADS));
    let sha256 = asset["digest"].as_str().and_then(|d| d.strip_prefix("sha256:"));
    let size = asset["size"].as_u64().filter(|&s| s <= MAX_SIZE);
    let (Some(url), Some(sha256), Some(_)) = (url, sha256, size) else {
        return Err(fail("the release asset cannot be verified"));
    };
    let [a, b, c] = latest;
    Ok(Some(Release { version: format!("{a}.{b}.{c}"), url: url.into(), sha256: sha256.to_ascii_lowercase() }))
}

fn sha256(data: &[u8]) -> Result<String> {
    let mut hash = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut hash) }.ok()?;
    Ok(hash.iter().map(|b| format!("{b:02x}")).collect())
}

/// Windows lets a running exe be renamed, not overwritten: move it aside, put
/// the new one in its place, and put the old one back if that fails.
/// shortcut: a power cut between the two renames leaves only `.exe.old`.
fn install(exe: &Path, bytes: &[u8]) -> Result<()> {
    let (new, old) = (exe.with_extension("exe.new"), exe.with_extension("exe.old"));
    std::fs::write(&new, bytes)?;
    let _ = std::fs::remove_file(&old);
    std::fs::rename(exe, &old)?;
    if let Err(e) = std::fs::rename(&new, exe) {
        std::fs::rename(&old, exe)?;
        return Err(e.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(tag: &str, name: &str, url: &str, digest: &str) -> Vec<u8> {
        serde_json::json!({ "tag_name": tag, "assets": [{ "name": name, "browser_download_url": url, "digest": digest, "size": 10 }] })
            .to_string()
            .into_bytes()
    }

    #[test]
    fn only_newer_versions_are_offered() {
        let url = format!("{DOWNLOADS}v0.10.0/discify.exe");
        let got = newer_release(&json("v0.10.0", ASSET, &url, "sha256:AB"), "0.9.3").unwrap();
        assert_eq!(got, Some(Release { version: "0.10.0".into(), url: url.clone(), sha256: "ab".into() }));
        for old in ["v0.9.3", "0.9.2"] {
            assert_eq!(newer_release(&json(old, "other.msi", "", ""), "0.9.3").unwrap(), None, "{old}");
        }
        for bad in ["latest", "v1.2", "v1.2.3.4", "v1.0.0-beta"] {
            assert!(newer_release(&json(bad, ASSET, &url, "sha256:ab"), "0.9.3").is_err(), "{bad}");
        }
    }

    #[test]
    fn unverifiable_assets_are_refused() {
        let url = format!("{DOWNLOADS}v9.0.0/discify.exe");
        for (name, url, digest) in [
            ("setup.exe", url.as_str(), "sha256:ab"),
            (ASSET, "https://example.com/discify.exe", "sha256:ab"),
            (ASSET, url.as_str(), ""),
            (ASSET, url.as_str(), "md5:ab"),
        ] {
            assert!(newer_release(&json("v9.0.0", name, url, digest), "0.3.0").is_err(), "{name} {url} {digest}");
        }
    }

    #[test]
    fn sha256_matches_the_known_vector() {
        assert_eq!(sha256(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn install_swaps_the_files_and_keeps_the_old_one() {
        let dir = std::env::temp_dir().join(format!("discify-update-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join(ASSET);
        std::fs::write(&exe, b"old").unwrap();
        install(&exe, b"new").unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"new");
        assert_eq!(std::fs::read(dir.join("discify.exe.old")).unwrap(), b"old");
        assert!(!dir.join("discify.exe.new").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_the_installed_copy_records_its_version() {
        let exe = Path::new(r"C:\Users\a\AppData\Local\Discify\discify.exe");
        assert!(is_installed_copy(exe, r"C:\Users\a\AppData\Local\Discify"));
        assert!(is_installed_copy(exe, "\"c:\\users\\a\\appdata\\local\\discify\\\""));
        assert!(!is_installed_copy(exe, r"C:\dev\discify\target\release"));
        assert!(!is_installed_copy(exe, ""));
    }

    /// Needs the network: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn live_check_reaches_github() {
        let client = HttpClient::new().unwrap();
        client.DefaultRequestHeaders().unwrap().UserAgent().unwrap().TryParseAdd(&HSTRING::from("discify")).unwrap();
        // A public repository with release assets: checks TLS, redirects, digest.
        let body = get(&client, "https://api.github.com/repos/BurntSushi/ripgrep/releases/latest").unwrap().unwrap();
        let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let asset = v["assets"].as_array().unwrap().iter().find(|a| a["digest"].is_string()).expect("an asset with a digest");
        let bytes = get(&client, asset["browser_download_url"].as_str().unwrap()).unwrap().unwrap();
        assert_eq!(format!("sha256:{}", sha256(&bytes).unwrap()), asset["digest"].as_str().unwrap());
        assert!(get(&client, LATEST.replace("discify", "discify-missing").as_str()).unwrap().is_none());
    }
}
