//! `selects-devserver <home> <screenshots folder>`: the engine behind http://127.0.0.1:1421.
//! For developing and testing the interface without a Mac. Not part of the app.

use selects_core::{App, Error, GenericPlatform};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tiny_http::{Header, Method, Response, Server};

fn main() {
    let mut args = std::env::args().skip(1).map(PathBuf::from);
    let home = args.next().expect("usage: selects-devserver <home> <screenshots folder>");
    let shots = args.next().expect("usage: selects-devserver <home> <screenshots folder>");
    let events: Arc<Mutex<Vec<Value>>> = Arc::default();
    let sink = events.clone();
    let os = Arc::new(GenericPlatform::new(home.join("trash"), shots));
    let app = App::open(&home.join("data"), &home.join("cache"), os.clone(), move |e| sink.lock().unwrap().push(e.to_json()))
        .expect("open library");
    app.start_indexer();
    app.start_watching(|app, ids| app.arrived(&ids));

    let port = std::env::var("PORT").unwrap_or("1421".into());
    let server = Arc::new(Server::http(format!("127.0.0.1:{port}")).expect("listen"));
    let workers: Vec<_> = (0..6)
        .map(|_| {
            let (server, app, os, events) = (server.clone(), app.clone(), os.clone(), events.clone());
            std::thread::spawn(move || loop {
                let Ok(mut req) = server.recv() else { return };
                let path = req.url().split('?').next().unwrap_or("").to_string();
                let header = |k: &str, v: &str| Header::from_bytes(k, v).unwrap();
                if *req.method() == Method::Post {
                    let mut body = String::new();
                    let _ = req.as_reader().read_to_string(&mut body);
                    let v: Value = serde_json::from_str(&body).unwrap_or_default();
                    let cmd = v["cmd"].as_str().unwrap_or("").to_string();
                    let out = match cmd.as_str() {
                        "dev_clipboard" => Ok(json!(*os.clipboard.lock().unwrap())),
                        "dev_expire" => app.expire_due().map(|n| json!(n)),
                        "dev_capture" => app
                            .finish_capture(v["args"]["path"].as_str().unwrap_or("").as_ref(), v["args"]["app"].as_str().map(String::from))
                            .map(|i| json!(i)),
                        "paste_next" => app.stack_next().map(|n| json!(n)),
                        "system" => Ok(json!({"macos": false, "version": env!("CARGO_PKG_VERSION"), "launchAtLogin": false, "canPaste": false,
                            "canCapture": true, "floatingThumbnail": true, "shortcutProblems": [], "repo": "https://github.com/mariamkhalid01/selects"})),
                        "capture" | "pin" | "launch_at_login" | "floating_thumbnail" | "request_paste" | "open_privacy" | "restart" | "open_link" | "show_settings" =>
                            Err(Error::Unsupported("This needs the Mac app.".into())),
                        "hud_last" => Ok(json!({"id": 1, "copied": true, "at": 1})),
                        "pause_shortcuts" | "hide_hud" => Ok(Value::Null),
                        _ => app.call(&cmd, v["args"].clone()),
                    };
                    let body = match out {
                        Ok(v) => json!({"ok": v}),
                        Err(e) => json!({"error": {"kind": e.kind(), "message": e.message()}}),
                    };
                    let _ = req.respond(Response::from_string(body.to_string()).with_header(header("Content-Type", "application/json")));
                } else if let (Ok(dist), false) = (std::env::var("DIST"), path.starts_with("/api/")) {
                    // Tests serve the built interface from here. File names come from our own build.
                    let name = if path == "/" { "index.html" } else { path.trim_start_matches('/') };
                    let kind = match name.rsplit('.').next() { Some("html") => "text/html", Some("js") => "text/javascript", Some("css") => "text/css", _ => "application/octet-stream" };
                    let body = if name.contains("..") { None } else { std::fs::read(std::path::Path::new(&dist).join(name)).ok() };
                    match body {
                        Some(b) => { let _ = req.respond(Response::from_data(b).with_header(header("Content-Type", kind))); }
                        None => { let _ = req.respond(Response::from_string("").with_status_code(404)); }
                    }
                } else if path == "/api/events" {
                    let e = std::mem::take(&mut *events.lock().unwrap());
                    let _ = req.respond(Response::from_string(json!(e).to_string()));
                } else {
                    let mut p = path.trim_matches('/').split('/').skip(1);
                    let kind = p.next().unwrap_or("").to_string();
                    let id = p.next().and_then(|i| i.parse().ok()).unwrap_or(-1);
                    let file = if kind == "thumb" { Some(app.thumb_path(id)) } else { app.original(id).ok().map(|o| o.0) };
                    match file.and_then(|f| std::fs::read(f).ok()) {
                        Some(b) => { let _ = req.respond(Response::from_data(b).with_header(header("Cache-Control", "max-age=31536000, immutable"))); }
                        None => { let _ = req.respond(Response::from_string("").with_status_code(404)); }
                    }
                }
            })
        })
        .collect();
    println!("engine ready on http://127.0.0.1:{port}");
    for w in workers { let _ = w.join(); }
}
