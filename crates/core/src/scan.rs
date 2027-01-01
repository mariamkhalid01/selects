//! Finding screenshots in folders and keeping the library in step with the disk.

use crate::{db, images, ops, App, Error, Event, Result};
use rusqlite::{params, OptionalExtension};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const MAX_DEPTH: usize = 12;

/// Names macOS and popular capture tools give to screenshots, for files without a system marker
/// (copied from another Mac, or synced).
const NAME_STARTS: &[&str] = &[
    "screenshot", "screen shot", "screencapture", "cleanshot", "scr-", "shottr", "simulator screen",
    "bildschirmfoto", "capture d’écran", "capture d'écran", "captura de pantalla", "captura de ecrã",
    "captura de tela", "schermafbeelding", "schermata", "istantanea schermo", "skärmavbild",
    "skærmbillede", "skjermbilde", "näyttökuva", "zrzut ekranu", "снимок экрана", "ekran resmi",
    "スクリーンショット", "屏幕快照", "截屏", "截圖", "스크린샷", "لقطة الشاشة", "لقطة شاشة",
];

pub fn named_like_screenshot(name: &str) -> bool {
    let n = name.to_lowercase();
    NAME_STARTS.iter().any(|s| n.starts_with(s))
}

pub struct FileInfo {
    pub path: PathBuf,
    pub size: i64,
    pub mtime: i64,
    pub created: i64,
}

pub fn file_info(path: &Path) -> Result<FileInfo> {
    let m = std::fs::metadata(path).map_err(|e| Error::io(&e, path))?;
    let secs = |t: std::io::Result<std::time::SystemTime>| {
        t.ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok())
    };
    let mtime = secs(m.modified()).unwrap_or_default();
    // Copying a file resets its creation date on some disks. The earlier of the two is the truth.
    let created = secs(m.created()).map(|c| c.min(mtime)).unwrap_or(mtime);
    Ok(FileInfo {
        path: path.to_path_buf(),
        size: m.len() as i64,
        mtime: mtime.as_millis() as i64,
        created: created.as_secs() as i64,
    })
}

fn walk(dir: &Path, recursive: bool, depth: usize, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let Ok(entry) = entry else { continue };
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let Ok(kind) = entry.file_type() else { continue };
        let path = entry.path();
        if kind.is_dir() {
            // Folders with an extension are usually bundles (.app, .photoslibrary).
            let bundle = path.extension().is_some_and(|e| {
                ["app", "photoslibrary", "bundle", "framework", "xcassets"].iter().any(|b| e == *b)
            });
            if recursive && !bundle && depth < MAX_DEPTH && name != "node_modules" {
                // An unreadable subfolder shouldn't hide the rest.
                let _ = walk(&path, true, depth + 1, out);
            }
        } else if kind.is_file() && images::supported(&ops::split_name(&path).1) {
            out.push(path);
        }
    }
    Ok(())
}

pub struct Folder {
    pub id: i64,
    pub path: PathBuf,
    pub recursive: bool,
    pub only_shots: bool,
}

