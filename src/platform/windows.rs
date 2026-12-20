use crate::{apps::Window, layout::Rect};
use std::{env, path::PathBuf, process::Command};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, LPARAM, RECT},
    Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute},
    System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    },
    UI::WindowsAndMessaging::*,
};

pub fn authorize() -> Result<(), String> {
    Ok(())
}

fn process(hwnd: HWND) -> Option<String> {
    let mut pid = 0;
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    // SAFETY: buffers live through each synchronous API call. The process handle is closed once.
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == std::process::id() {
            return None;
        }
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        if ok == 0 {
            return None;
        }
    }
    String::from_utf16_lossy(&buf[..len as usize])
        .rsplit('\\')
        .next()
        .map(str::to_owned)
}
unsafe extern "system" fn collect(hwnd: HWND, ctx: LPARAM) -> i32 {
    // SAFETY: EnumWindows supplies HWND and the exclusive Vec pointer from list.
    unsafe {
        if IsWindowVisible(hwnd) == 0
            || GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0
        {
            return 1;
        }
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as u32, (&raw mut cloaked).cast(), 4);
        if cloaked != 0 {
            return 1;
        }
        let mut text = [0u16; 1024];
        let len = GetWindowTextW(hwnd, text.as_mut_ptr(), text.len() as i32);
        if len > 0
            && let Some(app) = process(hwnd)
        {
            let out = &mut *(ctx as *mut Vec<Window>);
            out.push(Window {
                id: (hwnd as usize).to_string(),
                app,
                title: String::from_utf16_lossy(&text[..len as usize]),
            });
        }
    }
    1
}
pub fn list() -> Result<Vec<Window>, String> {
    let mut out = Vec::new();
    // SAFETY: synchronous enumeration never retains the pointer.
    if unsafe { EnumWindows(Some(collect), (&raw mut out) as LPARAM) } == 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(out)
}
fn bounds(h: HWND) -> Result<(RECT, RECT), String> {
    let mut outer = RECT::default();
    let mut visible = outer;
    // SAFETY: both output buffers are sized RECTs.
    unsafe {
        if GetWindowRect(h, &mut outer) == 0 {
            return Err("Window disappeared. Try again.".into());
        }
        if DwmGetWindowAttribute(
            h,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            (&raw mut visible).cast(),
            size_of::<RECT>() as u32,
        ) != 0
        {
            visible = outer
        }
    }
    Ok((outer, visible))
}
pub fn frames(_: f64) -> Result<Vec<(Window, Rect)>, String> {
    Ok(list()?
        .into_iter()
        .filter_map(|w| {
            let hwnd = w.id.parse::<usize>().ok()? as HWND;
            // SAFETY: read-only queries of handles returned by EnumWindows.
            if unsafe {
                IsIconic(hwnd) != 0
                    || hwnd == GetShellWindow()
                    || !GetWindow(hwnd, GW_OWNER).is_null()
            } {
                return None;
            }
            let (_, r) = bounds(hwnd).ok()?;
            Some((
                w,
                Rect {
                    x: r.left,
                    y: r.top,
                    w: r.right - r.left,
                    h: r.bottom - r.top,
                },
            ))
        })
        .collect())
}
pub fn visible_size(w: &Window) -> Option<crate::fit::Minimum> {
    let (_, r) = bounds(window_handle(w).ok()?).ok()?;
    Some(crate::fit::Minimum {
        w: r.right - r.left,
        h: r.bottom - r.top,
    })
}
pub fn minimum(w: &Window, scale: f64) -> crate::fit::Minimum {
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
    let mut hint = MINMAXINFO::default();
    let Ok(id) = w.id.parse::<usize>() else {
        return Default::default();
    };
    let h = id as HWND;
    let Ok((o, v)) = bounds(h) else {
        return Default::default();
    };
    // SAFETY: WM_GETMINMAXINFO is marshalled by Windows. The destination is
    // an initialized MINMAXINFO and the timeout bounds unresponsive windows.
    unsafe {
        if SendMessageTimeoutW(
            h,
            WM_GETMINMAXINFO,
            0,
            (&raw mut hint) as LPARAM,
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            250,
            std::ptr::null_mut(),
        ) == 0
        {
            return Default::default();
        }
        let dpi = GetDpiForWindow(h);
        let ratio = if dpi > 0 {
            scale * 96. / dpi as f64
        } else {
            1.
        };
        let (dw, dh) = if IsZoomed(h) != 0 || IsIconic(h) != 0 {
            (0, 0)
        } else {
            (
                (o.right - o.left - v.right + v.left).max(0),
                (o.bottom - o.top - v.bottom + v.top).max(0),
            )
        };
        let dim = |n: i32, pad: i32| ((n.saturating_sub(pad).max(0)) as f64 * ratio).ceil() as i32;
        crate::fit::Minimum {
            w: dim(hint.ptMinTrackSize.x, dw),
            h: dim(hint.ptMinTrackSize.y, dh),
        }
    }
}
pub fn place(w: &Window, r: Rect) -> Result<(), String> {
    position(w, r, false)
}
pub fn tile(w: &Window, r: Rect) -> Result<(), String> {
    position(w, r, true)
}
fn position(w: &Window, r: Rect, exact: bool) -> Result<(), String> {
    let h = window_handle(w)?;
    // SAFETY: handle was obtained from EnumWindows and rechecked above. No borrowed
    // pointers cross threads. Recompute invisible frame margins after a DPI change.
    unsafe {
        if IsZoomed(h) != 0 || IsIconic(h) != 0 {
            ShowWindowAsync(h, SW_SHOWNOACTIVATE);
            std::thread::sleep(std::time::Duration::from_millis(180));
        }
        // Sidebar uses an explicit desktop tile, including sizes below the
        // app's interactive drag minimum. WM_WINDOWPOSCHANGED still fires so
        // the app can reflow. No styles or app preferences are changed.
        let flags =
            SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS | if exact { SWP_NOSENDCHANGING } else { 0 };
        for _ in 0..3 {
            let (o, v) = bounds(h)?;
            let dx = v.left - o.left;
            let dy = v.top - o.top;
            if SetWindowPos(
                h,
                HWND_TOP,
                r.x - dx,
                r.y - dy,
                r.w + dx + o.right - v.right,
                r.h + dy + o.bottom - v.bottom,
                flags,
            ) == 0
            {
                return Err(format!(
                    "Could not move window ({}). Check whether the app is elevated.",
                    std::io::Error::last_os_error()
                ));
            }
            std::thread::sleep(std::time::Duration::from_millis(110));
            let (_, v) = bounds(h)?;
            if fits(v, r) {
                return Ok(());
            }
        }
    }
    verify_tile(w, r)
}
pub fn verify_tile(w: &Window, r: Rect) -> Result<(), String> {
    let h = window_handle(w)?;
    let (_, actual) = bounds(h)?;
    if fits(actual, r) {
        return Ok(());
    }
    Err(format!(
        "Requested {} × {} at ({}, {}), but Windows reports {} × {} at ({}, {}). Exit full screen, check elevation or try a larger pane.",
        r.w,
        r.h,
        r.x,
        r.y,
        actual.right - actual.left,
        actual.bottom - actual.top,
        actual.left,
        actual.top
    ))
}
fn fits(v: RECT, r: Rect) -> bool {
    [
        v.left - r.x,
        v.top - r.y,
        v.right - r.x - r.w,
        v.bottom - r.y - r.h,
    ]
    .iter()
    .all(|n| n.abs() <= 3)
}
fn window_handle(w: &Window) -> Result<HWND, String> {
    let hwnd = w.id.parse::<usize>().map_err(|e| e.to_string())? as HWND;
    if process(hwnd).as_ref() != Some(&w.app) {
        return Err(format!(
            "{} closed or changed windows. Reapply the layout.",
            w.app
        ));
    }
    Ok(hwnd)
}

