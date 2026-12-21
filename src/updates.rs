//! Portable Windows updater. Only consider stable GitHub releases and require
//! an independent release signature over the tag and executable together.
use crate::error;
use reqwest::blocking::Client;
use ring::signature::{ED25519, UnparsedPublicKey};
use semver::Version;
use std::{
    io::{Read, Write},
    time::Duration,
};
const KEY: [u8; 32] = [
    0x50, 0xa2, 0xd4, 0x2f, 0x75, 0x15, 0x9c, 0xa5, 0xa1, 0xc9, 0xe8, 0xd2, 0xe3, 0xe8, 0x61, 0xad,
    0x54, 0x02, 0xc2, 0x5b, 0x20, 0x9f, 0x22, 0x7d, 0xb4, 0xf0, 0x82, 0xf0, 0xbc, 0x8b, 0xc0, 0xe7,
];
const LATEST: &str = "https://api.github.com/repos/AlluvianDev/Sideye/releases/latest";
#[derive(serde::Deserialize)]
struct Release {
    tag_name: String,
    prerelease: bool,
    draft: bool,
}
fn newer(release: &Release) -> Result<bool, String> {
    let version = Version::parse(
        release
            .tag_name
            .strip_prefix('v')
            .ok_or("Invalid release tag")?,
    )
    .map_err(error)?;
    Ok(!release.prerelease
        && !release.draft
        && version.pre.is_empty()
        && version.build.is_empty()
        && version > Version::parse(env!("CARGO_PKG_VERSION")).map_err(error)?)
}
pub(crate) fn fetch(client: &Client, url: &str, limit: u64) -> Result<Vec<u8>, String> {
    let mut out = vec![];
    client
        .get(url)
        .send()
        .map_err(error)?
        .error_for_status()
        .map_err(error)?
        .take(limit + 1)
        .read_to_end(&mut out)
        .map_err(error)?;
    if out.len() as u64 > limit {
        return Err("Release file too large.".into());
    }
    Ok(out)
}
fn verify(key: &[u8], tag: &str, exe: &[u8], signature: &[u8]) -> Result<(), String> {
    let message = [tag.as_bytes(), b"\n", exe].concat();
    UnparsedPublicKey::new(&ED25519, key)
        .verify(&message, signature)
        .map_err(|_| "Update signature invalid. Current version unchanged.".to_string())
}
static INSTALLING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static INSTALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
use std::{path::Path, sync::atomic::Ordering};
use tauri::Emitter;

