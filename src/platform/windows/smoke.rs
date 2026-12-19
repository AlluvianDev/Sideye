use super::*;
use std::{
    ptr::null_mut,
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
};

#[test]
#[ignore = "interactive placement test, opens four temporary windows"]
fn desktop_placement() {
    // SAFETY: documented pseudo-handle, confined to this test thread.
    unsafe {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    if let Ok(prefix) = env::var("SIDEYE_FIXTURE") {
        fixture(&prefix);
        return;
    }
    let prefix = format!("Sideye test {} ", std::process::id());
    let mut child = Command::new(env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "platform::windows::smoke::desktop_placement",
        ])
        .env("SIDEYE_FIXTURE", &prefix)
        .spawn()
        .unwrap();
    let pid = child.id();
    let run = || -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut windows;
        loop {
            windows = list()?
                .into_iter()
                .filter(|w| {
                    let mut owner = 0;
                    // SAFETY: only check handles just returned by enumeration.
                    unsafe {
                        GetWindowThreadProcessId(
                            w.id.parse::<usize>().unwrap() as HWND,
                            &mut owner,
                        );
                    }
                    owner == pid && w.title.starts_with(&prefix)
                })
                .collect::<Vec<_>>();
            if windows.len() == 4 {
                break;
            }
            if Instant::now() > deadline {
                return Err("Test windows not found".into());
            }
            thread::sleep(Duration::from_millis(80));
        }
        let coord = |key: &str| {
            env::var(key)
                .ok()
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(0)
        };
        windows.sort_by(|a, b| a.title.cmp(&b.title));
        let cover = windows.pop().unwrap();
        let area = crate::below_hotbar(
            Rect {
                x: coord("SIDEYE_TEST_X"),
                y: coord("SIDEYE_TEST_Y"),
                w: 1920,
                h: 1032,
            },
            1.,
        );
        assert_eq!(area.h, 982);
        let mut profile = crate::layout::Settings::default().profiles.remove(1);
        profile.split = 50;
        let pair = crate::layout::Settings::default().profiles.remove(0);
        let halves = crate::layout::zones(area, 1., &pair)?;
        for (w, &r) in windows[1..].iter().zip(&halves) {
            place(w, r)?;
            verify_tile(w, r)?;
            println!("Verified full-height half {r:?}");
        }
        let history = crate::undo::History::default();
        history.remember(&windows[1..2], Some(1))?;
        history.remember(&windows[2..], Some(1))?;
        assert!(history.remember(&windows[2..], Some(1)).is_err());
        let rects = crate::layout::zones(area, 1., &profile)?;
        let sizes: Vec<_> = windows.iter().map(|w| minimum(w, 1.)).collect();
        println!("Measured: {sizes:?}");
        let plan = crate::fit::adapt(profile.pattern, &rects, &sizes)?;
        if !plan.shared.is_empty() || plan.zones != rects {
            return Err(format!("Unexpected layout: {plan:?}"));
        }
        // SAFETY: handles were filtered by the fixture child's live PID above.
        let foreground = unsafe { GetForegroundWindow() };
        unsafe {
            ShowWindowAsync(window_handle(&windows[1])?, SW_SHOWMINNOACTIVE);
        }
        thread::sleep(Duration::from_millis(120));
        for (w, &r) in windows.iter().zip(&plan.zones) {
            tile(w, r)?;
        }
        // Put an unrelated test window over every tile after all three moves.
        // Only the final raise should uncover the layout.
        let blocker = Rect {
            x: area.x + 500,
            y: area.y + 220,
            w: 900,
            h: 550,
        };
        tile(&cover, blocker)?;
        let covered = covered_by_other_app(&windows)?;
        if covered.len() != 3 || covered.iter().any(|hit| hit.other != cover.app) {
            return Err(format!("Expected three covered panes: {covered:?}"));
        }
        // Exercise the fallback independently, even when a plain raise succeeds.
        retry_raise(&windows[1])?;
        thread::sleep(Duration::from_millis(140));
        if covered_by_other_app(&windows)?
            .iter()
            .any(|hit| hit.pane == 1)
        {
            return Err("The right pane was still covered after the retry".into());
        }
        tile(&cover, blocker)?;
        bring_forward(&windows)?;
        // Check all three together after each app has handled its resize.
        thread::sleep(Duration::from_millis(700));
        let order = list()?;
        let rank = |w: &Window| {
            order
                .iter()
                .position(|item| item.id == w.id)
                .ok_or_else(|| "Missing test window".to_string())
        };
        let blocker_rank = rank(&cover)?;
        verify_tile(&cover, blocker)?;
        // SAFETY: this reads the current input target and does not change it.
        if unsafe { GetForegroundWindow() } != foreground {
            return Err("Foreground input target changed".into());
        }
        for (i, (w, r)) in windows.iter().zip(&plan.zones).enumerate() {
            if rank(w)? >= blocker_rank {
                return Err(format!("Pane {i} is behind the cover"));
            }
            // SAFETY: querying the validated test window's style.
            if unsafe { GetWindowLongW(window_handle(w)?, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST != 0
            {
                return Err("A pane was left permanently on top".into());
            }
            let handle = w.id.parse::<usize>().unwrap() as HWND;
            let (_, v) = bounds(handle)?;
            let actual = Rect {
                x: v.left,
                y: v.top,
                w: v.right - v.left,
                h: v.bottom - v.top,
            };
            if &actual != r {
                return Err(format!("Zone {i} expected {r:?}, got {actual:?}"));
            }
            println!("Verified zone {i}: {actual:?}");
        }
        // Use only the fixture handles. They share one executable, so model
        // three distinct app names for the capture round trip.
        let mut sample = vec![];
        let all = frames(1.)?;
        for (i, w) in windows.iter().enumerate() {
            let (mut app, r) = all
                .iter()
                .find(|(other, _)| other.id == w.id)
                .ok_or("Missing captured fixture")?
                .clone();
            app.app = format!("Fixture{i}.exe");
            sample.push((app, r));
        }
        let custom = crate::capture::snapshot(area, sample)?;
        let restored = crate::layout::zones(area, 1., &custom)?;
        assert_eq!(restored, plan.zones);
        for (w, &r) in windows.iter().zip(&restored) {
            tile(w, r)?;
            verify_tile(w, r)?;
        }
        println!("Verified Custom capture and restore");
        history.restore()?;
        for (w, &r) in windows[1..].iter().zip(&halves) {
            verify_tile(w, r)?;
        }
        assert!(history.restore().is_err());
        println!("Verified undo to original frames and one-shot history");
        println!(
            "All three panes above the cover, normal window levels, focus and cover position unchanged"
        );
        Ok(())
    };
    let result = run();
    let _ = child.kill();
    let _ = child.wait();
    result.unwrap();
}
fn fixture(prefix: &str) {
    // SAFETY: four standard Win32 controls, generated UTF-16 names, all
    // messages dispatched on the creating thread. Child always exits after 10s.
    unsafe {
        for i in 0..4 {
            let name: Vec<u16> = format!("{prefix}{i}\0").encode_utf16().collect();
            let h = CreateWindowExW(
                WS_EX_NOACTIVATE,
                windows_sys::w!("STATIC"),
                name.as_ptr(),
                WS_OVERLAPPEDWINDOW,
                env::var("SIDEYE_TEST_X")
                    .ok()
                    .and_then(|x| x.parse::<i32>().ok())
                    .unwrap_or(0)
                    + 100,
                env::var("SIDEYE_TEST_Y")
                    .ok()
                    .and_then(|x| x.parse::<i32>().ok())
                    .unwrap_or(0)
                    + 100,
                400,
                300,
                null_mut(),
                null_mut(),
                null_mut(),
                std::ptr::null(),
            );
            assert!(!h.is_null());
            SetWindowLongPtrW(h, GWLP_USERDATA, i);
            SetWindowLongPtrW(h, GWLP_WNDPROC, mock_proc as *const () as isize);
            ShowWindow(h, SW_SHOWNOACTIVATE);
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
}

unsafe extern "system" fn mock_proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    // SAFETY: standard WM_GETMINMAXINFO carries a writable structure for
    // the duration of this callback. The test only subclasses its own controls.
    unsafe {
        if msg == WM_GETMINMAXINFO {
            let (x, y) = match GetWindowLongPtrW(h, GWLP_USERDATA) {
                1 => (956, 508),
                2 => (966, 689),
                _ => (350, 200),
            };
            (*(lp as *mut MINMAXINFO)).ptMinTrackSize =
                windows_sys::Win32::Foundation::POINT { x, y };
            return 0;
        }
        DefWindowProcW(h, msg, wp, lp)
    }
}
