//! Everything the engine needs from the operating system. The macOS app implements this with
//! native APIs; tests and the development server use `GenericPlatform`.

use crate::error::{Error, Result};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub trait Platform: Send + Sync + 'static {
    /// Move a file to the Trash and return where it ended up, so the move can be undone.
    fn trash(&self, path: &Path) -> Result<PathBuf>;
    /// True when the system marked this file as a screen capture.
    fn is_marked_screenshot(&self, _path: &Path) -> bool {
        false
    }
    /// Screen rectangle (x, y, w, h) an area capture was taken from, when recorded.
    fn capture_rect(&self, _path: &Path) -> Option<[f64; 4]> {
        None
    }
    fn ocr_available(&self) -> bool {
        false
    }
    fn recognize_text(&self, _path: &Path) -> Result<String> {
        Err(Error::Unsupported("Text recognition isn’t available on this system.".into()))
    }
    /// Decode formats the bundled decoder can’t read (HEIC) into a file the decoder can.
    fn convert_for_thumbnail(&self, _path: &Path, _out: &Path) -> Result<()> {
        Err(Error::Unsupported("This image format can’t be previewed.".into()))
    }
    fn copy_image(&self, path: &Path, include_file: bool) -> Result<()>;
    fn copy_files(&self, paths: &[PathBuf]) -> Result<()>;
    fn copy_text(&self, text: &str) -> Result<()>;
    fn open(&self, path: &Path) -> Result<()>;
    fn reveal(&self, paths: &[PathBuf]) -> Result<()>;
    /// Name of the app the person is currently using, unless it is Selects.
    fn frontmost_app(&self) -> Option<String> {
        None
    }
    /// The folder the system saves screenshots to.
    fn system_screenshot_dir(&self) -> PathBuf;
}

/// Plain-filesystem implementation. The clipboard is only recorded, never touched.
pub struct GenericPlatform {
    pub trash_dir: PathBuf,
    pub shots_dir: PathBuf,
    pub clipboard: Mutex<Vec<String>>,
}

impl GenericPlatform {
    pub fn new(trash_dir: PathBuf, shots_dir: PathBuf) -> Self {
        Self { trash_dir, shots_dir, clipboard: Mutex::new(vec![]) }
    }
}

impl Platform for GenericPlatform {
    fn trash(&self, path: &Path) -> Result<PathBuf> {
        std::fs::create_dir_all(&self.trash_dir).map_err(|e| Error::io(&e, &self.trash_dir))?;
        let dest = crate::ops::free_name(&self.trash_dir, path);
        crate::ops::move_file(path, &dest)?;
        Ok(dest)
    }
    fn ocr_available(&self) -> bool {
        std::process::Command::new("tesseract").arg("--version").output().is_ok()
    }
    fn recognize_text(&self, path: &Path) -> Result<String> {
        let out = std::process::Command::new("tesseract")
            .arg(path)
            .arg("stdout")
            .output()
            .map_err(|e| Error::Unsupported(e.to_string()))?;
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }
    fn copy_image(&self, path: &Path, include_file: bool) -> Result<()> {
        let kind = if include_file { "image+file" } else { "image" };
        *self.clipboard.lock().unwrap() = vec![format!("{kind}:{}", path.display())];
        Ok(())
    }
    fn copy_files(&self, paths: &[PathBuf]) -> Result<()> {
        *self.clipboard.lock().unwrap() =
            paths.iter().map(|p| format!("file:{}", p.display())).collect();
        Ok(())
    }
    fn copy_text(&self, text: &str) -> Result<()> {
        *self.clipboard.lock().unwrap() = vec![format!("text:{text}")];
        Ok(())
    }
    fn open(&self, _path: &Path) -> Result<()> {
        Ok(())
    }
    fn reveal(&self, _paths: &[PathBuf]) -> Result<()> {
        Ok(())
    }
    fn system_screenshot_dir(&self) -> PathBuf {
        self.shots_dir.clone()
    }
}