impl App {
    pub(crate) fn folders(&self) -> Result<Vec<Folder>> {
        let db = self.db();
        let mut st = db.prepare("SELECT id,path,recursive,only_shots FROM folders ORDER BY id")?;
        let rows = st.query_map([], |r| {
            Ok(Folder {
                id: r.get(0)?,
                path: PathBuf::from(r.get::<_, String>(1)?),
                recursive: r.get(2)?,
                only_shots: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Bring every folder up to date. Returns ids of shots that weren't in the library before.
    pub fn scan_all(&self) -> Result<Vec<i64>> {
        let _one_at_a_time = self.scan_lock.lock().unwrap();
        let mut added = vec![];
        for f in self.folders()? {
            added.extend(self.scan_folder(&f)?);
        }
        // Only now: a file gone from one folder may have turned up in the next.
        self.forget_gone()?;
        self.kick();
        Ok(added)
    }

    fn scan_folder(&self, f: &Folder) -> Result<Vec<i64>> {
        let set_status = |s: &str| -> Result<()> {
            self.db().execute("UPDATE folders SET status=?1 WHERE id=?2", params![s, f.id])?;
            Ok(())
        };
        let mut files = vec![];
        if let Err(e) = walk(&f.path, f.recursive, 0, &mut files) {
            // An unplugged disk or a denied permission is not the same as deleted files: the
            // shots stay in the library untouched until the folder can be read again.
            set_status(match e.kind() {
                std::io::ErrorKind::PermissionDenied => "denied",
                _ => "unavailable",
            })?;
            return Ok(vec![]);
        }

        let mut added = vec![];
        let mut seen: HashSet<String> = HashSet::with_capacity(files.len());
        // Small transactions, so an interrupted first scan keeps what it already found and the
        // interface can read in between.
        for chunk in files.chunks(200) {
            let mut fresh = vec![];
            {
                let mut db = self.db();
                let tx = db.transaction()?;
                for path in chunk {
                    let key = path.to_string_lossy().into_owned();
                    let Ok(info) = file_info(path) else { continue };
                    seen.insert(key.clone());
                    let known: Option<(i64, i64, i64, String, bool)> = tx
                        .prepare_cached("SELECT id,size,mtime,state,missing_since IS NOT NULL FROM shots WHERE path=?1")?
                        .query_row([&key], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
                        .optional()?;
                    match known {
                        Some((id, size, mtime, state, missing)) => {
                            if state == "trashed" {
                                // Put back from the Trash in Finder.
                                tx.execute("UPDATE shots SET state='kept',trashed_path=NULL,trashed_at=NULL,expires=NULL,missing_since=NULL WHERE id=?1", [id])?;
                            } else if missing {
                                tx.execute("UPDATE shots SET missing_since=NULL WHERE id=?1", [id])?;
                            }
                            if size != info.size || mtime != info.mtime {
                                tx.execute(
                                    "UPDATE shots SET size=?1,mtime=?2,thumb='pending',ocr='pending',attempts=0 WHERE id=?3",
                                    params![info.size, info.mtime, id],
                                )?;
                            }
                        }
                        None => fresh.push(info),
                    }
                }
                tx.commit()?;
            }
            // Reading headers and markers happens without holding the database.
            for info in fresh {
                let (stem, _) = ops::split_name(&info.path);
                if f.only_shots
                    && !named_like_screenshot(&stem)
                    && !self.platform.is_marked_screenshot(&info.path)
                {
                    // It may still be a file from the library that was moved or renamed.
                    self.relink(&info, Some(f.id))?;
                    continue;
                }
                if self.relink(&info, Some(f.id))?.is_none() {
                    added.push(self.insert(&info, Some(f.id), "inbox", None)?);
                }
            }
            if files.len() > 200 {
                self.emit(Event::Changed);
            }
        }

        let gone: Vec<(i64, String)> = {
            let db = self.db();
            let mut st = db.prepare(
                "SELECT id,path FROM shots WHERE folder_id=?1 AND state!='trashed' AND missing_since IS NULL",
            )?;
            let rows = st.query_map([f.id], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect::<rusqlite::Result<Vec<(i64, String)>>>()?
                .into_iter()
                .filter(|(_, p)| !seen.contains(p) && !Path::new(p).exists())
                .collect()
        };
        for (id, _) in gone {
            self.db().execute("UPDATE shots SET missing_since=?1 WHERE id=?2", params![crate::now(), id])?;
        }
        set_status("ok")?;
        Ok(added)
    }

    /// If this file is one we knew under another path, point the existing entry at it so tags,
    /// collections and favorites follow the file.
    fn relink(&self, info: &FileInfo, folder: Option<i64>) -> Result<Option<i64>> {
        let candidates: Vec<(i64, String, String)> = {
            let db = self.db();
            let mut st = db.prepare_cached(
                "SELECT id,path,hash FROM shots WHERE size=?1 AND hash IS NOT NULL AND state!='trashed'",
            )?;
            let rows = st.query_map([info.size], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            rows.collect::<rusqlite::Result<_>>()?
        };
        let lost: Vec<_> = candidates.into_iter().filter(|(_, p, _)| !Path::new(p).exists()).collect();
        if lost.is_empty() {
            return Ok(None);
        }
        let hash = images::hash_file(&info.path)?;
        let Some((id, _, _)) = lost.into_iter().find(|(_, _, h)| *h == hash) else { return Ok(None) };
        let (stem, ext) = ops::split_name(&info.path);
        let db = self.db();
        db.execute(
            "UPDATE shots SET path=?1,name=?2,ext=?3,folder_id=?4,mtime=?5,missing_since=NULL WHERE id=?6",
            params![info.path.to_string_lossy(), stem, ext, folder, info.mtime, id],
        )?;
        db::reindex(&db, id)?;
        Ok(Some(id))
    }

    pub(crate) fn insert(&self, info: &FileInfo, folder: Option<i64>, state: &str, app: Option<&str>) -> Result<i64> {
        let (stem, ext) = ops::split_name(&info.path);
        let (w, h) = images::dimensions(&info.path).unwrap_or((0, 0));
        let db = self.db();
        db.execute(
            "INSERT INTO shots(path,folder_id,name,ext,size,mtime,created,added,width,height,state,app)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            params![info.path.to_string_lossy(), folder, stem, ext, info.size, info.mtime,
                    info.created, crate::now(), w, h, state, app],
        )?;
        let id = db.last_insert_rowid();
        db::reindex(&db, id)?;
        Ok(id)
    }

    pub(crate) fn folder_for(&self, path: &Path) -> Result<Option<i64>> {
        let parent = path.parent().unwrap_or(path);
        Ok(self
            .folders()?
            .iter()
            .filter(|f| parent == f.path || (f.recursive && parent.starts_with(&f.path)))
            .max_by_key(|f| f.path.as_os_str().len())
            .map(|f| f.id))
    }
}