// Sample the interiors, away from shadows and resize borders. A window can
// have a desktop-sized bounding box but no visible surface over a tile.
fn samples(r: RECT) -> impl Iterator<Item = windows_sys::Win32::Foundation::POINT> {
    (0..5).flat_map(move |col| {
        (0..5).map(move |row| windows_sys::Win32::Foundation::POINT {
            x: r.left + (2 * col + 1) * (r.right - r.left) / 10,
            y: r.top + (2 * row + 1) * (r.bottom - r.top) / 10,
        })
    })
}

#[derive(Debug)]
struct Obstruction {
    pane: usize,
    other: String,
}
fn covered_by_other_app(group: &[Window]) -> Result<Vec<Obstruction>, String> {
    let handles = group
        .iter()
        .map(window_handle)
        .collect::<Result<Vec<_>, _>>()?;
    let mut covered = Vec::new();
    for (pane, &h) in handles.iter().enumerate() {
        let (_, target) = bounds(h)?;
        let mut hits = std::collections::HashMap::new();
        for point in samples(target) {
            // SAFETY: point is in physical screen coordinates. No pointers
            // are retained and no input is sent to the window under the point.
            let other = unsafe { GetAncestor(WindowFromPoint(point), GA_ROOT) };
            if other.is_null() || handles.contains(&other) {
                continue;
            }
            // SAFETY: read-only queries on the HWND obtained just above.
            unsafe {
                let style = GetWindowLongW(other, GWL_EXSTYLE) as u32;
                if style & (WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_TRANSPARENT) != 0
                    || IsIconic(other) != 0
                    || handles.contains(&GetAncestor(other, GA_ROOTOWNER))
                    || other == GetShellWindow()
                {
                    continue;
                }
            }
            *hits.entry(other).or_insert(0usize) += 1;
        }
        // Two or more probes over the same app avoid edge-only warnings.
        if let Some((_, other)) = hits
            .into_iter()
            .filter(|(_, count)| *count >= 2)
            .filter_map(|(handle, count)| process(handle).map(|name| (count, name)))
            .max_by_key(|(count, _)| *count)
        {
            covered.push(Obstruction { pane, other });
        }
    }
    Ok(covered)
}

