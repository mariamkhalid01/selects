//! Everything that talks to macOS directly. Other systems get harmless stand-ins, which is what
//! lets the app be compiled and its interface be tested without a Mac.

#[cfg(target_os = "macos")]
pub use mac::*;
#[cfg(not(target_os = "macos"))]
pub use other::*;

#[cfg(target_os = "macos")]
mod mac {
    use objc2::rc::{autoreleasepool, Retained};
    use objc2::runtime::ProtocolObject;
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::*;
    use objc2_foundation::*;
    use objc2_vision::*;
    use selects_core::{Error, Platform, Result};
    use std::ffi::c_void;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::Arc;

    pub struct Mac;

    pub fn platform(_data: &Path) -> Arc<dyn Platform> {
        Arc::new(Mac)
    }

    fn url(p: &Path) -> Retained<NSURL> {
        NSURL::fileURLWithPath(&NSString::from_str(&p.to_string_lossy()))
    }

    fn run(cmd: &mut Command, what: &str) -> Result<String> {
        let out = cmd.output().map_err(|e| Error::Internal(format!("Couldn’t {what}: {e}")))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
        } else {
            Err(Error::Internal(format!("Couldn’t {what}. {}", String::from_utf8_lossy(&out.stderr).trim())))
        }
    }

    fn attribute(path: &Path, name: &str) -> Option<plist::Value> {
        let raw = xattr::get(path, format!("com.apple.metadata:{name}")).ok()??;
        plist::Value::from_reader(std::io::Cursor::new(raw)).ok()
    }

    fn clipboard_write(items: &[Retained<ProtocolObject<dyn NSPasteboardWriting>>]) -> Result<()> {
        let pb = NSPasteboard::generalPasteboard();
        pb.clearContents();
        if pb.writeObjects(&NSArray::from_retained_slice(items)) {
            Ok(())
        } else {
            Err(Error::Internal("macOS refused the copy. Try again.".into()))
        }
    }

    impl Platform for Mac {
        fn trash(&self, path: &Path) -> Result<PathBuf> {
            autoreleasepool(|_| {
                let mut result: Option<Retained<NSURL>> = None;
                NSFileManager::defaultManager()
                    .trashItemAtURL_resultingItemURL_error(&url(path), Some(&mut result))
                    .map_err(|e| Error::Permission(format!("Couldn’t move the file to the Trash. {}", e.localizedDescription())))?;
                result
                    .and_then(|u| u.path())
                    .map(|p| PathBuf::from(p.to_string()))
                    .ok_or(Error::Internal("The file is in the Trash, but macOS didn’t say where.".into()))
            })
        }

        fn is_marked_screenshot(&self, path: &Path) -> bool {
            matches!(attribute(path, "kMDItemIsScreenCapture"), Some(plist::Value::Boolean(true)))
        }

        fn capture_rect(&self, path: &Path) -> Option<[f64; 4]> {
            let v = attribute(path, "kMDItemScreenCaptureGlobalRect")?;
            let n: Vec<f64> = v
                .as_array()?
                .iter()
                .filter_map(|v| v.as_real().or_else(|| v.as_signed_integer().map(|i| i as f64)))
                .collect();
            // Only areas are worth repeating; a window may have moved.
            let kind = attribute(path, "kMDItemScreenCaptureType")?;
            if kind.as_string() != Some("selection") {
                return None;
            }
            n.try_into().ok().filter(|r: &[f64; 4]| r[2] > 0.0 && r[3] > 0.0)
        }

        fn ocr_available(&self) -> bool {
            true
        }

        fn recognize_text(&self, path: &Path) -> Result<String> {
            autoreleasepool(|_| {
                let request = VNRecognizeTextRequest::new();
                request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
                request.setUsesLanguageCorrection(true);
                request.setAutomaticallyDetectsLanguage(true);
                let options = NSDictionary::new();
                let handler = unsafe {
                    VNImageRequestHandler::initWithURL_options(VNImageRequestHandler::alloc(), &url(path), &options)
                };
                let base: Retained<VNRequest> = Retained::into_super(Retained::into_super(request.clone()));
                handler
                    .performRequests_error(&NSArray::from_retained_slice(&[base]))
                    .map_err(|e| Error::Internal(format!("Couldn’t read the text. {}", e.localizedDescription())))?;
                let lines: Vec<String> = request
                    .results()
                    .map(|r| {
                        r.iter().filter_map(|o| o.topCandidates(1).firstObject().map(|t| t.string().to_string())).collect()
                    })
                    .unwrap_or_default();
                Ok(lines.join("\n"))
            })
        }

        fn convert_for_thumbnail(&self, path: &Path, out: &Path) -> Result<()> {
            run(
                Command::new("/usr/bin/sips").args(["-s", "format", "png"]).arg(path).arg("--out").arg(out),
                "read this image",
            )
            .map(|_| ())
        }

        fn copy_image(&self, path: &Path, include_file: bool) -> Result<()> {
            autoreleasepool(|_| {
                let is_png = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("png"));
                let item = NSPasteboardItem::new();
                let bytes = std::fs::read(path).map_err(|e| Error::io(&e, path))?;
                let data = NSData::with_bytes(&bytes);
                if is_png {
                    item.setData_forType(&data, unsafe { NSPasteboardTypePNG });
                } else {
                    // Every app understands TIFF; few accept HEIC or WebP from the clipboard.
                    let tiff = NSImage::initWithData(NSImage::alloc(), &data)
                        .and_then(|i| i.TIFFRepresentation())
                        .ok_or(Error::Unsupported("macOS can’t read this image.".into()))?;
                    item.setData_forType(&tiff, unsafe { NSPasteboardTypeTIFF });
                }
                if include_file {
                    if let Some(s) = url(path).absoluteString() {
                        item.setString_forType(&s, unsafe { NSPasteboardTypeFileURL });
                    }
                }
                clipboard_write(&[ProtocolObject::from_retained(item)])
            })
        }

        fn copy_files(&self, paths: &[PathBuf]) -> Result<()> {
            autoreleasepool(|_| {
                let items: Vec<_> = paths.iter().map(|p| ProtocolObject::from_retained(url(p))).collect();
                clipboard_write(&items)
            })
        }

        fn copy_text(&self, text: &str) -> Result<()> {
            autoreleasepool(|_| clipboard_write(&[ProtocolObject::from_retained(NSString::from_str(text))]))
        }

        fn open(&self, path: &Path) -> Result<()> {
            run(Command::new("/usr/bin/open").arg(path), "open the file").map(|_| ())
        }

        fn reveal(&self, paths: &[PathBuf]) -> Result<()> {
            autoreleasepool(|_| {
                let urls: Vec<_> = paths.iter().map(|p| url(p)).collect();
                NSWorkspace::sharedWorkspace().activateFileViewerSelectingURLs(&NSArray::from_retained_slice(&urls));
            });
            Ok(())
        }

        fn frontmost_app(&self) -> Option<String> {
            autoreleasepool(|_| {
                let a = NSWorkspace::sharedWorkspace().frontmostApplication()?;
                if a.processIdentifier() == std::process::id() as i32 {
                    return None;
                }
                a.localizedName().map(|n| n.to_string())
            })
        }

        fn system_screenshot_dir(&self) -> PathBuf {
            let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
            let chosen = Command::new("/usr/bin/defaults")
                .args(["read", "com.apple.screencapture", "location"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .filter(|s| !s.is_empty());
            let dir = match chosen {
                Some(s) if s == "~" => home.clone(),
                Some(s) if s.starts_with("~/") => home.join(&s[2..]),
                Some(s) => PathBuf::from(s),
                None => home.join("Desktop"),
            };
            if dir.is_dir() { dir } else { home.join("Desktop") }
        }
    }

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
        fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
        fn CGPreflightScreenCaptureAccess() -> bool;
        fn CGRequestScreenCaptureAccess() -> bool;
        fn CGEventCreateKeyboardEvent(source: *const c_void, key: u16, down: bool) -> *mut c_void;
        fn CGEventSetFlags(event: *mut c_void, flags: u64);
        fn CGEventPost(tap: u32, event: *mut c_void);
        fn CFRelease(cf: *const c_void);
    }

    /// Pressing ⌘V in another app needs Accessibility access. `ask` shows the system prompt.
    pub fn can_paste(ask: bool) -> bool {
        if !ask {
            return unsafe { AXIsProcessTrusted() };
        }
        let key = NSString::from_str("AXTrustedCheckOptionPrompt");
        let yes = objc2_foundation::NSNumber::new_bool(true);
        let options = NSDictionary::<NSString, NSNumber>::from_slices(&[&*key], &[&*yes]);
        // NSDictionary and CFDictionary are the same object to the system.
        unsafe { AXIsProcessTrustedWithOptions(Retained::as_ptr(&options).cast()) }
    }

    pub fn press_paste() {
        const V: u16 = 9;
        const COMMAND: u64 = 0x0010_0000;
        // The target app needs a moment to notice the new clipboard contents.
        std::thread::sleep(std::time::Duration::from_millis(60));
        for down in [true, false] {
            unsafe {
                let e = CGEventCreateKeyboardEvent(std::ptr::null(), V, down);
                if e.is_null() {
                    return;
                }
                CGEventSetFlags(e, COMMAND);
                CGEventPost(0, e);
                CFRelease(e);
            }
        }
    }

    pub fn can_capture() -> bool {
        unsafe { CGPreflightScreenCaptureAccess() }
    }

    pub fn request_capture() -> bool {
        unsafe { CGPreflightScreenCaptureAccess() || CGRequestScreenCaptureAccess() }
    }

    /// Forget the screen recording permission, so macOS asks again. After an update the switch in
    /// System Settings can look on while it belongs to the previous build, which has another signature.
    pub fn reset_capture(identifier: &str) -> Result<()> {
        run(Command::new("/usr/bin/tccutil").args(["reset", "ScreenCapture", identifier]), "reset the permission").map(|_| ())
    }

    /// Have macOS open the app again once this process has ended. Starting it ourselves could tie
    /// its permissions to this process.
    pub fn reopen_after_exit() -> Result<()> {
        let exe = std::env::current_exe().map_err(|e| Error::Internal(e.to_string()))?;
        let app = exe.ancestors().find(|p| p.extension().is_some_and(|x| x == "app"))
            .ok_or(Error::Unsupported("Quit Selects and open it again.".into()))?;
        Command::new("/bin/sh")
            .args(["-c", "while kill -0 \"$1\" 2>/dev/null; do sleep 0.1; done; exec /usr/bin/open \"$2\"", "sh"])
            .arg(std::process::id().to_string())
            .arg(app)
            .spawn()
            .map_err(|e| Error::Internal(format!("Couldn’t restart: {e}")))?;
        Ok(())
    }

    pub fn screen_count() -> usize {
        let mut ids = [0u32; 16];
        let mut n = 0u32;
        extern "C" {
            fn CGGetActiveDisplayList(max: u32, displays: *mut u32, count: *mut u32) -> i32;
        }
        unsafe { CGGetActiveDisplayList(16, ids.as_mut_ptr(), &mut n) };
        n.max(1) as usize
    }

    pub fn floating_thumbnail() -> bool {
        Command::new("/usr/bin/defaults")
            .args(["read", "com.apple.screencapture", "show-thumbnail"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim() != "0")
            .unwrap_or(true)
    }

    pub fn set_floating_thumbnail(on: bool) -> Result<()> {
        run(
            Command::new("/usr/bin/defaults").args([
                "write", "com.apple.screencapture", "show-thumbnail", "-bool", if on { "true" } else { "false" },
            ]),
            "change the macOS setting",
        )
        .map(|_| ())
    }

    pub fn open_url(u: &str) -> Result<()> {
        run(Command::new("/usr/bin/open").arg(u), "open your browser").map(|_| ())
    }

    pub fn open_privacy(pane: &str) -> Result<()> {
        let anchor = match pane {
            "capture" => "Privacy_ScreenCapture",
            "paste" => "Privacy_Accessibility",
            _ => "Privacy_FilesAndFolders",
        };
        open_url(&format!("x-apple.systempreferences:com.apple.preference.security?{anchor}"))
    }

    fn on_window(win: &tauri::WebviewWindow, f: impl FnOnce(&NSWindow) + Send + 'static) {
        let w = win.clone();
        let _ = win.run_on_main_thread(move || {
            let Some(_main) = MainThreadMarker::new() else { return };
            if let Ok(p) = w.ns_window() {
                // The pointer is the live NSWindow behind `w`, which outlives this closure.
                f(unsafe { &*p.cast::<NSWindow>() });
            }
        });
    }

    pub fn lock_aspect(win: &tauri::WebviewWindow, w: f64, h: f64) {
        on_window(win, move |n| n.setContentAspectRatio(NSSize::new(w, h)));
    }

    pub fn show_without_focus(win: &tauri::WebviewWindow) {
        on_window(win, |n| n.orderFrontRegardless());
    }
}

