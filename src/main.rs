#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod apps;
mod browser;
mod capture;
mod desktop;
mod fit;
mod games;
mod health;
mod library;
mod limits;
mod taskbar;
mod undo;
mod updates;
type PendingRaise = std::sync::Mutex<Option<Vec<apps::Window>>>;
type Tabs = std::sync::Mutex<apps::Shared>;
mod layout;
mod platform;
mod storage;
use layout::{Rect, Settings};
use serde::Serialize;
use storage::Store;
use tauri::{Manager, PhysicalPosition, PhysicalSize, State, WebviewWindow};

const BAR_HEIGHT: f64 = 48.;

fn below_hotbar(work: Rect, scale: f64) -> Rect {
    // Include the two visible frame pixels around the undecorated Windows webview.
    let frame = if cfg!(windows) { 2 } else { 0 };
    let offset = ((BAR_HEIGHT * scale).round() as i32 + frame).min(work.h);
    Rect {
        y: work.y + offset,
        h: work.h - offset,
        ..work
    }
}

#[test]
fn reserved_bar_preserves_work_area_edges() {
    let work = Rect {
        x: -1920,
        y: 365,
        w: 1920,
        h: 1032,
    };
    let safe = below_hotbar(work, 1.25);
    assert_eq!(safe.y, 425 + if cfg!(windows) { 2 } else { 0 });
    assert_eq!(safe.y + safe.h, work.y + work.h);
    assert_eq!((safe.x, safe.w), (work.x, work.w));
}

