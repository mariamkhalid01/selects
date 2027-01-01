use crate::{capture, native, Lib};
use selects_core::{Error, Result};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindowBuilder};

fn fail(e: tauri::Error) -> Error {
    Error::Internal(format!("Couldn’t open the window: {e}"))
}

/// The size we'd like, reduced to what fits on the display between the menu bar and the Dock.
fn fitting(app: &AppHandle, width: f64, height: f64) -> (f64, f64) {
    match app.primary_monitor() {
        Ok(Some(m)) => {
            let area = m.work_area().size.to_logical::<f64>(m.scale_factor());
            (width.min(area.width - 24.0), height.min(area.height - 40.0))
        }
        _ => (width, height),
    }
}

// ---- The Dock ----

static OUT_OF_DOCK: AtomicBool = AtomicBool::new(false);
static OPENED: Mutex<Option<Instant>> = Mutex::new(None);

fn set_dock(app: &AppHandle, shown: bool) {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(if shown { tauri::ActivationPolicy::Regular } else { tauri::ActivationPolicy::Accessory });
    #[cfg(not(target_os = "macos"))]
    let _ = (app, shown);
}

/// Put Selects in the Dock, then open a window. macOS only shows the menus of a window that
/// opens after the change, so it gets a moment to take effect.
fn in_dock(app: &AppHandle, open: impl FnOnce(&AppHandle) + Send + 'static) {
    *OPENED.lock().unwrap() = Some(Instant::now());
    let was_out = OUT_OF_DOCK.swap(false, Ordering::SeqCst);
    if was_out {
        set_dock(app, true);
    }
    let app = app.clone();
    std::thread::spawn(move || {
        if was_out {
            std::thread::sleep(Duration::from_millis(80));
        }
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || open(&handle));
    });
}

/// With “Menu bar only” on, leave the Dock once the library and Settings are closed.
pub fn leave_dock_when_closed(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || loop {
        // macOS can leave a second icon behind when one is hidden right after it was shown.
        std::thread::sleep(Duration::from_millis(1100));
        let just_opened = OPENED.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_secs(1));
        // The library also hides for a moment while capturing.
        if just_opened || capture::busy() {
            continue;
        }
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let app = &handle;
            let open = |label: &str| app.get_webview_window(label)
                .is_some_and(|w| w.is_visible().unwrap_or(true) || w.is_minimized().unwrap_or(false));
            if !app.state::<Lib>().settings().menu_bar_only || open("main") || open("settings") {
                return;
            }
            // A hidden library window would only use memory. It's made again when needed.
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.destroy();
            }
            if !OUT_OF_DOCK.swap(true, Ordering::SeqCst) {
                set_dock(app, false);
            }
        });
        return;
    });
}

fn create_main(app: &AppHandle) -> tauri::Result<()> {
    let (w, h) = fitting(app, 1180.0, 760.0);
    let b = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Selects")
        .inner_size(w, h)
        .min_inner_size(760.0, 480.0)
        .center();
    #[cfg(target_os = "macos")]
    let b = b
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(LogicalPosition::new(18.0, 26.0))
        .transparent(true)
        .effects(tauri::utils::config::WindowEffectsConfig {
            effects: vec![tauri::window::Effect::Sidebar],
            state: Some(tauri::window::EffectState::FollowsWindowActiveState),
            ..Default::default()
        });
    b.build()?;
    Ok(())
}

pub fn show_main(app: &AppHandle) {
    in_dock(app, |app| {
        if app.get_webview_window("main").is_none() {
            if let Err(e) = create_main(app) {
                hud_message(app, fail(e).message());
            }
        }
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.unminimize();
            let _ = w.show();
            let _ = w.set_focus();
        }
    });
}

pub fn settings(app: &AppHandle) {
    in_dock(app, |app| {
        if let Err(e) = open_settings(app) {
            hud_message(app, e.message());
        }
    });
}

fn open_settings(app: &AppHandle) -> Result<()> {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.show();
        let _ = w.set_focus();
        return Ok(());
    }
    let (w, h) = fitting(app, 640.0, 700.0);
    let b = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("index.html#/settings".into()))
        .title("Settings")
        .inner_size(w, h)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .center();
    let w = b.build().map_err(fail)?;
    let _ = w.set_focus();
    Ok(())
}

/// Float a shot above other windows.
pub fn pin(app: &AppHandle, lib: &Lib, id: i64) -> Result<()> {
    let label = format!("pin-{id}");
    if let Some(w) = app.get_webview_window(&label) {
        let _ = w.set_focus();
        return Ok(());
    }
    let s = lib.rows(&[id])?.pop().ok_or(Error::NotFound("That screenshot is no longer in the library.".into()))?;
    let (w, h) = (s.width.max(1) as f64, s.height.max(1) as f64);
    // Half size matches how a Retina capture looked on screen; then fit within reason.
    let scale = 0.5f64.min(520.0 / w).min(520.0 / h).max(120.0 / w.max(h));
    let size = LogicalSize::new((w * scale).max(80.0), (h * scale).max(60.0));
    let b = WebviewWindowBuilder::new(app, &label, WebviewUrl::App(format!("index.html#/pin/{id}").into()))
        .title(&s.name)
        .inner_size(size.width, size.height)
        .decorations(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .shadow(true)
        .accept_first_mouse(true);
    let win = b.build().map_err(fail)?;
    native::lock_aspect(&win, w, h);
    Ok(())
}

// ---- The small panel that confirms a capture ----

const HUD: LogicalSize<f64> = LogicalSize { width: 332.0, height: 92.0 };

fn hud(app: &AppHandle, payload: serde_json::Value) {
    let app = app.clone();
    let _ = app.clone().run_on_main_thread(move || {
        let win = match app.get_webview_window("hud") {
            Some(w) => w,
            None => {
                let b = WebviewWindowBuilder::new(&app, "hud", WebviewUrl::App("index.html#/hud".into()))
                    .title("Selects")
                    .inner_size(HUD.width, HUD.height)
                    .decorations(false)
                    .resizable(false)
                    .always_on_top(true)
                    .visible_on_all_workspaces(true)
                    .skip_taskbar(true)
                    .focused(false)
                    .accept_first_mouse(true)
                    .visible(false);
                #[cfg(target_os = "macos")]
                let b = b.transparent(true);
                let Ok(w) = b.build() else { return };
                w
            }
        };
        // Bottom right of the display the pointer is on, where macOS shows its own thumbnail.
        let at = app.cursor_position().ok();
        let monitor = at.and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten()).or_else(|| app.primary_monitor().ok().flatten());
        if let Some(m) = monitor {
            let s = m.scale_factor();
            let area = m.work_area();
            let (p, z) = (area.position.to_logical::<f64>(s), area.size.to_logical::<f64>(s));
            let _ = win.set_position(LogicalPosition::new(p.x + z.width - HUD.width - 16.0, p.y + z.height - HUD.height - 16.0));
        }
        // The page may still be loading the first time, so it also asks for this on start.
        *LAST.lock().unwrap() = payload.clone();
        let _ = win.emit("hud", payload);
        native::show_without_focus(&win);
    });
}

pub static LAST: Mutex<serde_json::Value> = Mutex::new(serde_json::Value::Null);

pub fn show_hud(app: &AppHandle, id: i64, copied: bool) {
    hud(app, serde_json::json!({"id": id, "copied": copied, "at": selects_core::now()}));
}

pub fn hud_message(app: &AppHandle, message: &str) {
    hud(app, serde_json::json!({"message": message, "at": selects_core::now()}));
}

pub fn hide_hud(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("hud") {
        let _ = w.hide();
    }
}