#[cfg(not(target_os = "macos"))]
mod other {
    use selects_core::{Error, GenericPlatform, Platform, Result};
    use std::path::Path;
    use std::sync::Arc;

    pub fn platform(data: &Path) -> Arc<dyn Platform> {
        let shots = std::env::var_os("SELECTS_SHOTS").map(Into::into).unwrap_or_else(|| data.join("shots"));
        Arc::new(GenericPlatform::new(data.join("trash"), shots))
    }
    fn mac_only() -> Error {
        Error::Unsupported("This only works on macOS.".into())
    }
    pub fn can_paste(_ask: bool) -> bool { false }
    pub fn press_paste() {}
    pub fn can_capture() -> bool { false }
    pub fn request_capture() -> bool { false }
    pub fn reset_capture(_identifier: &str) -> Result<()> { Err(mac_only()) }
    pub fn reopen_after_exit() -> Result<()> { Err(mac_only()) }
    pub fn screen_count() -> usize { 1 }
    pub fn floating_thumbnail() -> bool { false }
    pub fn set_floating_thumbnail(_on: bool) -> Result<()> { Err(mac_only()) }
    pub fn open_url(_u: &str) -> Result<()> { Err(mac_only()) }
    pub fn open_privacy(_pane: &str) -> Result<()> { Err(mac_only()) }
    pub fn lock_aspect(_w: &tauri::WebviewWindow, _x: f64, _y: f64) {}
    pub fn show_without_focus(w: &tauri::WebviewWindow) { let _ = w.show(); }
}

