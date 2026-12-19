use crate::{apps::Window, layout::Rect};
use std::process::Command;
pub fn authorize() -> Result<(), String> {
    if std::env::var("XDG_SESSION_TYPE").is_ok_and(|t| t == "wayland")
        || std::env::var_os("WAYLAND_DISPLAY").is_some()
    {
        return Err("Wayland does not allow general window placement. Sign in to an X11 session and install wmctrl.".into());
    }
    Ok(())
}
fn wm(args: &[&str]) -> Result<String, String> {
    let out = Command::new("wmctrl")
        .args(args)
        .output()
        .map_err(|e| format!("Install wmctrl for X11: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "Window manager rejected the request. {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
pub fn list() -> Result<Vec<Window>, String> {
    authorize()?;
    Ok(wm(&["-lx"])?
        .lines()
        .filter_map(|l| {
            let mut fields = l.split_whitespace();
            let id = fields.next()?.into();
            fields.next()?;
            let class = fields.next()?;
            let app = class.rsplit('.').next()?.to_string();
            fields.next()?;
            let title = fields.collect::<Vec<_>>().join(" ");
            if app.eq_ignore_ascii_case("sideye") || title.is_empty() || app == "N/A" {
                return None;
            }
            Some(Window { id, app, title })
        })
        .collect())
}
pub fn place(w: &Window, r: Rect) -> Result<(), String> {
    wm(&[
        "-i",
        "-r",
        &w.id,
        "-b",
        "remove,maximized_vert,maximized_horz",
    ])?;
    wm(&[
        "-i",
        "-r",
        &w.id,
        "-e",
        &format!("0,{},{},{},{}", r.x, r.y, r.w, r.h),
    ])?;
    Ok(())
}
pub fn bring_forward(group: &[Window]) -> Result<(), String> {
    for w in group.iter().rev() {
        wm(&["-i", "-a", &w.id])?;
    }
    Ok(())
}
pub fn native(name: &str) -> bool {
    Command::new(name.to_lowercase()).spawn().is_ok()
}
pub fn web(url: &str) -> Result<(), String> {
    for bin in [
        "google-chrome",
        "chromium",
        "chromium-browser",
        "brave-browser",
        "microsoft-edge",
    ] {
        if Command::new(bin)
            .arg(format!("--app={url}"))
            .spawn()
            .is_ok()
        {
            return Ok(());
        }
    }
    Err("Install a Chromium browser or open the site in its own window.".into())
}

pub fn frames(_: f64) -> Result<Vec<(Window, Rect)>, String> {
    let all = list()?;
    Ok(wm(&["-lG"])?
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let id = it.next()?;
            let desk = it.next()?;
            if desk == "-1" {
                return None;
            }
            let r = Rect {
                x: it.next()?.parse().ok()?,
                y: it.next()?.parse().ok()?,
                w: it.next()?.parse().ok()?,
                h: it.next()?.parse().ok()?,
            };
            Some((all.iter().find(|w| w.id == id)?.clone(), r))
        })
        .collect())
}
