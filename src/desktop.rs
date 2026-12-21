use tauri::{AppHandle, Emitter, Manager, menu::MenuBuilder, tray::TrayIconBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[derive(Default, Clone, serde::Serialize)]
pub struct Integration {
    pub tray: bool,
    version: &'static str,
    windows: bool,
    warnings: Vec<String>,
}

#[tauri::command]
pub fn integration(state: tauri::State<'_, Integration>) -> Integration {
    state.inner().clone()
}

// Only open the fixed public issue composer. Never forward logs or window data.
const FEEDBACK: &str = concat!(
    "https://github.com/AlluvianDev/Sideye/issues/new?body=Sideye%20",
    env!("CARGO_PKG_VERSION"),
    "%0A%0A%23%23%20Feedback%0A%0A",
    "%3C!--%20Describe%20your%20idea%20or%20what%20went%20wrong.",
    "%20Issues%20are%20public.%20Remove%20private%20details%20before%20posting.%20--%3E"
);

#[tauri::command]
pub async fn open_feedback() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(open_issue_draft)
        .await
        .map_err(crate::error)?
        .then_some(())
        .ok_or_else(|| "Could not open your browser. Visit https://github.com/AlluvianDev/Sideye/issues/new to leave feedback.".into())
}

#[cfg(windows)]
fn open_issue_draft() -> bool {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let url: Vec<_> = FEEDBACK.encode_utf16().chain([0]).collect();
    // SAFETY: url remains NUL-terminated and alive for the synchronous shell call.
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            null(),
            url.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
    result as isize > 32
}

#[cfg(not(windows))]
fn open_issue_draft() -> bool {
    let opener = if cfg!(target_os = "macos") {
        "/usr/bin/open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(opener)
        .arg(FEEDBACK)
        .status()
        .is_ok_and(|s| s.success())
}

#[test]
fn feedback_opens_only_a_versioned_issue_draft() {
    let url = reqwest::Url::parse(FEEDBACK).unwrap();
    assert_eq!(url.scheme(), "https");
    assert_eq!(url.host_str(), Some("github.com"));
    assert_eq!(url.path(), "/AlluvianDev/Sideye/issues/new");
    let fields: Vec<_> = url.query_pairs().collect();
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0].0, "body");
    assert!(
        fields[0]
            .1
            .starts_with(concat!("Sideye ", env!("CARGO_PKG_VERSION"), "\n"))
    );
}

pub fn action(app: &AppHandle, id: &str) {
    if id == "taskbar" {
        let _ = app.state::<crate::taskbar::Taskbars>().restore();
        return;
    }
    if let Some(w) = app.get_webview_window("main") {
        if matches!(id, "editor" | "hotbar" | "quit") {
            let _ = w.unminimize();
            let _ = w.show();
            let _ = w.set_focus();
        }
        let _ = w.emit("desktop-action", id);
    }
}

pub fn setup(app: &AppHandle) {
    let mut state = Integration {
        version: env!("CARGO_PKG_VERSION"),
        windows: cfg!(windows),
        ..Default::default()
    };
    for (key, id) in [
        ("E", "editor"),
        ("H", "hotbar"),
        ("ArrowLeft", "previous"),
        ("ArrowRight", "next"),
        ("Enter", "apply"),
        ("Z", "undo"),
    ] {
        let key = format!("Ctrl+Alt+{key}");
        if let Err(e) = app
            .global_shortcut()
            .on_shortcut(key.as_str(), move |app, _, event| {
                if event.state == ShortcutState::Pressed {
                    action(app, id)
                }
            })
        {
            state
                .warnings
                .push(format!("Shortcut {key} unavailable: {e}"));
        }
    }
    match tray(app) {
        Ok(()) => state.tray = true,
        Err(e) => state.warnings.push(format!("System tray unavailable: {e}")),
    }
    for message in &state.warnings {
        let _ = app.state::<crate::Store>().log(message);
    }
    app.manage(state);
}
fn tray(app: &AppHandle) -> Result<(), String> {
    let menu = MenuBuilder::new(app)
        .text("editor", "Open Sideye")
        .text("hotbar", "Show hotbar")
        .separator()
        .text("previous", "Apply previous layout")
        .text("next", "Apply next layout")
        .text("apply", "Apply selected layout")
        .text("undo", "Undo arrangement")
        .text("taskbar", "Restore Windows taskbars")
        .separator()
        .text("quit", "Quit Sideye")
        .build()
        .map_err(crate::error)?;
    TrayIconBuilder::new()
        .icon(
            app.default_window_icon()
                .ok_or("Missing application icon")?
                .clone(),
        )
        .tooltip("Sideye")
        .menu(&menu)
        .on_menu_event(|app, event| action(app, event.id.as_ref()))
        .build(app)
        .map_err(crate::error)?;
    Ok(())
}

pub fn closed(app: &AppHandle) {
    use tauri_plugin_notification::NotificationExt;
    if let Some(window) = app.get_webview_window("main") {
        if window.hide().is_err() {
            return;
        }
        let _ = app.state::<crate::taskbar::Taskbars>().restore();
        if let Err(e)=app.notification().builder().title("Sideye is still running").body("Use the system tray or Ctrl + Alt + E to reopen. Choose Quit Sideye in the tray to exit.").show(){
 let _=app.state::<crate::Store>().log(&format!("Tray notification: {e}"));
 }
    }
}
#[tauri::command]
pub fn quit_app(app: AppHandle) {
    let _ = app.state::<crate::taskbar::Taskbars>().restore();
    app.exit(0);
}