/// These touch the real Trash, clipboard and text recognition, so they only run on a Mac.
#[cfg(all(test, target_os = "macos"))]
mod tests {
    use std::path::PathBuf;
    use std::process::Command;

    fn fixture(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("selects-native-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let to = dir.join(name);
        std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/chat.png"), &to).unwrap();
        to
    }
    fn clipboard_kinds() -> String {
        let out = Command::new("/usr/bin/osascript").args(["-e", "clipboard info"]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    #[test]
    fn reads_text_in_an_image() {
        let p = super::platform(&std::env::temp_dir());
        assert!(p.ocr_available());
        let text = p.recognize_text(&fixture("read.png")).unwrap();
        assert!(text.contains("Harbour Street"), "{text}");
    }

    #[test]
    fn trash_returns_where_the_file_went() {
        let p = super::platform(&std::env::temp_dir());
        let file = fixture("trash me.png");
        let there = p.trash(&file).unwrap();
        assert!(!file.exists() && there.exists(), "{}", there.display());
        std::fs::rename(&there, &file).unwrap();
    }

    /// One test, because there is only one clipboard.
    #[test]
    fn copies_pictures_files_and_text() {
        let p = super::platform(&std::env::temp_dir());
        let file = fixture("copy.png");
        p.copy_image(&file, false).unwrap();
        let kinds = clipboard_kinds();
        assert!(kinds.contains("PNGf") || kinds.contains("TIFF"), "{kinds}");
        assert!(!kinds.contains("furl"), "{kinds}");
        p.copy_image(&file, true).unwrap();
        assert!(clipboard_kinds().contains("furl"));
        p.copy_files(&[file]).unwrap();
        assert!(clipboard_kinds().contains("furl"));
        p.copy_text("harbour").unwrap();
        assert_eq!(Command::new("/usr/bin/pbpaste").output().unwrap().stdout, b"harbour");
    }

    #[test]
    fn a_plain_image_is_not_a_marked_screenshot() {
        let p = super::platform(&std::env::temp_dir());
        assert!(!p.is_marked_screenshot(&fixture("plain.png")));
        assert!(p.system_screenshot_dir().is_absolute());
    }
}
