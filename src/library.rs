use crate::{
    apps::Target,
    error,
    layout::{Profile, Settings},
    storage::{Store, atomic_write},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub type Paths = BTreeMap<String, PathBuf>;
pub fn read_paths(store: &Store) -> Result<Paths, String> {
    match fs::read(store.0.join("launchers.json")) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(error),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Paths::new()),
        Err(e) => Err(error(e)),
    }
}
#[tauri::command]
pub fn launchers(store: tauri::State<'_, Store>) -> Result<Paths, String> {
    read_paths(&store)
}

fn save_paths(store: &Store, paths: &Paths) -> Result<(), String> {
    atomic_write(
        &store.0.join("launchers.json"),
        &serde_json::to_vec_pretty(paths).map_err(error)?,
    )
    .map_err(error)
}

#[tauri::command]
pub fn forget_launcher(store: tauri::State<'_, Store>, name: String) -> Result<(), String> {
    let mut paths = read_paths(&store)?;
    paths.remove(&name);
    save_paths(&store, &paths)
}

fn executable(path: &Path) -> Result<String, String> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("Invalid filename.")?;
    if !path.is_absolute()
        || !path.is_file()
        || (cfg!(windows)
            && (!name.to_lowercase().ends_with(".exe")
                || path.to_string_lossy().starts_with(r"\\")))
    {
        return Err("Choose a local application executable.".into());
    }
    Ok(name.to_owned())
}
#[tauri::command]
pub async fn pick_launcher(store: tauri::State<'_, Store>) -> Result<Option<String>, String> {
    let picker =
        rfd::AsyncFileDialog::new().set_title("Choose a trusted executable to launch for this app");
    #[cfg(windows)]
    let picker = picker.add_filter("Application", &["exe"]);
    let Some(file) = picker.pick_file().await else {
        return Ok(None);
    };
    let path = file.path();
    let name = executable(path)?;
    let mut paths = read_paths(&store)?;
    paths.insert(name.clone(), path.to_owned());
    save_paths(&store, &paths)?;
    Ok(Some(name))
}

pub fn start(path: &Path, name: &str) -> Result<(), String> {
    if executable(path)? != name {
        return Err("The saved executable no longer matches this app.".into());
    }
    Command::new(path)
        .current_dir(path.parent().ok_or("Invalid launch directory")?)
        .spawn()
        .map_err(error)?;
    Ok(())
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Package {
    sideye: u8,
    layout: Profile,
}
fn checked(mut p: Profile) -> Result<Profile, String> {
    p.game = None;
    for a in &p.apps {
        if let Target::Process(n) = a
            && n.contains(['/', '\\', ':'])
        {
            return Err("Shared layouts cannot contain file paths.".into());
        }
    }
    if p.name.chars().any(char::is_control) {
        return Err("Invalid layout name.".into());
    }
    Settings {
        profiles: vec![p.clone()],
        active: 0,
        ..Default::default()
    }
    .validate()?;
    Ok(p)
}
fn pack(p: Profile) -> Result<String, String> {
    serde_json::to_string_pretty(&Package {
        sideye: 1,
        layout: checked(p)?,
    })
    .map_err(error)
}
#[tauri::command]
pub fn parse_layout(text: String) -> Result<Profile, String> {
    if text.len() > 65536 {
        return Err("Layout exceeds 64 KB.".into());
    }
    let pack: Package =
        serde_json::from_str(&text).map_err(|e| format!("Invalid Sideye preset: {e}"))?;
    if pack.sideye != 1 {
        return Err("Unsupported preset version.".into());
    }
    checked(pack.layout)
}
#[tauri::command]
pub async fn export_layout(layout: Profile) -> Result<bool, String> {
    let json = pack(layout)?;
    let Some(file) = rfd::AsyncFileDialog::new()
        .add_filter("Sideye preset", &["json"])
        .set_file_name("layout.sideye.json")
        .save_file()
        .await
    else {
        return Ok(false);
    };
    if !file
        .path()
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    {
        return Err("Save as a JSON file.".into());
    }
    atomic_write(file.path(), json.as_bytes()).map_err(error)?;
    Ok(true)
}
// Fetch only on demand. Parse issue bodies as data, never as HTML.
// Public submissions cannot select local executables or game triggers.
#[derive(Deserialize)]
struct Submission {
    body: Option<String>,
}
fn community_entries(issues: Vec<Submission>) -> Vec<Profile> {
    issues
        .into_iter()
        .filter_map(|issue| {
            let body = issue.body?;
            let json = if let Some((_, rest)) = body.split_once("```json") {
                rest.split_once("```")?.0
            } else {
                &body
            };
            let p = parse_layout(json.trim().to_owned()).ok()?;
            (!p.apps.iter().any(|t| matches!(t, Target::Process(_)))).then_some(p)
        })
        .take(24)
        .collect()
}
#[tauri::command]
pub async fn community() -> Result<Vec<Profile>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let client = reqwest::blocking::Client::builder()
            .https_only(true)
            .timeout(std::time::Duration::from_secs(15))
            .user_agent("Sideye")
            .build().map_err(error)?;
        const FEED:&str="https://api.github.com/repos/AlluvianDev/Sideye/issues?state=open&labels=sideye-layout&per_page=24";
        let bytes=crate::updates::fetch(&client,FEED,2 * 1024 * 1024)?;
        Ok(community_entries(serde_json::from_slice(&bytes).map_err(error)?))
    }).await.map_err(error)?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn share_only_layout() {
        let mut p = Settings::default().profiles.remove(1);
        p.game = Some("game.exe".into());
        let json = pack(p.clone()).unwrap();
        assert!(!json.contains("game.exe"));
        p.game = None;
        assert_eq!(parse_layout(json).unwrap(), p);
        p.apps[0] = Target::Process("C:/secret/test.exe".into());
        assert!(pack(p).is_err());
        assert!(parse_layout("{}".into()).is_err());
    }
    #[test]
    fn gallery_filters_untrusted_processes() {
        let mut p = Settings::default().profiles.remove(0);
        let safe = Submission {
            body: Some(pack(p.clone()).unwrap()),
        };
        p.apps[0] = Target::Process("player.exe".into());
        let local = Submission {
            body: Some(pack(p).unwrap()),
        };
        assert_eq!(
            community_entries(vec![safe, local, Submission { body: None }]).len(),
            1
        );
    }
    #[test]
    fn missing_program_is_rejected() {
        assert!(executable(Path::new("unknown.exe")).is_err())
    }
}
