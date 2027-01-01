//! Leaving nothing readable behind. A deleted screenshot's preview and recognized text go at once;
//! its name, tags and hash stay for a month, so they return if the file does.

use crate::{db, App, Result};
use rusqlite::Connection;
use std::collections::HashSet;

impl App {
    /// Drop previews and text of everything in the Trash or missing. Both are made again if the
    /// file comes back.
    pub(crate) fn forget_gone(&self) -> Result<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let ids: Vec<i64> = {
            let mut st = tx.prepare_cached(
                "SELECT id FROM shots WHERE (state='trashed' OR missing_since IS NOT NULL)
                 AND (thumb!='pending' OR ocr!='pending' OR text!='')")?;
            let rows = st.query_map([], |r| r.get(0))?;
            rows.collect::<rusqlite::Result<_>>()?
        };
        for id in &ids {
            tx.execute("UPDATE shots SET thumb='pending',attempts=0,ocr='pending',text='' WHERE id=?1", [id])?;
            db::reindex(&tx, *id)?;
        }
        tx.commit()?;
        // Still holding the database, so the indexer can't be finishing one of these meanwhile.
        self.remove_thumbs(&ids);
        Ok(())
    }

    /// Drop all recognized text, also from the backup.
    pub(crate) fn forget_text(&self) -> Result<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let found = tx.execute("UPDATE shots SET ocr='pending',text='' WHERE ocr!='pending' OR text!=''", [])?;
        if found == 0 {
            return Ok(());
        }
        tx.execute("UPDATE search SET text='' WHERE text!=''", [])?;
        tx.execute("INSERT INTO search(search) VALUES('rebuild')", [])?;
        tx.commit()?;
        // Old pages linger in the write-ahead log until it is emptied.
        db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
        db::backup(&db, &self.db_path)
    }

    /// A file that can't be removed now is caught by `remove_stray_thumbs` at the next launch.
    pub(crate) fn remove_thumbs(&self, ids: &[i64]) {
        if ids.is_empty() {
            return;
        }
        for id in ids {
            let _ = std::fs::remove_file(self.thumb_path(*id));
        }
        let _ = std::fs::remove_file(self.drag_path());
    }

    /// Remove previews that belong to nothing in the library.
    pub(crate) fn remove_stray_thumbs(&self, db: &Connection) -> Result<()> {
        let _ = std::fs::remove_file(self.drag_path());
        let mut st = db.prepare("SELECT id FROM shots WHERE thumb='ready'")?;
        let wanted: HashSet<i64> = st.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        let list = |d: &std::path::Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
        for dir in list(&self.thumbs_dir) {
            for file in list(&dir) {
                let id = file.file_stem().and_then(|s| s.to_str()).and_then(|s| s.parse::<i64>().ok());
                if !id.is_some_and(|id| wanted.contains(&id) && file == self.thumb_path(id)) {
                    let _ = std::fs::remove_file(&file);
                }
            }
            // Only succeeds once the folder is empty.
            let _ = std::fs::remove_dir(&dir);
        }
        Ok(())
    }
}
