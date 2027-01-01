#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capture;
mod menu;
mod native;
mod shortcuts;
mod windows;

use selects_core::{App as Library, Appearance, Error, Event};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tauri::{Emitter, Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::ManagerExt;

pub const REPO: &str = "https://github.com/mariamkhalid01/selects";

pub type Lib = Arc<Library>;

#[derive(serde::Serialize)]
struct Failure {
    kind: &'static str,
    message: String,
}

impl From<Error> for Failure {
    fn from(e: Error) -> Self {
        Failure { kind: e.kind(), message: e.message().to_string() }
    }
}

/// The only command the interface can call. File work must not block the main thread.
#[tauri::command]
async fn call(app: tauri::AppHandle, cmd: String, args: Value) -> Result<Value, Failure> {
    tauri::async_runtime::spawn_blocking(move || dispatch(&app, &cmd, args))
        .await
        .map_err(|e| Failure { kind: "internal", message: e.to_string() })?
        .map_err(Failure::from)
}

fn dispatch(app: &tauri::AppHandle, cmd: &str, args: Value) -> selects_core::Result<Value> {
    let lib = app.state::<Lib>().inner().clone();
    let id = || args["id"].as_i64().ok_or(Error::Invalid("Missing id.".into()));
    let internal = |e: &dyn std::fmt::Display| Error::Internal(e.to_string());
    match cmd {
        "capture" => {
            capture::run(app, args["mode"].as_str().unwrap_or("area"), true)?;
            Ok(Value::Null)
        }
        "paste_next" => capture::paste_next(app).map(|_| Value::Null),
        "pin" => windows::pin(app, &lib, id()?).map(|_| Value::Null),
        "show_settings" => {
            windows::settings(app);
            Ok(Value::Null)
        }
        "show_main" => {
            windows::show_main(app);
            Ok(Value::Null)
        }
        "hide_hud" => {
            windows::hide_hud(app);
            Ok(Value::Null)
        }
        "drag_image" => Ok(json!(lib.drag_image(id()?)?)),
        "hud_last" => Ok(windows::LAST.lock().unwrap().clone()),
        "system" => Ok(json!({
            "macos": cfg!(target_os = "macos"),
            "version": app.package_info().version.to_string(),
            "launchAtLogin": app.autolaunch().is_enabled().unwrap_or(false),
            "canPaste": native::can_paste(false),
            "canCapture": native::can_capture(),
            "floatingThumbnail": native::floating_thumbnail(),
            "shortcutProblems": shortcuts::problems(app),
            "repo": REPO,
        })),
        "launch_at_login" => {
            let m = app.autolaunch();
            let r = if args["on"].as_bool().unwrap_or(false) { m.enable() } else { m.disable() };
            r.map_err(|e| internal(&e)).map(|_| Value::Null)
        }
        "floating_thumbnail" => native::set_floating_thumbnail(args["on"].as_bool().unwrap_or(true)).map(|_| Value::Null),
        "request_paste" => Ok(json!(native::can_paste(true))),
        "restart" => {
            if args["resetCapture"].as_bool().unwrap_or(false) {
                native::reset_capture(&app.config().identifier)?;
            }
            native::reopen_after_exit()?;
            app.exit(0);
            Ok(Value::Null)
        }
        "open_privacy" => native::open_privacy(args["pane"].as_str().unwrap_or("")).map(|_| Value::Null),
        "open_link" => {
            // Only our own project pages, never an address supplied by the page.
            let page = match args["page"].as_str() {
                Some("releases") => "/releases/latest",
                Some("issues") => "/issues",
                Some("license") => "/blob/main/LICENSE",
                _ => "",
            };
            native::open_url(&format!("{REPO}{page}")).map(|_| Value::Null)
        }
        // Shortcuts pause while a new one is being typed, or the old one would fire instead.
        "pause_shortcuts" => {
            if args["on"].as_bool().unwrap_or(false) { shortcuts::clear(app) } else { shortcuts::apply(app, &lib) }
            Ok(Value::Null)
        }
        "save_settings" => {
            let before = lib.settings();
            let out = lib.call(cmd, args)?;
            let after = lib.settings();
            if before.appearance != after.appearance {
                apply_appearance(app, after.appearance);
            }
            shortcuts::apply(app, &lib);
            menu::refresh(app);
            Ok(out)
        }
        _ => lib.call(cmd, args),
    }
}

fn apply_appearance(app: &tauri::AppHandle, a: Appearance) {
    app.set_theme(match a {
        Appearance::System => None,
        Appearance::Light => Some(tauri::Theme::Light),
        Appearance::Dark => Some(tauri::Theme::Dark),
    });
}

/// `shot://localhost/thumb/<id>` and `shot://localhost/full/<id>`.
fn serve(lib: &Library, path: &str) -> tauri::http::Response<Vec<u8>> {
    let mut parts = path.trim_matches('/').split('/');
    let kind = parts.next().unwrap_or("");
    let found = parts.next().and_then(|i| i.parse::<i64>().ok()).and_then(|id| {
        let (file, mime) = match kind {
            "thumb" => (lib.thumb_path(id), None),
            "full" => lib.original(id).map(|(p, m)| (p, Some(m))).ok()?,
            _ => return None,
        };
        let bytes = std::fs::read(file).ok()?;
        let mime = mime.unwrap_or(if bytes.starts_with(b"\x89PNG") { "image/png" } else { "image/jpeg" });
        Some((bytes, mime))
    });
    let r = tauri::http::Response::builder();
    match found {
        // Addresses carry the modification time, so a cached picture is never stale.
        Some((b, m)) => r.header("Content-Type", m).header("Cache-Control", "max-age=31536000, immutable").body(b),
        None => r.status(404).body(vec![]),
    }
    .expect("valid response")
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| windows::show_main(app)))
        .plugin(tauri_plugin_autostart::Builder::new().args(["--hidden"]).build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_drag::init())
        .plugin(shortcuts::plugin())
        .register_asynchronous_uri_scheme_protocol("shot", |ctx, req, responder| {
            let lib = ctx.app_handle().state::<Lib>().inner().clone();
            let path = req.uri().path().to_string();
            tauri::async_runtime::spawn_blocking(move || responder.respond(serve(&lib, &path)));
        })
        .invoke_handler(tauri::generate_handler![call])
        .setup(|app| {
            let handle = app.handle().clone();
            // SELECTS_HOME keeps development and automated tests away from the real library.
            let (data, cache) = match std::env::var_os("SELECTS_HOME") {
                Some(h) => (std::path::PathBuf::from(&h).join("data"), std::path::PathBuf::from(&h).join("cache")),
                None => (app.path().app_data_dir()?, app.path().app_cache_dir()?),
            };
            let platform = native::platform(&data);
            let events = handle.clone();
            let lib = Library::open(&data, &cache, platform, move |e| {
                if let Event::Captured { id, copied } = &e {
                    windows::show_hud(&events, *id, *copied);
                }
                if matches!(e, Event::Stack) {
                    menu::refresh(&events);
                }
                let _ = events.emit("library", e.to_json());
            })?;
            app.manage(lib.clone());
            app.manage(shortcuts::State::default());
            apply_appearance(&handle, lib.settings().appearance);
            menu::install(&handle)?;
            if std::env::args().any(|a| a == "--hidden") {
                windows::leave_dock_when_closed(&handle);
            } else {
                windows::show_main(&handle);
            }
            shortcuts::apply(&handle, &lib);

            lib.start_indexer();
            lib.start_watching(|lib, ids| lib.arrived(&ids));
            let weak = Arc::downgrade(&lib);
            std::thread::spawn(move || {
                while let Some(lib) = weak.upgrade() {
                    let _ = lib.expire_due();
                    drop(lib);
                    std::thread::sleep(Duration::from_secs(60));
                }
            });
            Ok(())
        })
        .on_window_event(|w, e| {
            // Closing the window leaves Selects in the menu bar, ready for the next capture.
            match e {
                WindowEvent::CloseRequested { api, .. } if w.label() == "main" => {
                    if !w.state::<Lib>().settings().menu_bar_only {
                        api.prevent_close();
                        let _ = w.hide();
                    }
                }
                WindowEvent::Destroyed if matches!(w.label(), "main" | "settings") => {
                    windows::leave_dock_when_closed(w.app_handle());
                }
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("start Selects");

    app.run(|app, e| match e {
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => windows::show_main(app),
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::Exit => app.state::<Lib>().stop(),
        _ => {}
    });
}