#[derive(Serialize, Clone)]
struct Display {
    id: String,
    primary: bool,
    width: u32,
    height: u32,
    area: Rect,
    safe_area: Rect,
    bar_area: Rect,
    bounds: Rect,
    scale: f64,
}
impl Display {
    fn layout_area(&self, settings: &Settings) -> Rect {
        if settings.full_display {
            self.bounds
        } else if cfg!(windows) && settings.preferences.hide_taskbar && !self.primary {
            self.bar_area
        } else {
            self.safe_area
        }
    }
}
fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}
#[tauri::command]
fn displays(window: WebviewWindow) -> Result<Vec<Display>, String> {
    let primary = window.primary_monitor().map_err(error)?;
    let mut list = vec![];
    for m in window.available_monitors().map_err(error)? {
        let a = m.work_area();
        let area = Rect {
            x: a.position.x,
            y: a.position.y,
            w: a.size.width as i32,
            h: a.size.height as i32,
        };
        list.push(Display {
            id: format!(
                "{}@{},{}",
                m.name().map(String::as_str).unwrap_or("Display"),
                m.position().x,
                m.position().y
            ),
            primary: primary
                .as_ref()
                .is_some_and(|p| p.position() == m.position()),
            width: m.size().width,
            height: m.size().height,
            bounds: Rect {
                x: m.position().x,
                y: m.position().y,
                w: m.size().width as i32,
                h: m.size().height as i32,
            },
            area,
            safe_area: below_hotbar(area, m.scale_factor()),
            bar_area: below_hotbar(
                Rect {
                    x: m.position().x,
                    y: m.position().y,
                    w: m.size().width as i32,
                    h: m.size().height as i32,
                },
                m.scale_factor(),
            ),
            scale: m.scale_factor(),
        });
    }
    list.sort_by_key(|m| !m.primary);
    if list.is_empty() {
        return Err("No displays found. Reconnect the monitor and retry.".into());
    }
    Ok(list)
}
fn find(window: &WebviewWindow, id: &str) -> Result<Display, String> {
    displays(window.clone())?
        .into_iter()
        .find(|m| m.id == id)
        .ok_or_else(|| "Display disconnected. Refresh the display list.".to_owned())
}
#[tauri::command]
fn resize(
    window: WebviewWindow,
    id: String,
    bar: bool,
    tabs: u8,
    peek: bool,
    position: String,
    small: bool,
) -> Result<(), String> {
    let d = find(&window, &id)?;
    let a = d.area;
    let px = |n: f64| (n * d.scale).round() as i32;
    let (w, h) = if bar && peek {
        (px(84.), px(8.))
    } else if bar {
        (
            px((if small { 318. } else { 388. }) + 112. * f64::from(tabs.min(4))).min(a.w),
            px(BAR_HEIGHT),
        )
    } else {
        (px(1040.).min(a.w), px(706.).min(a.h))
    };
    let x = a.x + (a.w - w) / 2;
    let y = if bar { a.y } else { a.y + (a.h - h) / 2 };
    window.set_always_on_top(bar).map_err(error)?;
    window
        .set_position(PhysicalPosition::new(x, y))
        .map_err(error)?;
    window
        .set_size(PhysicalSize::new(w as u32, h as u32))
        .map_err(error)?;
    // The native frame can extend several pixels past each side of the webview.
    // Measure after moving between displays so the frame uses the target DPI.
    let available = (a.w - window.outer_size().map_err(error)?.width as i32).max(0);
    let x = a.x
        + match (bar, position.as_str()) {
            (true, "left") => 0,
            (true, "right") => available,
            _ => available / 2,
        };
    window
        .set_position(PhysicalPosition::new(x, y))
        .map_err(error)?;
    Ok(())
}
#[tauri::command]
fn load(store: State<Store>) -> Result<Settings, String> {
    store.load_or_migrate()
}
#[tauri::command]
fn save(store: State<Store>, settings: Settings) -> Result<(), String> {
    store.save(&settings)
}
#[tauri::command]
fn report(store: State<Store>, message: String) -> Result<(), String> {
    store.log(&message)
}
#[tauri::command]
fn logs(store: State<Store>) -> Result<(String, String), String> {
    Ok((
        store.0.join("errors.log").display().to_string(),
        store.read_log()?,
    ))
}
#[tauri::command]
async fn running() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        platform::authorize()?;
        let mut names: Vec<_> = platform::list()?.into_iter().map(|w| w.app).collect();
        names.sort();
        names.dedup();
        Ok(names)
    })
    .await
    .map_err(error)?
}
#[tauri::command]
async fn inspect(
    window: WebviewWindow,
    settings: Settings,
) -> Result<Option<(fit::Plan, Option<browser::Browser>)>, String> {
    if !cfg!(windows) {
        return Ok(None);
    }
    settings.validate()?;
    let d = find(
        &window,
        settings.display.as_deref().ok_or("Select a display.")?,
    )?;
    let dir = window.state::<Store>().0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let p = &settings.profiles[settings.active];
        let mut r = layout::zones(d.layout_area(&settings), d.scale, p)?;
        limits::fit_sidebar(&dir, p, &mut r, d.scale)?;
        apps::inspect(p, &r, settings.browser, d.scale).map(Some)
    })
    .await
    .map_err(error)?
}
#[tauri::command]
async fn game(settings: Settings) -> Result<Option<usize>, String> {
    settings.validate()?;
    tauri::async_runtime::spawn_blocking(move || {
        let names: Vec<_> = platform::list()?.into_iter().map(|w| w.app).collect();
        Ok(games::detect(&settings.profiles, &names))
    })
    .await
    .map_err(error)?
}
#[tauri::command]
async fn show_tab(
    window: WebviewWindow,
    id: String,
    tabs: State<'_, Tabs>,
    index: usize,
) -> Result<(), String> {
    find(&window, &id)?;
    let (_, app, rect) = tabs
        .lock()
        .map_err(error)?
        .get(index)
        .cloned()
        .ok_or("Apply a layout first.")?;
    tauri::async_runtime::spawn_blocking(move || platform::place(&app, rect))
        .await
        .map_err(error)?
}
#[tauri::command]
async fn apply(
    window: WebviewWindow,
    login: bool,
    batch: Option<u32>,
    pending: State<'_, PendingRaise>,
    settings: Settings,
    tabs: State<'_, Tabs>,
) -> Result<Vec<usize>, String> {
    settings.validate()?;
    let id = settings.display.as_deref().ok_or("Pick a monitor first.")?;
    let d = find(&window, id)?;
    if login && d.primary {
        return Err("Startup restore requires a secondary display.".into());
    }
    let p = settings.profiles[settings.active].clone();
    let mut rects = layout::zones(d.layout_area(&settings), d.scale, &p)?;
    limits::fit_sidebar(&window.state::<Store>().0, &p, &mut rects, d.scale)?;
    if cfg!(target_os = "macos") {
        // Accessibility uses points, Tauri exposes physical work-area coordinates.
        let point = |px: i32| (px as f64 / d.scale).round() as i32;
        for r in &mut rects {
            *r = Rect {
                x: point(r.x),
                y: point(r.y),
                w: point(r.w),
                h: point(r.h),
            }
        }
    }
    #[cfg(windows)]
    let dir = window.state::<Store>().0.clone();
    let paths = library::read_paths(&window.state::<Store>())?;
    let history = window.state::<undo::History>().inner().clone();
    let (shared, windows) = tauri::async_runtime::spawn_blocking(move || {
        apps::arrange(
            p,
            rects,
            settings.launch && !settings.preferences.streaming,
            settings.browser,
            d.scale,
            login,
            apps::Context {
                #[cfg(windows)]
                dir,
                history,
                paths,
                batch,
            },
        )
    })
    .await
    .map_err(error)??;
    window
        .state::<taskbar::Taskbars>()
        .apply(d.bounds, settings.preferences.hide_taskbar && !d.primary)?;
    let indexes = shared.iter().map(|(idx, _, _)| *idx).collect();
    *tabs.lock().map_err(error)? = shared;
    *pending.lock().map_err(error)? = Some(windows);
    Ok(indexes)
}

