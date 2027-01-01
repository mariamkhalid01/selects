//! Capturing with the screenshot tool that ships with macOS, so selection, permissions and
//! multi-display behaviour are exactly what people already know.

use crate::{native, windows, Lib};
use selects_core::{Error, Event, Result};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

static BUSY: AtomicBool = AtomicBool::new(false);

/// Whether a capture is under way.
pub fn busy() -> bool {
    BUSY.load(Ordering::SeqCst)
}

struct Release;
impl Drop for Release {
    fn drop(&mut self) {
        BUSY.store(false, Ordering::SeqCst);
    }
}

pub fn notice(app: &AppHandle, message: &str) {
    let _ = app.emit("library", Event::Notice { message: message.into(), undo: false }.to_json());
}

/// `from_window` is true when the person clicked a button in Selects, which then steps aside.
pub fn run(app: &AppHandle, mode: &str, from_window: bool) -> Result<()> {
    if !cfg!(target_os = "macos") {
        return Err(Error::Unsupported("Capturing only works on macOS.".into()));
    }
    // A second press while the crosshair is up would start two captures at once.
    if BUSY.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let _release = Release;
    let lib = app.state::<Lib>().inner().clone();
    if !native::request_capture() {
        windows::show_main(app);
        return Err(Error::Permission(
            "macOS needs your permission before Selects can capture the screen. Turn on Selects under Screen & System Audio Recording, then reopen the app.".into(),
        ));
    }
    let source = lib.platform.frontmost_app();
    let main = app.get_webview_window("main");
    let stepped_aside = from_window && main.as_ref().is_some_and(|w| w.is_visible().unwrap_or(false));
    if stepped_aside {
        let _ = main.as_ref().unwrap().hide();
        std::thread::sleep(Duration::from_millis(280));
    }
    let result = shoot(app, &lib, mode, source);
    if stepped_aside {
        windows::show_main(app);
    }
    result
}

fn shoot(app: &AppHandle, lib: &Lib, mode: &str, source: Option<String>) -> Result<()> {
    let dir = std::env::temp_dir().join(format!("selects-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| Error::io(&e, &dir))?;
    let file = |n: usize| dir.join(format!("capture-{n}.png"));
    let count = if mode == "screen" { native::screen_count() } else { 1 };
    let files: Vec<PathBuf> = (0..count).map(file).collect();
    for f in &files {
        let _ = std::fs::remove_file(f);
    }
    let mut cmd = Command::new("/usr/sbin/screencapture");
    if !lib.settings().capture_sound || mode == "text" {
        cmd.arg("-x");
    }
    match mode {
        "screen" => {}
        "window" => {
            cmd.args(["-i", "-w"]);
        }
        "repeat" => {
            let [x, y, w, h] = lib.last_capture_rect().ok_or_else(|| {
                Error::NotFound("Capture an area first. After that, this repeats the same area.".into())
            })?;
            cmd.arg(format!("-R{x},{y},{w},{h}"));
        }
        _ => {
            cmd.args(["-i", "-s"]);
        }
    }
    let out = cmd.args(&files).output().map_err(|e| Error::Internal(format!("Couldn’t start the capture: {e}")))?;
    let taken: Vec<_> = files.into_iter().filter(|f| f.metadata().is_ok_and(|m| m.len() > 0)).collect();
    if taken.is_empty() {
        let why = String::from_utf8_lossy(&out.stderr);
        // Pressing Escape is a choice, not an error.
        return if why.trim().is_empty() || mode != "screen" && mode != "repeat" {
            Ok(())
        } else {
            Err(Error::Internal(format!("macOS couldn’t take the screenshot: {}", why.trim())))
        };
    }
    if mode == "text" {
        let text = lib.platform.recognize_text(&taken[0]);
        let _ = std::fs::remove_file(&taken[0]);
        let text = text?;
        if text.trim().is_empty() {
            return Err(Error::NotFound("There was no text to copy there.".into()));
        }
        lib.platform.copy_text(text.trim())?;
        let n = text.split_whitespace().count();
        // Most often used from another app, where a message in the library would go unseen.
        windows::hud_message(app, &format!("Copied {n} {}", if n == 1 { "word" } else { "words" }));
        return Ok(());
    }
    for f in &taken {
        lib.finish_capture(f, source.clone())?;
    }
    Ok(())
}

pub fn paste_next(app: &AppHandle) -> Result<()> {
    let lib = app.state::<Lib>().inner().clone();
    match lib.stack_next()? {
        None => {
            notice(app, "The Paste Stack is empty");
            windows::hud_message(app, "The Paste Stack is empty");
        }
        Some(left) => {
            if native::can_paste(false) {
                native::press_paste();
            } else {
                // Without Accessibility access the shot is on the clipboard, one ⌘V away.
                let more = if left > 0 { format!("{left} left after this") } else { "That’s the last one".into() };
                windows::hud_message(app, &format!("Ready to paste with ⌘V. {more}."));
            }
        }
    }
    Ok(())
}
