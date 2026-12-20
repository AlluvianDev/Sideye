//! Minimums from Windows are advisory. Prefer actual tile measurements, keyed by
//! app and target DPI. Do not persist window titles, paths, or window handles.
use crate::{
    apps::Target,
    error,
    storage::{Store, atomic_write},
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path, sync::Mutex};
static LOCK: Mutex<()> = Mutex::new(());
#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug)]
pub struct Limit {
    pub w: i32,
    pub h: i32,
    pub measured: bool,
}
type Table = BTreeMap<String, Limit>;
fn key(app: &Target, scale: f64) -> String {
    format!(
        "{}@{}",
        app.label().to_lowercase().trim_end_matches(".exe"),
        (96. * scale).round() as i32
    )
}
fn modify<T>(dir: &Path, edit: impl FnOnce(&mut Table) -> T) -> Result<T, String> {
    let _guard = LOCK.lock().map_err(error)?;
    let file = dir.join("minimums.json");
    let mut table: Table = match std::fs::read(&file) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(error)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Table::new(),
        Err(e) => return Err(error(e)),
    };
    let before = table.clone();
    let result = edit(&mut table);
    if table != before {
        atomic_write(&file, &serde_json::to_vec_pretty(&table).map_err(error)?).map_err(error)?;
    }
    Ok(result)
}
#[cfg(windows)]
pub fn learn(
    dir: &Path,
    app: &Target,
    scale: f64,
    window: &crate::apps::Window,
    requested: crate::layout::Rect,
) {
    let Some(actual) = crate::platform::visible_size(window) else {
        return;
    };
    let hint = crate::platform::minimum(window, scale);
    let axis = |want: i32, got: i32, min: i32| {
        if got > want + 3 && min > 0 && (got - min).abs() <= 3 {
            got
        } else {
            0
        }
    };
    let w = axis(requested.w, actual.w, hint.w);
    let h = axis(requested.h, actual.h, hint.h);
    if w > 0 || h > 0 {
        let result = modify(dir, |t| {
            let item = t.entry(key(app, scale)).or_default();
            if !item.measured {
                *item = Limit::default()
            }
            item.measured = true;
            item.w = item.w.max(w);
            item.h = item.h.max(h);
        });
        if let Err(e) = result {
            let _ = Store(dir.into(), Default::default()).log(&e);
        }
    }
}
#[tauri::command]
pub async fn app_limits(
    store: tauri::State<'_, Store>,
    apps: Vec<Target>,
    scale: f64,
) -> Result<Vec<Limit>, String> {
    if apps.len() > 12 || !(0.5..=8.).contains(&scale) {
        return Err("Invalid display or application count.".into());
    }
    if !cfg!(windows) {
        return Ok(vec![]);
    }
    let dir = store.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let windows = crate::platform::list()?;
        let hints: Vec<_> = apps
            .iter()
            .map(|app| {
                let hint = windows
                    .iter()
                    .find(|w| app.score(w) > 0)
                    .map(|w| crate::platform::minimum(w, scale))
                    .unwrap_or_default();
                (
                    key(app, scale),
                    Limit {
                        w: hint.w,
                        h: hint.h,
                        measured: false,
                    },
                )
            })
            .collect();
        modify(&dir, |table| {
            hints
                .into_iter()
                .map(|(k, hint)| {
                    let cached = table.get(&k).copied().unwrap_or_default();
                    if cached.measured || hint.w == 0 || hint.h == 0 {
                        return cached;
                    }
                    table.insert(k, hint);
                    hint
                })
                .collect()
        })
    })
    .await
    .map_err(error)?
}
// Allocate the right stack without reducing either window below a size it
// actually enforced. Windows drag hints alone are not strict constraints.
pub fn fit_sidebar(
    dir: &Path,
    profile: &crate::layout::Profile,
    rects: &mut [crate::layout::Rect],
    scale: f64,
) -> Result<(), String> {
    if profile.pattern != crate::layout::Pattern::Sidebar {
        return Ok(());
    }
    let (top, bottom) = modify(dir, |t| {
        let min = |i: usize| {
            t.get(&key(&profile.apps[i], scale))
                .filter(|l| l.measured)
                .map_or(60, |l| l.h.max(60))
        };
        (min(1), min(2))
    })?;
    let total = rects[1].h + rects[2].h;
    if top > total - bottom {
        return Err(format!(
            "The right stack has {total} pixels available. These apps require {top} and {bottom}. Choose a taller layout."
        ));
    }
    let new_height = rects[1].h.clamp(top, total - bottom);
    rects[2].y += new_height - rects[1].h;
    rects[2].h = total - new_height;
    rects[1].h = new_height;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_borrows_height_without_overlapping() {
        let dir = tempfile::tempdir().unwrap();
        let profile = crate::layout::Settings::default().profiles.remove(1);
        let mut r = crate::layout::zones(
            crate::layout::Rect {
                x: 2560,
                y: 415,
                w: 1920,
                h: 982,
            },
            1.,
            &profile,
        )
        .unwrap();
        modify(dir.path(), |t| {
            t.insert(
                key(&profile.apps[2], 1.),
                Limit {
                    w: 762,
                    h: 552,
                    measured: true,
                },
            )
        })
        .unwrap();
        fit_sidebar(dir.path(), &profile, &mut r, 1.).unwrap();
        assert_eq!((r[1].h, r[2].h), (430, 552));
        assert_eq!(r[1].y + r[1].h, r[2].y);
        assert_eq!(r[2].y + r[2].h, 1397);
    }
    #[test]
    fn cache_is_local_and_scaled() {
        let dir = tempfile::tempdir().unwrap();
        let a = Target::Process("Player.exe".into());
        let tag = key(&a, 1.);
        assert_ne!(tag, key(&a, 1.25));
        let limit = Limit {
            w: 762,
            h: 552,
            measured: true,
        };
        modify(dir.path(), |t| t.insert(tag.clone(), limit)).unwrap();
        assert_eq!(modify(dir.path(), |t| t[&tag]).unwrap(), limit);
    }
}
