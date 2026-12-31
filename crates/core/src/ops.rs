//! File operations. Nothing here ever overwrites or permanently deletes a file.

use crate::error::{Error, Result};
use std::path::{Path, PathBuf};

/// The path with links followed. Everything in the library is stored this way, so a folder reached
/// through a link isn't mistaken for a second one. A folder that doesn't exist yet is left as it is.
pub fn real_path(p: &Path) -> PathBuf {
    p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
}

pub fn split_name(path: &Path) -> (String, String) {
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = path.extension().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    (stem, ext)
}

/// A path in `dir` for `source`’s file name that isn’t taken: “Name.png”, “Name 2.png”, …
pub fn free_name(dir: &Path, source: &Path) -> PathBuf {
    let stem = source.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let ext = source.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let mut candidate = dir.join(format!("{stem}{ext}"));
    let mut n = 2;
    while candidate.symlink_metadata().is_ok() {
        candidate = dir.join(format!("{stem} {n}{ext}"));
        n += 1;
    }
    candidate
}

/// Rename, falling back to copy and remove when the destination is on another disk.
pub fn move_file(from: &Path, to: &Path) -> Result<()> {
    if to.symlink_metadata().is_ok() && !same_file(from, to) {
        return Err(Error::Conflict(format!(
            "There’s already a file called “{}” there.",
            to.file_name().unwrap_or_default().to_string_lossy()
        )));
    }
    match std::fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::CrossesDevices => {
            let copied = std::fs::copy(from, to).map_err(|e| {
                let _ = std::fs::remove_file(to);
                Error::io(&e, to)
            })?;
            let expected = std::fs::metadata(from).map_err(|e| Error::io(&e, from))?.len();
            if copied != expected {
                let _ = std::fs::remove_file(to);
                return Err(Error::Internal("The file couldn’t be copied completely.".into()));
            }
            std::fs::remove_file(from).map_err(|e| {
                let _ = std::fs::remove_file(to);
                Error::io(&e, from)
            })
        }
        Err(e) => Err(Error::io(&e, from)),
    }
}

/// True for a change of letter case on a case-insensitive disk.
fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Turn what someone typed into a file name, keeping the original extension.
pub fn new_name(typed: &str, ext: &str) -> Result<String> {
    let t = typed.trim();
    let suffix = format!(".{ext}");
    let t = if t.to_lowercase().ends_with(&suffix) { t[..t.len() - suffix.len()].trim() } else { t };
    if t.is_empty() {
        return Err(Error::Invalid("Type a name first.".into()));
    }
    if t.contains(['/', ':', '\0']) {
        return Err(Error::Invalid("Names can’t contain “/” or “:”.".into()));
    }
    if t.starts_with('.') {
        return Err(Error::Invalid("Names can’t start with a dot, because that hides the file.".into()));
    }
    if t.len() + suffix.len() > 250 {
        return Err(Error::Invalid("That name is too long.".into()));
    }
    Ok(t.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_checked() {
        assert_eq!(new_name(" Receipt.PNG ", "png").unwrap(), "Receipt");
        assert_eq!(new_name("v1.2 notes", "png").unwrap(), "v1.2 notes");
        for bad in ["", "  ", "a/b", "a:b", ".hidden", ".png"] {
            assert!(new_name(bad, "png").is_err(), "{bad:?} should be refused");
        }
    }

    #[test]
    fn moving_never_overwrites() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("a.png"), d.path().join("b.png"));
        std::fs::write(&a, "a").unwrap();
        std::fs::write(&b, "b").unwrap();
        assert!(matches!(move_file(&a, &b), Err(Error::Conflict(_))));
        assert_eq!(std::fs::read_to_string(&b).unwrap(), "b");
        assert_eq!(free_name(d.path(), &a), d.path().join("a 2.png"));
    }
}
