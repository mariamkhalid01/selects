use crate::{capture, windows, Lib};
use std::sync::Mutex;
use tauri::{plugin::TauriPlugin, AppHandle, Manager, Wry};
use tauri_plugin_global_shortcut::{Builder, GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Default)]
pub struct State {
    active: Mutex<Vec<(Shortcut, String)>>,
    failed: Mutex<Vec<String>>,
}

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new()
        .with_handler(|app, shortcut, event| {
            // Act on release for pasting, so held modifier keys don't mix with ⌘V.
            let action = app.state::<State>().active.lock().unwrap().iter()
                .find(|(s, _)| s == shortcut).map(|(_, a)| a.clone());
            let Some(action) = action else { return };
            let when = if action == "pasteNext" { ShortcutState::Released } else { ShortcutState::Pressed };
            if event.state() == when {
                let app = app.clone();
                std::thread::spawn(move || perform(&app, &action));
            }
        })
        .build()
}

pub fn perform(app: &AppHandle, action: &str) {
    let result = match action {
        "captureScreen" => capture::run(app, "screen", false),
        "captureArea" => capture::run(app, "area", false),
        "captureWindow" => capture::run(app, "window", false),
        "repeatArea" => capture::run(app, "repeat", false),
        "copyText" => capture::run(app, "text", false),
        "pasteNext" => capture::paste_next(app),
        "toggleStack" => {
            let on = app.state::<Lib>().stack_toggle();
            windows::hud_message(app, if on { "Paste Stack on. Captures now line up to be pasted in order." } else { "Paste Stack off" });
            Ok(())
        }
        _ => Ok(()),
    };
    if let Err(e) = result {
        windows::hud_message(app, e.message());
        capture::notice(app, e.message());
    }
}

pub fn clear(app: &AppHandle) {
    let _ = app.global_shortcut().unregister_all();
    app.state::<State>().active.lock().unwrap().clear();
}

pub fn apply(app: &AppHandle, lib: &Lib) {
    clear(app);
    let state = app.state::<State>();
    let mut failed = vec![];
    for (action, keys) in lib.settings().shortcuts {
        if keys.is_empty() {
            continue;
        }
        match keys.parse::<Shortcut>() {
            Ok(s) if app.global_shortcut().register(s).is_ok() => state.active.lock().unwrap().push((s, action)),
            _ => failed.push(action),
        }
    }
    *state.failed.lock().unwrap() = failed;
}

/// Shortcuts that couldn't be registered, usually because another app owns them.
pub fn problems(app: &AppHandle) -> Vec<String> {
    app.state::<State>().failed.lock().unwrap().clone()
}
