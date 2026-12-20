use tauri::{AppHandle, Emitter, Manager, menu::MenuBuilder, tray::TrayIconBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[derive(Default, Clone, serde::Serialize)]
pub struct Integration {
    pub tray: bool,
    windows: bool,
    warnings: Vec<String>,
}

#[tauri::command]
pub fn integration(state: tauri::State<'_, Integration>) -> Integration {
    state.inner().clone()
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
