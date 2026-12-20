//! Only touch the secondary Explorer bar belonging to the target display.
//! Keep handles to bars actually hidden by this instance. Never change the
//! user's global auto-hide preference.
use crate::layout::Rect;
#[derive(Default)]
pub struct Taskbars {
    #[cfg(windows)]
    hidden: std::sync::Mutex<Vec<(usize, u32)>>,
}
#[cfg(windows)]
mod win {
    use super::*;
    use windows_sys::Win32::{
        Foundation::{HWND, RECT},
        UI::WindowsAndMessaging::*,
    };
    const CLASS: &str = "Shell_SecondaryTrayWnd";
    fn identity(h: HWND) -> Option<u32> {
        let mut pid = 0;
        let mut buf = [0u16; 64];
        // SAFETY: valid local output buffers. HWND may expire between calls.
        unsafe {
            GetWindowThreadProcessId(h, &mut pid);
            let n = GetClassNameW(h, buf.as_mut_ptr(), buf.len() as i32);
            (pid != 0 && n > 0 && String::from_utf16_lossy(&buf[..n as usize]) == CLASS)
                .then_some(pid)
        }
    }
    fn show(h: HWND, visible: bool) -> Result<(), String> {
        // SAFETY: caller has checked the Explorer secondary tray class.
        unsafe {
            ShowWindowAsync(h, if visible { SW_SHOWNA } else { SW_HIDE });
        }
        for _ in 0..15 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            if unsafe { IsWindowVisible(h) != 0 } == visible {
                return Ok(());
            }
        }
        Err("Windows could not change the secondary taskbar visibility.".into())
    }
    impl Taskbars {
        pub fn apply(&self, screen: Rect, hide: bool) -> Result<(), String> {
            if !hide {
                return self.restore();
            }
            let class: Vec<u16> = CLASS.encode_utf16().chain([0]).collect();
            let mut handles = self.hidden.lock().map_err(crate::error)?;
            let mut h = std::ptr::null_mut();
            for _ in 0..32 {
                // SAFETY: class is null-terminated and the rectangle is initialized.
                h = unsafe {
                    FindWindowExW(std::ptr::null_mut(), h, class.as_ptr(), std::ptr::null())
                };
                if h.is_null() {
                    break;
                }
                let Some(pid) = identity(h) else { continue };
                let mut r = RECT::default();
                if unsafe { GetWindowRect(h, &mut r) } == 0 {
                    continue;
                }
                let (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
                if x < screen.x
                    || x >= screen.x + screen.w
                    || y < screen.y
                    || y >= screen.y + screen.h
                {
                    continue;
                }
                if unsafe { IsWindowVisible(h) } != 0 {
                    let entry = (h as usize, pid);
                    if !handles.contains(&entry) {
                        handles.push(entry)
                    }
                    show(h, false)?;
                }
                break;
            }
            Ok(())
        }
        pub fn restore(&self) -> Result<(), String> {
            let mut handles = self.hidden.lock().map_err(crate::error)?;
            handles.retain(|&(id, pid)| {
                identity(id as HWND) == Some(pid) && show(id as HWND, true).is_err()
            });
            if handles.is_empty() {
                Ok(())
            } else {
                Err("Windows could not restore the secondary taskbar. Restart Explorer if it remains hidden.".into())
            }
        }
    }
}
#[cfg(not(windows))]
impl Taskbars {
    pub fn apply(&self, _: Rect, _: bool) -> Result<(), String> {
        Ok(())
    }
    pub fn restore(&self) -> Result<(), String> {
        Ok(())
    }
}
impl Drop for Taskbars {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}
