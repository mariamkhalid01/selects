use crate::error::{Error, Result};
use rusqlite::{Connection, OpenFlags};
use std::path::{Path, PathBuf};

const SCHEMA_VERSION: i64 = 1;

const SCHEMA: &str = r#"
CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);

CREATE TABLE folders(
  id INTEGER PRIMARY KEY,
  path TEXT NOT NULL UNIQUE,
  recursive INTEGER NOT NULL DEFAULT 0,
  only_shots INTEGER NOT NULL DEFAULT 1,
  status TEXT NOT NULL DEFAULT 'pending'   -- pending | ok | denied | unavailable
);

CREATE TABLE shots(
  id INTEGER PRIMARY KEY,
  path TEXT NOT NULL UNIQUE,
  folder_id INTEGER REFERENCES folders(id) ON DELETE SET NULL,
  name TEXT NOT NULL,
  ext TEXT NOT NULL,
  size INTEGER NOT NULL,
  mtime INTEGER NOT NULL,
  created INTEGER NOT NULL,                -- unix seconds
  added INTEGER NOT NULL,
  width INTEGER NOT NULL DEFAULT 0,
  height INTEGER NOT NULL DEFAULT 0,
  hash TEXT,
  fingerprint BLOB,                        -- perceptual hash, for finding near-identical shots
  state TEXT NOT NULL DEFAULT 'inbox',     -- inbox | kept | trashed
  state_before TEXT,                       -- what to go back to when a trashed shot is restored
  favorite INTEGER NOT NULL DEFAULT 0,
  app TEXT,
  expires INTEGER,
  missing_since INTEGER,
  trashed_path TEXT,
  trashed_at INTEGER,
  thumb TEXT NOT NULL DEFAULT 'pending',   -- pending | ready | failed
  attempts INTEGER NOT NULL DEFAULT 0,
  ocr TEXT NOT NULL DEFAULT 'pending',     -- pending | done | failed
  text TEXT NOT NULL DEFAULT ''
);
CREATE INDEX shots_created ON shots(created DESC);
CREATE INDEX shots_state ON shots(state, missing_since);
CREATE INDEX shots_hash ON shots(hash);
CREATE INDEX shots_folder ON shots(folder_id);
CREATE INDEX shots_expires ON shots(expires) WHERE expires IS NOT NULL;

CREATE TABLE tags(id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE);
CREATE TABLE shot_tags(
  shot_id INTEGER NOT NULL REFERENCES shots(id) ON DELETE CASCADE,
  tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
  PRIMARY KEY(shot_id, tag_id)
) WITHOUT ROWID;
CREATE INDEX shot_tags_tag ON shot_tags(tag_id);

CREATE TABLE collections(
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL,
  query TEXT                                -- NULL for a hand-picked collection
);
CREATE TABLE collection_items(
  collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
  shot_id INTEGER NOT NULL REFERENCES shots(id) ON DELETE CASCADE,
  PRIMARY KEY(collection_id, shot_id)
) WITHOUT ROWID;
CREATE INDEX collection_items_shot ON collection_items(shot_id);

CREATE VIRTUAL TABLE search USING fts5(name, text, app, tags, tokenize='trigram');

INSERT INTO collections(name, query) VALUES ('This week', 'date:week'), ('Large files', 'size>5mb');
"#;

pub struct Opened {
    pub db: Connection,
    /// Set when the previous database was unreadable and had to be replaced.
    pub recovered: Option<Recovery>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Recovery {
    FromBackup,
    StartedFresh,
}

pub fn open(path: &Path) -> Result<Opened> {
    match try_open(path) {
        Ok(db) => Ok(Opened { db, recovered: None }),
        Err(first) => {
            if !path.exists() {
                return Err(first);
            }
            // Only a damaged file is set aside. A locked or unreadable one is reported as is.
            if !is_damaged(path) {
                return Err(first);
            }
            let stamp = chrono::Utc::now().timestamp();
            let aside = path.with_extension(format!("damaged-{stamp}"));
            std::fs::rename(path, &aside).map_err(|e| Error::io(&e, path))?;
            for suffix in ["-wal", "-shm"] {
                let _ = std::fs::remove_file(with_suffix(path, suffix));
            }
            let backup = backup_path(path);
            if backup.exists() && std::fs::copy(&backup, path).is_ok() {
                if let Ok(db) = try_open(path) {
                    return Ok(Opened { db, recovered: Some(Recovery::FromBackup) });
                }
                let _ = std::fs::remove_file(path);
            }
            Ok(Opened { db: try_open(path)?, recovered: Some(Recovery::StartedFresh) })
        }
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(suffix);
    PathBuf::from(s)
}

pub fn backup_path(path: &Path) -> PathBuf {
    path.with_extension("backup")
}

fn is_damaged(path: &Path) -> bool {
    let check = || -> rusqlite::Result<String> {
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))
    };
    match check() {
        Ok(s) => s != "ok",
        Err(e) => matches!(
            e.sqlite_error_code(),
            Some(rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase)
        ),
    }
}

fn try_open(path: &Path) -> Result<Connection> {
    let mut db = Connection::open(path)?;
    db.busy_timeout(std::time::Duration::from_secs(5))?;
    db.pragma_update(None, "journal_mode", "WAL")?;
    db.pragma_update(None, "synchronous", "NORMAL")?;
    db.pragma_update(None, "foreign_keys", "ON")?;
    // Overwrite what is deleted, so text from a deleted screenshot isn't left inside the file.
    db.pragma_update(None, "secure_delete", "ON")?;
    let ok: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
    if ok != "ok" {
        return Err(Error::Internal("The library database is damaged.".into()));
    }
    let v: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if v > SCHEMA_VERSION {
        return Err(Error::Unsupported(
            "This library was made by a newer version of Selects. Update the app to open it."
                .into(),
        ));
    }
    if v == 0 {
        let tx = db.transaction()?;
        tx.execute_batch(SCHEMA)?;
        tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        tx.commit()?;
    }
    Ok(db)
}

/// Write a consistent copy next to the database, replacing the previous one atomically.
pub fn backup(db: &Connection, path: &Path) -> Result<()> {
    let tmp = path.with_extension("backup-tmp");
    let _ = std::fs::remove_file(&tmp);
    db.execute("VACUUM INTO ?1", [tmp.to_string_lossy()])?;
    std::fs::rename(&tmp, backup_path(path)).map_err(|e| Error::io(&e, &tmp))?;
    Ok(())
}

/// Rebuild the search entry for one shot. Call after its name, text, app or tags change.
pub fn reindex(db: &Connection, id: i64) -> Result<()> {
    db.prepare_cached("DELETE FROM search WHERE rowid=?1")?.execute([id])?;
    db.prepare_cached(
        "INSERT INTO search(rowid,name,text,app,tags)
         SELECT s.id, s.name, s.text, COALESCE(s.app,''),
           COALESCE((SELECT group_concat(t.name,' ') FROM shot_tags st JOIN tags t ON t.id=st.tag_id
                     WHERE st.shot_id=s.id),'')
         FROM shots s WHERE s.id=?1",
    )?
    .execute([id])?;
    Ok(())
}
