use crate::layout::Settings;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub struct Store(pub PathBuf, pub Mutex<()>);
impl Store {
    fn file(&self) -> PathBuf {
        self.0.join("layouts.json")
    }
    pub fn load(&self) -> Result<Settings, String> {
        match fs::read(self.file()) {
            Ok(bytes) => {
                let mut data:Settings=serde_json::from_slice(&bytes).map_err(|e|format!("Could not read layouts.json ({e}). Restore it or move it aside and restart."))?;
                data.validate()?;
                data.upgrade();
                Ok(data)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(e) => Err(format!("Cannot load settings: {e}")),
        }
    }
    pub fn save(&self, data: &Settings) -> Result<(), String> {
        data.validate()?;
        let bytes = serde_json::to_vec_pretty(data).map_err(|e| e.to_string())?;
        atomic_write(&self.file(), &bytes).map_err(|e| format!("Cannot save layouts: {e}"))
    }
    pub fn log(&self, msg: &str) -> Result<(), String> {
        let _lock = self.1.lock().unwrap_or_else(|e| e.into_inner());
        self.append(msg)
            .map_err(|e| format!("Could not write the error log: {e}"))
    }
    fn append(&self, msg: &str) -> std::io::Result<()> {
        fs::create_dir_all(&self.0)?;
        let path = self.0.join("errors.log");
        if path.metadata().is_ok_and(|m| m.len() > 512 * 1024) {
            fs::rename(&path, self.0.join("errors.previous.log"))?;
        }
        let mut f = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        writeln!(
            f,
            "{}  {}",
            chrono::Local::now().to_rfc3339(),
            msg.replace(['\n', '\r'], " ")
        )
    }
    pub fn read_log(&self) -> Result<String, String> {
        match fs::read_to_string(self.0.join("errors.log")) {
            Ok(data) => Ok(data.lines().rev().take(100).collect::<Vec<_>>().join("\n")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
            Err(e) => Err(e.to_string()),
        }
    }
}
pub fn atomic_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let dir = path.parent().ok_or(std::io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_and_reject_corruption() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store(dir.path().into(), Mutex::new(()));
        let mut s = store.load().unwrap();
        store.save(&s).unwrap();
        s.active = 2;
        store.save(&s).unwrap();
        assert_eq!(s, store.load().unwrap());
        fs::write(store.file(), "bad").unwrap();
        assert!(store.load().is_err());
    }
    #[test]
    fn legacy_three_columns_open_as_three_panes_and_stay_editable() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store(dir.path().into(), Mutex::new(()));
        let legacy = r#"{"active":0,"display":"second","launch":true,"profiles":[{"name":"Other","pattern":"single","apps":["discord"],"gap":8,"split":50},{"name":"Game night","pattern":"triple","split":33,"gap":8,"apps":["youtube","vesktop",{"process":"spotifast.exe"}],"game":"deadlock.exe"}]}"#;
        fs::write(store.file(), legacy).unwrap();
        let mut s = store.load().unwrap();
        assert_eq!(fs::read_to_string(store.file()).unwrap(), legacy);
        assert_eq!(s.active, 1);
        let p = &mut s.profiles[1];
        assert_eq!(p.pattern, crate::layout::Pattern::Sidebar);
        assert_eq!(p.split, 50);
        assert_eq!(p.game.as_deref(), Some("deadlock.exe"));
        assert_eq!(
            p.apps[2],
            crate::apps::Target::Process("spotifast.exe".into())
        );
        p.split = 61;
        s.active = 0;
        store.save(&s).unwrap();
        assert_eq!(store.load().unwrap(), s);
    }
    #[test]
    fn older_profiles_reserve_hotbar_without_losing_custom_spacing() {
        let mut settings = Settings {
            schema: 1,
            full_display: false,
            ..Settings::default()
        };
        settings.profiles[0].gap = 8;
        settings.profiles[1].gap = 12;
        settings.upgrade();
        assert!(!settings.full_display);
        assert_eq!(settings.profiles[0].gap, 0);
        assert_eq!(settings.profiles[1].gap, 12);
        settings.schema = 2;
        settings.full_display = true;
        settings.profiles[0].gap = 8;
        settings.upgrade();
        assert!(!settings.full_display);
        assert_eq!(settings.profiles[0].gap, 8);
        settings.full_display = true;
        settings.upgrade();
        assert!(settings.full_display);
    }
    #[test]
    fn timestamped_log_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store(dir.path().into(), Mutex::new(()));
        store.log("one").unwrap();
        store.log("two\nlines").unwrap();
        assert!(
            store
                .read_log()
                .unwrap()
                .lines()
                .next()
                .unwrap()
                .ends_with("two lines")
        );
    }
}