const RAISE_FLAGS: u32 =
    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOSENDCHANGING;
fn reorder(w: &Window, after: HWND) -> Result<(), String> {
    let h = window_handle(w)?;
    // SAFETY: only change the selected window's stacking position.
    if unsafe { SetWindowPos(h, after, 0, 0, 0, 0, RAISE_FLAGS | SWP_ASYNCWINDOWPOS) } == 0 {
        return Err(format!(
            "Could not raise {}: {}",
            w.app,
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

fn raise_group(group: &[Window]) -> Result<(), String> {
    for w in group.iter().rev() {
        reorder(w, HWND_TOP)?
    }
    Ok(())
}

fn retry_raise(w: &Window) -> Result<(), String> {
    let h = window_handle(w)?;
    // Preserve pre-existing pinned windows and owned dialogs. If Windows
    // deferred a normal raise, briefly cross the topmost boundary and return
    // this ordinary application to the front of the normal window band.
    // SAFETY: the handle is revalidated for each position request.
    if unsafe {
        GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0
            || !GetWindow(h, GW_OWNER).is_null()
    } {
        return reorder(w, HWND_TOP);
    }
    reorder(w, HWND_TOPMOST)?;
    if reorder(w, HWND_NOTOPMOST).is_err() {
        reorder(w, HWND_NOTOPMOST)?
    }
    Ok(())
}

pub fn bring_forward(group: &[Window]) -> Result<(), String> {
    use std::{thread::sleep, time::Duration};
    raise_group(group)?;
    sleep(Duration::from_millis(140));
    let covered = covered_by_other_app(group)?;
    if covered.is_empty() {
        return Ok(());
    }
    for hit in covered.iter().rev() {
        retry_raise(&group[hit.pane])?
    }
    sleep(Duration::from_millis(170));
    // Re-establish the intended order for shared panes after independent queues settle.
    raise_group(group)?;
    sleep(Duration::from_millis(260));
    let remaining = covered_by_other_app(group)?;
    if remaining.is_empty() {
        return Ok(());
    }
    let details = remaining
        .iter()
        .map(|hit| {
            format!(
                "{} still covers part of {}.",
                hit.other, group[hit.pane].app
            )
        })
        .collect::<Vec<_>>();
    Err(details.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visibility_checks_ignore_edges_and_support_negative_coordinates() {
        let r = RECT {
            left: -1920,
            top: 60,
            right: -970,
            bottom: 1020,
        };
        let pts = samples(r).collect::<Vec<_>>();
        assert_eq!(pts.len(), 25);
        assert!(pts.iter().all(|p| p.x > r.left + 8
            && p.x < r.right - 8
            && p.y > r.top + 8
            && p.y < r.bottom - 8));
        assert_eq!((pts[12].x, pts[12].y), (-1445, 540));
    }
}
fn launch(path: PathBuf, args: &[&str]) -> bool {
    path.is_file() && Command::new(path).args(args).spawn().is_ok()
}
pub fn native(name: &str) -> bool {
    let Some(local) = env::var_os("LOCALAPPDATA").map(PathBuf::from) else {
        return false;
    };
    if name == "Spotify" {
        return env::var_os("APPDATA")
            .is_some_and(|d| launch(PathBuf::from(d).join("Spotify/Spotify.exe"), &[]))
            || launch(local.join("Microsoft/WindowsApps/Spotify.exe"), &[]);
    }
    let exe = format!("{name}.exe");
    launch(local.join(name).join(&exe), &[])
        || launch(local.join("Programs").join(name).join(&exe), &[])
        || launch(
            local.join(name).join("Update.exe"),
            &["--processStart", &exe],
        )
}
pub fn web(url: &str) -> Result<(), String> {
    for root in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(env::var_os)
    {
        for bin in [
            "Microsoft/Edge/Application/msedge.exe",
            "Google/Chrome/Application/chrome.exe",
            "BraveSoftware/Brave-Browser/Application/brave.exe",
        ] {
            if launch(PathBuf::from(&root).join(bin), &[&format!("--app={url}")]) {
                return Ok(());
            }
        }
    }
    Err("Open this site in a separate browser window. Edge, Chrome or Brave is needed for automatic launch.".into())
}

#[cfg(test)]
mod smoke;

pub struct Previous {
    window: Window,
    pid: u32,
    placement: WINDOWPLACEMENT,
    frame: Rect,
}
pub fn previous(windows: &[Window]) -> Result<Vec<Previous>, String> {
    windows
        .iter()
        .map(|w| {
            let h = window_handle(w)?;
            let mut pid = 0;
            let mut placement = WINDOWPLACEMENT {
                length: size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            // SAFETY: handle checked above, both output buffers live through the calls.
            unsafe {
                GetWindowThreadProcessId(h, &mut pid);
                if pid == 0 || GetWindowPlacement(h, &mut placement) == 0 {
                    return Err(format!("Could not record {} for undo.", w.app));
                }
            }
            let (_, v) = bounds(h)?;
            Ok(Previous {
                window: w.clone(),
                pid,
                placement,
                frame: Rect {
                    x: v.left,
                    y: v.top,
                    w: v.right - v.left,
                    h: v.bottom - v.top,
                },
            })
        })
        .collect()
}

pub fn restore(item: &Previous) -> Result<(), String> {
    let h = window_handle(&item.window)?;
    let mut pid = 0;
    // SAFETY: only restore the original handle in its original process.
    unsafe {
        GetWindowThreadProcessId(h, &mut pid);
        if pid != item.pid {
            return Err(format!("{} restarted. Undo skipped it.", item.window.app));
        }
        let mut saved = item.placement;
        saved.flags |= WPF_ASYNCWINDOWPLACEMENT;
        if SetWindowPlacement(h, &saved) == 0 {
            return Err(format!(
                "Could not restore {}: {}",
                item.window.app,
                std::io::Error::last_os_error()
            ));
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(140));
    if item.placement.showCmd == SW_SHOWNORMAL as u32
        && verify_tile(&item.window, item.frame).is_err()
    {
        tile(&item.window, item.frame)?;
    }
    Ok(())
}
