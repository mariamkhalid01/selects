//! Undo for anything that changes files or organisation.

use crate::{db, ops, App, Error, Event, Result};
use rusqlite::params;
use std::path::PathBuf;

const LIMIT: usize = 100;

#[derive(Debug, Clone)]
pub struct Flags {
    pub id: i64,
    pub state: String,
    pub favorite: bool,
    pub expires: Option<i64>,
}

#[derive(Debug, Clone)]
pub enum Action {
    Trash(Vec<i64>),
    /// Files that moved or were renamed: (id, where it was).
    Paths(Vec<(i64, PathBuf)>),
    Flags(Vec<Flags>),
    Tagged { tag: String, ids: Vec<i64> },
    Untagged { tag: String, ids: Vec<i64> },
    Collected { collection: i64, ids: Vec<i64> },
    Uncollected { collection: i64, ids: Vec<i64> },
    CollectionDeleted { id: i64, name: String, query: Option<String>, ids: Vec<i64> },
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub label: String,
    pub action: Action,
}

impl App {
    pub(crate) fn remember(&self, label: impl Into<String>, action: Action) {
        let mut u = self.undo.lock().unwrap();
        u.push(Entry { label: label.into(), action });
        if u.len() > LIMIT {
            u.remove(0);
        }
    }

    pub fn undo_label(&self) -> Option<String> {
        self.undo.lock().unwrap().last().map(|e| e.label.clone())
    }

    /// Reverse the latest action. Returns what was undone, or `None` if there was nothing.
    pub fn undo(&self) -> Result<Option<String>> {
        let Some(entry) = self.undo.lock().unwrap().pop() else { return Ok(None) };
        let result = self.reverse(&entry.action);
        // Screenshots back from the Trash need a new preview.
        self.kick();
        self.emit(Event::Changed);
        result.map(|_| Some(entry.label))
    }

    fn reverse(&self, a: &Action) -> Result<()> {
        match a {
            Action::Trash(ids) => {
                let mut lost = 0;
                for id in ids {
                    let (path, trashed): (String, Option<String>) = self.db().query_row(
                        "SELECT path,trashed_path FROM shots WHERE id=?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))?;
                    let home = PathBuf::from(path);
                    let Some(t) = trashed.map(PathBuf::from).filter(|t| t.exists()) else { lost += 1; continue };
                    let dest = match home.parent() {
                        Some(d) => {
                            std::fs::create_dir_all(d).map_err(|e| Error::io(&e, d))?;
                            // Something else may have taken the name since.
                            ops::free_name(d, &home)
                        }
                        None => home.clone(),
                    };
                    ops::move_file(&t, &dest)?;
                    self.db().execute("UPDATE shots SET state=COALESCE(state_before,'kept'),trashed_path=NULL,trashed_at=NULL,expires=NULL WHERE id=?1", [id])?;
                    if dest != home {
                        self.set_path(*id, &dest)?;
                    }
                }
                if lost > 0 {
                    return Err(Error::NotFound(format!(
                        "{lost} {} no longer in the Trash, so {} can’t be put back.",
                        if lost == 1 { "file is" } else { "files are" }, if lost == 1 { "it" } else { "they" })));
                }
            }
            Action::Paths(items) => {
                for (id, old) in items.iter().rev() {
                    let current = self.path_of(*id)?;
                    ops::move_file(&current, old)?;
                    self.set_path(*id, old)?;
                }
            }
            Action::Flags(items) => {
                let db = self.db();
                for f in items {
                    db.execute("UPDATE shots SET state=?1,favorite=?2,expires=?3 WHERE id=?4 AND state!='trashed'",
                        params![f.state, f.favorite, f.expires, f.id])?;
                }
            }
            Action::Tagged { tag, ids } => { self.untag(ids, tag)?; }
            Action::Untagged { tag, ids } => { self.tag(ids, tag)?; }
            Action::Collected { collection, ids } => {
                let db = self.db();
                for id in ids {
                    db.execute("DELETE FROM collection_items WHERE collection_id=?1 AND shot_id=?2", [collection, id])?;
                }
            }
            Action::Uncollected { collection, ids } => { self.collect(*collection, ids)?; }
            Action::CollectionDeleted { id, name, query, ids } => {
                self.db().execute("INSERT INTO collections(id,name,query) VALUES(?1,?2,?3)", params![id, name, query])?;
                self.collect(*id, ids)?;
            }
        }
        Ok(())
    }

    pub(crate) fn path_of(&self, id: i64) -> Result<PathBuf> {
        self.db()
            .query_row("SELECT path FROM shots WHERE id=?1", [id], |r| r.get::<_, String>(0))
            .map(PathBuf::from)
            .map_err(|_| Error::NotFound("That screenshot is no longer in the library.".into()))
    }

    pub(crate) fn set_path(&self, id: i64, path: &std::path::Path) -> Result<()> {
        let (stem, ext) = ops::split_name(path);
        let folder = self.folder_for(path)?;
        let db = self.db();
        db.execute("UPDATE shots SET path=?1,name=?2,ext=?3,folder_id=?4,missing_since=NULL WHERE id=?5",
            params![path.to_string_lossy(), stem, ext, folder, id])?;
        db::reindex(&db, id)
    }

    /// Add a tag, returning only the shots that didn't have it.
    pub(crate) fn tag(&self, ids: &[i64], name: &str) -> Result<Vec<i64>> {
        let mut db = self.db();
        let tx = db.transaction()?;
        tx.execute("INSERT OR IGNORE INTO tags(name) VALUES(?1)", [name])?;
        let tag: i64 = tx.query_row("SELECT id FROM tags WHERE name=?1", [name], |r| r.get(0))?;
        let mut changed = vec![];
        for id in ids {
            if tx.execute("INSERT OR IGNORE INTO shot_tags(shot_id,tag_id) VALUES(?1,?2)", [*id, tag])? > 0 {
                db::reindex(&tx, *id)?;
                changed.push(*id);
            }
        }
        tx.commit()?;
        Ok(changed)
    }

    pub(crate) fn untag(&self, ids: &[i64], name: &str) -> Result<Vec<i64>> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let mut changed = vec![];
        for id in ids {
            if tx.execute("DELETE FROM shot_tags WHERE shot_id=?1 AND tag_id=(SELECT id FROM tags WHERE name=?2)", params![id, name])? > 0 {
                db::reindex(&tx, *id)?;
                changed.push(*id);
            }
        }
        // A tag nobody uses disappears by itself.
        tx.execute("DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM shot_tags)", [])?;
        tx.commit()?;
        Ok(changed)
    }

    pub(crate) fn collect(&self, collection: i64, ids: &[i64]) -> Result<Vec<i64>> {
        let db = self.db();
        let mut changed = vec![];
        for id in ids {
            if db.execute("INSERT OR IGNORE INTO collection_items(collection_id,shot_id) VALUES(?1,?2)", [collection, *id])? > 0 {
                changed.push(*id);
            }
        }
        Ok(changed)
    }
}