pub fn installing() -> bool {
    INSTALLING.load(Ordering::SeqCst) && !INSTALLED.load(Ordering::SeqCst)
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Receipt {
    prior: String,
    next: String,
    original: Vec<u8>,
    replacement: Vec<u8>,
}

fn hash(bytes: &[u8]) -> Vec<u8> {
    ring::digest::digest(&ring::digest::SHA256, bytes)
        .as_ref()
        .to_vec()
}
fn receipt_path(path: &Path) -> std::path::PathBuf {
    path.with_extension("sideye-update.json")
}
fn install(current: &Path, exe: &[u8], next: &str) -> Result<(), String> {
    let dir = current.parent().ok_or("Missing program folder")?;
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(error)?;
    file.write_all(exe).map_err(error)?;
    file.as_file().sync_all().map_err(error)?;
    let prior = env!("CARGO_PKG_VERSION");
    let backup = current.with_extension(format!("{prior}.bak"));
    if backup.exists() {
        return Err("Existing backup found. Original preserved.".into());
    }
    let receipt = Receipt {
        prior: prior.into(),
        next: next.into(),
        original: hash(&std::fs::read(current).map_err(error)?),
        replacement: hash(exe),
    };
    let marker = receipt_path(current);
    crate::storage::atomic_write(&marker, &serde_json::to_vec(&receipt).map_err(error)?)
        .map_err(error)?;
    std::fs::rename(current, &backup).map_err(error)?;
    if let Err(e) = file.persist_noclobber(current) {
        std::fs::rename(&backup, current).map_err(|restore| {
            format!(
                "Update failed ({e}). Original is at {} ({restore}).",
                backup.display()
            )
        })?;
        let _ = std::fs::remove_file(marker);
        return Err(error(e));
    }
    Ok(())
}
fn clean_verified(current: &Path, version: &str) -> Result<(), String> {
    let marker = receipt_path(current);
    if !marker.try_exists().map_err(error)? {
        return Ok(());
    }
    let receipt: Receipt =
        serde_json::from_slice(&std::fs::read(&marker).map_err(error)?).map_err(error)?;
    let prior = Version::parse(&receipt.prior).map_err(error)?;
    if receipt.next != format!("v{version}") || prior >= Version::parse(version).map_err(error)? {
        return Ok(());
    }
    let backup = current.with_extension(format!("{prior}.bak"));
    if backup.try_exists().map_err(error)? {
        if backup.is_symlink()
            || hash(&std::fs::read(current).map_err(error)?) != receipt.replacement
            || hash(&std::fs::read(&backup).map_err(error)?) != receipt.original
        {
            return Err("Update files changed. Keeping backup.".into());
        }
        std::fs::remove_file(backup).map_err(error)?;
    }
    std::fs::remove_file(marker).map_err(error)
}
pub fn cleanup() -> Result<(), String> {
    clean_verified(
        &std::env::current_exe().map_err(error)?,
        env!("CARGO_PKG_VERSION"),
    )
}
fn client(seconds: u64) -> Result<Client, String> {
    Client::builder()
        .user_agent("Sideye")
        .https_only(true)
        .timeout(Duration::from_secs(seconds))
        .build()
        .map_err(error)
}
fn latest() -> Result<Option<String>, String> {
    let release: Release =
        serde_json::from_slice(&fetch(&client(6)?, LATEST, 1024 * 1024)?).map_err(error)?;
    Ok(newer(&release)?.then_some(release.tag_name))
}
#[tauri::command]
pub async fn check_update() -> Result<Option<String>, String> {
    if INSTALLED.load(Ordering::SeqCst) {
        return Err("Update installed. Quit and reopen Sideye to use it.".into());
    }
    tauri::async_runtime::spawn_blocking(latest)
        .await
        .map_err(error)?
}

fn silent_check(app: &tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    let store = app.state::<crate::Store>();
    if store.load()?.preferences.auto_updates == Some(false) {
        return Ok(());
    }
    let Some(tag) = latest()? else { return Ok(()) };
    let window = app.get_webview_window("main").ok_or("Window unavailable")?;
    tauri::async_runtime::block_on(install_update(window, tag.clone()))?;
    store.log(&format!("Installed {tag} silently. Active on next launch."))
}

pub fn background(app: tauri::AppHandle) {
    use tauri::Manager;
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(15 * 60));
            if INSTALLED.load(Ordering::SeqCst) {
                break;
            }
            if !installing()
                && let Err(e) = silent_check(&app)
            {
                let _ = app
                    .state::<crate::Store>()
                    .log(&format!("Background update: {e}"));
            }
        }
    });
}
fn run(window: &tauri::WebviewWindow, tag: String) -> Result<(), String> {
    if !cfg!(all(windows, target_arch = "x86_64")) {
        return Err("Portable updates require Windows x64.".into());
    }
    if !newer(&Release {
        tag_name: tag.clone(),
        prerelease: false,
        draft: false,
    })? {
        return Err("Expected a newer stable release.".into());
    }
    let client = client(60)?;
    let url = format!(
        "https://github.com/AlluvianDev/Sideye/releases/download/{tag}/Sideye-windows-x64.exe"
    );
    let signature = fetch(&client, &format!("{url}.sig"), 64)?;
    let exe = fetch(&client, &url, 64 * 1024 * 1024)?;
    let _ = window.emit("update-stage", "verify");
    verify(&KEY, &tag, &exe, &signature)?;
    let _ = window.emit("update-stage", "install");
    install(&std::env::current_exe().map_err(error)?, &exe, &tag)
}
#[tauri::command]
pub async fn install_update(window: tauri::WebviewWindow, tag: String) -> Result<(), String> {
    if INSTALLING.swap(true, Ordering::SeqCst) {
        return Err("Another update is already running.".into());
    }
    let result = tauri::async_runtime::spawn_blocking(move || run(&window, tag))
        .await
        .map_err(error)
        .and_then(|r| r);
    if result.is_ok() {
        INSTALLED.store(true, Ordering::SeqCst)
    } else {
        INSTALLING.store(false, Ordering::SeqCst)
    }
    result
}
#[tauri::command]
pub fn restart_updated(app: tauri::AppHandle) -> Result<(), String> {
    if !INSTALLED.swap(false, Ordering::SeqCst) {
        return Err("No verified update is ready.".into());
    }
    crate::desktop::restore_before_exit(&app);
    app.request_restart();
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swap_preserves_previous_and_refuses_to_overwrite_backup() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("fixture.exe");
        std::fs::write(&exe, b"previous").unwrap();
        install(&exe, b"new", "v2.0.0").unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"new");
        let backup = exe.with_extension(format!("{}.bak", env!("CARGO_PKG_VERSION")));
        assert_eq!(std::fs::read(backup).unwrap(), b"previous");
        assert!(install(&exe, b"other", "v2.0.0").is_err());
        assert_eq!(std::fs::read(&exe).unwrap(), b"new");
    }
    #[test]
    fn cleanup_only_after_matching_boot_and_unchanged_files() {
        let root = tempfile::tempdir().unwrap();
        let exe = root.path().join("app.exe");
        let backup = exe.with_extension(format!("{}.bak", env!("CARGO_PKG_VERSION")));
        std::fs::write(&exe, b"old").unwrap();
        install(&exe, b"new", "v2.0.0").unwrap();
        clean_verified(&exe, env!("CARGO_PKG_VERSION")).unwrap();
        assert!(backup.exists());
        std::fs::write(&backup, b"personal").unwrap();
        assert!(clean_verified(&exe, "2.0.0").is_err());
        assert!(backup.exists());
        std::fs::write(&backup, b"old").unwrap();
        clean_verified(&exe, "2.0.0").unwrap();
        assert!(!backup.exists());
        assert!(!receipt_path(&exe).exists());
        assert_eq!(std::fs::read(&exe).unwrap(), b"new");
    }
    #[test]
    fn only_new_stable() {
        let mut r = Release {
            tag_name: "v0.9.0".into(),
            prerelease: false,
            draft: false,
        };
        assert!(!newer(&r).unwrap());
        r.tag_name = "v2.0.0".into();
        assert!(newer(&r).unwrap());
        r.prerelease = true;
        assert!(!newer(&r).unwrap());
    }
    #[test]
    fn release_requires_matching_version_and_bytes() {
        use ring::signature::{Ed25519KeyPair, KeyPair};
        let pair = Ed25519KeyPair::from_seed_unchecked(&[42; 32]).unwrap();
        let key = pair.public_key().as_ref();
        let sig = pair.sign(b"v2.0.0\nfixture");
        assert!(verify(key, "v2.0.0", b"fixture", sig.as_ref()).is_ok());
        assert!(verify(key, "v2.0.1", b"fixture", sig.as_ref()).is_err());
        assert!(verify(key, "v2.0.0", b"modified", sig.as_ref()).is_err());
    }
}
