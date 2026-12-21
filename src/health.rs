use crate::{Store, desktop, updates};
use std::{
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager};

pub(crate) struct Health {
    last: Instant,
    phase: String,
    safe: bool,
    ready: bool,
}

#[tauri::command]
pub fn pulse(state: tauri::State<Mutex<Health>>, phase: String) -> Result<bool, String> {
    let mut h = state.lock().map_err(crate::error)?;
    h.last = Instant::now();
    h.ready |= phase == "ready";
    h.phase = phase.chars().take(40).collect();
    Ok(h.safe)
}

#[derive(Default)]
struct Watch {
    white: u8,
    stalled: u8,
}
impl Watch {
    fn check(
        &mut self,
        visible: bool,
        white: bool,
        stale: bool,
        initial: bool,
    ) -> Option<&'static str> {
        self.white = if visible && white {
            self.white.saturating_add(1)
        } else {
            0
        };
        self.stalled = if visible && stale {
            self.stalled.saturating_add(1)
        } else {
            0
        };
        if self.white >= 4 {
            Some("window remained white across four checks")
        } else if stale && initial {
            Some("no startup response from WebView")
        } else if self.stalled >= 3 {
            Some("visible WebView stopped responding")
        } else {
            None
        }
    }
}

#[cfg(windows)]
fn is_white(window: &tauri::WebviewWindow) -> bool {
    use windows_sys::Win32::{
        Foundation::{POINT, RECT},
        Graphics::Gdi::*,
        UI::WindowsAndMessaging::*,
    };
    let Ok(handle) = window.hwnd() else {
        return false;
    };
    let hwnd = handle.0;
    // Sample only unobstructed Sideye client points. Never retain pixels.
    unsafe {
        let mut r = RECT::default();
        let mut origin = POINT::default();
        if GetClientRect(hwnd, &mut r) == 0
            || r.right < 180
            || r.bottom < 32
            || ClientToScreen(hwnd, &mut origin) == 0
        {
            return false;
        }
        let dc = GetDC(std::ptr::null_mut());
        if dc.is_null() {
            return false;
        }
        let blank = [1, 3, 5].into_iter().all(|x| {
            [1, 3, 5].into_iter().all(|y| {
                let p = POINT {
                    x: origin.x + r.right * x / 6,
                    y: origin.y + r.bottom * y / 6,
                };
                if GetAncestor(WindowFromPoint(p), GA_ROOT) != hwnd {
                    return false;
                }
                let c = GetPixel(dc, p.x, p.y);
                c != u32::MAX
                    && [0, 8, 16]
                        .into_iter()
                        .all(|shift| (c >> shift) & 255 >= 248)
            })
        });
        ReleaseDC(std::ptr::null_mut(), dc);
        blank
    }
}

pub fn start(app: &AppHandle, safe: bool) {
    app.manage(Mutex::new(Health {
        last: Instant::now(),
        phase: "native startup".into(),
        safe,
        ready: false,
    }));
    let app = app.clone();
    std::thread::spawn(move || {
        let mut watch = Watch::default();
        let mut cleaned = false;
        let startup = Instant::now();
        loop {
            std::thread::sleep(Duration::from_secs(3));
            let Some(window) = app.get_webview_window("main") else {
                return;
            };
            let visible =
                window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(true);
            #[cfg(windows)]
            let white = visible && is_white(&window);
            #[cfg(not(windows))]
            let white = false;
            let (age, phase, ready) = {
                let state = app.state::<Mutex<Health>>();
                let Ok(h) = state.lock() else { return };
                (h.last.elapsed().as_secs(), h.phase.clone(), h.ready)
            };
            let log = app.state::<Store>();
            // WebView timers can be throttled when another window covers us.
            let timed_out = !ready && phase != "error" && startup.elapsed().as_secs() >= 150;
            let initial = phase == "native startup" || timed_out;
            let stale =
                timed_out || (age >= 24 && (initial || window.is_focused().unwrap_or(false)));
            if let Some(reason) = watch.check(visible, white, stale, initial) {
                let reason = if timed_out {
                    "startup did not complete within 150 seconds"
                } else {
                    reason
                };
                let _ = log.log(&format!(
                    "Sideye {} · {reason} · phase={phase}, last response={age}s, safe={safe}, visible={visible}, login={}",
                    env!("CARGO_PKG_VERSION"), std::env::args_os().any(|a| a == "--startup")
                ));
                if cfg!(windows) && !safe && !updates::installing() {
                    desktop::action(&app, "recover");
                    return;
                }
                if safe || !cfg!(windows) {
                    return;
                }
            }
            if ready && visible && !white && age < 10 && !safe && !cleaned {
                cleaned = true;
                if let Err(e) = updates::cleanup() {
                    let _ = log.log(&format!("Update cleanup: {e}"));
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hidden_and_transient_white_are_ignored() {
        let mut w = Watch::default();
        for _ in 0..10 {
            assert!(w.check(false, true, true, false).is_none());
        }
        for _ in 0..3 {
            assert!(w.check(true, true, false, false).is_none());
        }
        assert!(w.check(true, false, false, false).is_none());
        for _ in 0..3 {
            assert!(w.check(true, true, false, false).is_none());
        }
        assert!(w.check(true, true, false, false).is_some());
        assert!(w.check(false, false, true, true).is_some());
    }
}
