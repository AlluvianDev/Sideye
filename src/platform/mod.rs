#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::*;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(not(windows))]
pub fn minimum(_: &crate::apps::Window, _: f64) -> crate::fit::Minimum {
    Default::default()
}

#[cfg(not(windows))]
pub use place as tile;

#[cfg(not(windows))]
pub type Previous = (crate::apps::Window, crate::layout::Rect);
#[cfg(not(windows))]
pub fn previous(windows: &[crate::apps::Window]) -> Result<Vec<Previous>, String> {
    let all = frames(1.)?;
    Ok(windows
        .iter()
        .filter_map(|w| {
            all.iter()
                .find(|(other, _)| other.id == w.id && other.app == w.app)
                .cloned()
        })
        .collect())
}
#[cfg(not(windows))]
pub fn restore(item: &Previous) -> Result<(), String> {
    if !list()?
        .iter()
        .any(|w| w.id == item.0.id && w.app == item.0.app)
    {
        return Err(format!("{} closed or restarted.", item.0.app));
    }
    place(&item.0, item.1)
}
