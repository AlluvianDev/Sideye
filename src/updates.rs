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
fn install(current: &std::path::Path, exe: &[u8]) -> Result<(), String> {
    let dir = current.parent().ok_or("Missing program folder")?;
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(error)?;
    file.write_all(exe).map_err(error)?;
    file.as_file().sync_all().map_err(error)?;
    let backup = current.with_extension(format!("{}.bak", env!("CARGO_PKG_VERSION")));
    if backup.exists() {
        return Err(format!(
            "Backup already exists at {}. Move it before updating.",
            backup.display()
        ));
    }
    std::fs::rename(current, &backup).map_err(error)?;
    if let Err(e) = file.persist_noclobber(current) {
        std::fs::rename(&backup, current).map_err(|restore| {
            format!(
                "Update failed ({e}). Original is at {} ({restore}).",
                backup.display()
            )
        })?;
        return Err(error(e));
    }
    Ok(())
}
fn run(install_now: bool) -> Result<String, String> {
    let client = Client::builder()
        .user_agent("Sideye")
        .https_only(true)
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(error)?;
    let release: Release =
        serde_json::from_slice(&fetch(&client, LATEST, 1024 * 1024)?).map_err(error)?;
    if !newer(&release)? {
        return Ok(format!(
            "Up to date. Latest stable release is {}.",
            release.tag_name
        ));
    }
    let tag = release.tag_name;
    if !install_now {
        return Ok(format!(
            "{tag} available. Choose Install update to continue."
        ));
    }
    if !cfg!(all(windows, target_arch = "x86_64")) {
        return Err("Portable updates require Windows x64.".into());
    }
    let url = format!(
        "https://github.com/AlluvianDev/Sideye/releases/download/{tag}/Sideye-windows-x64.exe"
    );
    let signature = fetch(&client, &format!("{url}.sig"), 64)?;
    let exe = fetch(&client, &url, 64 * 1024 * 1024)?;
    verify(&KEY, &tag, &exe, &signature)?;
    install(&std::env::current_exe().map_err(error)?, &exe)?;
    Ok(format!(
        "Installed {tag}. Quit and reopen Sideye to finish."
    ))
}

#[tauri::command]
pub async fn update(install_now: bool) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || run(install_now))
        .await
        .map_err(error)?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swap_preserves_previous_and_refuses_to_overwrite_backup() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("fixture.exe");
        std::fs::write(&exe, b"previous").unwrap();
        install(&exe, b"new").unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"new");
        let backup = exe.with_extension(format!("{}.bak", env!("CARGO_PKG_VERSION")));
        assert_eq!(std::fs::read(backup).unwrap(), b"previous");
        assert!(install(&exe, b"other").is_err());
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