// The editor has now collapsed. Consume only the window handles resolved by
// this Apply, never arbitrary handles or titles supplied by the frontend.
#[tauri::command]
async fn finish_apply(pending: State<'_, PendingRaise>) -> Result<(), String> {
    let group = pending
        .lock()
        .map_err(error)?
        .take()
        .ok_or("Apply a layout first.")?;
    tauri::async_runtime::spawn_blocking(move || platform::bring_forward(&group))
        .await
        .map_err(error)?
}
// Use the OS registration as the source of truth. Opening the editor only
// reads the state, and writes require a user change to the dedicated checkbox.
#[tauri::command]
fn startup(
    manager: State<'_, tauri_plugin_autostart::AutoLaunchManager>,
    enabled: Option<bool>,
) -> Result<bool, String> {
    if let Some(requested) = enabled {
        if requested {
            manager.enable()
        } else {
            manager.disable()
        }
        .map_err(|e| format!("Could not update launch at startup: {e}"))?;
    }
    let actual = manager
        .is_enabled()
        .map_err(|e| format!("Could not read startup settings: {e}"))?;
    #[cfg(windows)]
    let actual = actual && registered_executable()?;
    if enabled.is_some_and(|value| value != actual) {
        return Err(
            "The operating system did not apply the startup setting. Check your login items."
                .into(),
        );
    }
    Ok(actual)
}
#[cfg(windows)]
fn registered_executable() -> Result<bool, String> {
    let run = windows_registry::CURRENT_USER
        .open(r"Software\Microsoft\Windows\CurrentVersion\Run")
        .map_err(error)?;
    let Ok(command) = run.get_string("Sideye") else {
        return Ok(false);
    };
    let exe = std::env::current_exe().map_err(error)?;
    Ok(matches_command(&command, &exe.to_string_lossy()))
}
#[cfg(any(test, windows))]
fn matches_command(command: &str, exe: &str) -> bool {
    command
        .trim()
        .strip_suffix(" --startup")
        .is_some_and(|path| path.trim_matches('"').eq_ignore_ascii_case(exe))
}
#[test]
fn startup_requires_this_copy_and_login_flag() {
    assert!(matches_command(
        r#""C:\My Files\beta.exe" --startup"#,
        r"C:\My Files\beta.exe"
    ));
    assert!(!matches_command("older.exe --startup", "beta.exe"));
    assert!(!matches_command("beta.exe", "beta.exe"));
}
struct SafeMode(bool);

