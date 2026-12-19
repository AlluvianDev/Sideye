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