#[tauri::command]
fn at_login(safe: State<SafeMode>) -> bool {
    should_restore(
        safe.0,
        std::env::args_os().skip(1).any(|a| a == "--startup"),
    )
}

fn should_restore(safe: bool, login: bool) -> bool {
    login && !safe
}

#[test]
fn recovery_never_replays_login() {
    assert!(should_restore(false, true));
    assert!(!should_restore(true, true));
    assert!(!should_restore(true, false));
    assert!(!should_restore(false, false));
}

#[tauri::command]
async fn snapshot(
    window: WebviewWindow,
    id: String,
    full: bool,
    hide_taskbar: bool,
) -> Result<layout::Profile, String> {
    let d = find(&window, &id)?;
    tauri::async_runtime::spawn_blocking(move || {
        platform::authorize()?;
        capture::snapshot(
            if full {
                d.bounds
            } else if cfg!(windows) && hide_taskbar && !d.primary {
                d.bar_area
            } else {
                d.safe_area
            },
            platform::frames(d.scale)?,
        )
    })
    .await
    .map_err(error)?
}
#[tauri::command]
async fn undo_arrangement(window: WebviewWindow) -> Result<(), String> {
    let history = window.state::<undo::History>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || history.restore())
        .await
        .map_err(error)??;
    window.state::<taskbar::Taskbars>().restore()?;
    window.state::<Tabs>().lock().map_err(error)?.clear();
    Ok(())
}

#[tauri::command]
fn privacy(window: WebviewWindow, enabled: bool) -> Result<(), String> {
    window.set_content_protected(enabled).map_err(error)
}
#[tauri::command]
fn restore_taskbars(bars: State<taskbar::Taskbars>) -> Result<(), String> {
    bars.restore()
}
fn main() {
    let context = tauri::generate_context!();
    #[cfg(windows)]
    let (context, safe) = {
        let mut context = context;
        let safe = desktop::configure_recovery(&mut context);
        (context, safe)
    };
    #[cfg(not(windows))]
    let safe = false;
    let result = tauri::Builder::default()
        .manage(SafeMode(safe))
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if !args.iter().any(|a| a == "--startup") {
                desktop::action(app, "editor")
            }
        }))
        .plugin(tauri_plugin_notification::init())
        .on_window_event(|w, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && w.try_state::<desktop::Integration>()
                    .is_some_and(|s| s.tray)
            {
                api.prevent_close();
                desktop::closed(w.app_handle());
            }
        })
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .app_name("Sideye")
                .arg("--startup")
                .build(),
        )
        .setup(move |app| {
            let dir = app.path().app_config_dir()?;
            let log_dir = dir.clone();
            let old = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |p| {
                let _ = Store(log_dir.clone(), Default::default()).log(&p.to_string());
                old(p);
            }));
            app.manage(undo::History::default());
            app.manage(taskbar::Taskbars::default());
            app.manage(Tabs::default());
            app.manage(PendingRaise::default());
            app.manage(Store(dir, Default::default()));
            desktop::setup(app.handle());
            health::start(app.handle(), safe);
            if !safe && cfg!(all(windows, target_arch = "x86_64")) {
                updates::background(app.handle().clone());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            displays,
            library::community,
            library::launchers,
            library::forget_launcher,
            library::pick_launcher,
            library::parse_layout,
            library::export_layout,
            updates::check_update,
            updates::install_update,
            updates::restart_updated,
            health::pulse,
            privacy,
            desktop::integration,
            desktop::open_feedback,
            desktop::quit_app,
            restore_taskbars,
            limits::app_limits,
            undo_arrangement,
            at_login,
            snapshot,
            startup,
            resize,
            load,
            save,
            apply,
            finish_apply,
            running,
            report,
            logs,
            game,
            show_tab,
            inspect
        ])
        .run(context);
    if let Err(e) = result {
        eprintln!("Sideye startup error: {e}");
        std::process::exit(1)
    }
}
