//! Everything the interface can ask for.

use crate::undo::{Action, Flags};
use crate::{images, now, ops, query, scan, App, Error, Event, Result, Settings};
use chrono::{DateTime, Datelike, Local};
use rusqlite::{params, params_from_iter, types::Value as Sql, OptionalExtension};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const DAY: i64 = 86400;
const RECENT_DAYS: i64 = 7;
/// Shots look alike when at most this many of 256 fingerprint bits differ…
const ALIKE_BITS: u32 = 18;
/// …and they were taken within this many seconds of each other.
const ALIKE_SECONDS: i64 = 15 * 60;
const ALIKE_MOST: usize = 9;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shot {
    pub id: i64,
    pub path: String,
    pub name: String,
    pub ext: String,
    pub size: i64,
    pub mtime: i64,
    pub created: i64,
    pub added: i64,
    pub width: i64,
    pub height: i64,
    pub state: String,
    pub favorite: bool,
    pub app: Option<String>,
    pub expires: Option<i64>,
    pub thumb: String,
    pub ocr: String,
    pub has_text: bool,
    pub tags: Vec<String>,
}

pub const COLUMNS: &str = "s.id,s.path,s.name,s.ext,s.size,s.mtime,s.created,s.added,s.width,s.height,s.state,\
s.favorite,s.app,s.expires,s.thumb,s.ocr,s.text!='',\
(SELECT group_concat(t.name,char(31)) FROM shot_tags st JOIN tags t ON t.id=st.tag_id WHERE st.shot_id=s.id)";

fn shot(r: &rusqlite::Row) -> rusqlite::Result<Shot> {
    Ok(Shot {
        id: r.get(0)?, path: r.get(1)?, name: r.get(2)?, ext: r.get(3)?, size: r.get(4)?,
        mtime: r.get(5)?, created: r.get(6)?, added: r.get(7)?, width: r.get(8)?, height: r.get(9)?,
        state: r.get(10)?, favorite: r.get(11)?, app: r.get(12)?, expires: r.get(13)?,
        thumb: r.get(14)?, ocr: r.get(15)?, has_text: r.get(16)?,
        tags: r.get::<_, Option<String>>(17)?
            .map(|t| { let mut v: Vec<String> = t.split('\u{1f}').map(String::from).collect(); v.sort_by_key(|s| s.to_lowercase()); v })
            .unwrap_or_default(),
    })
}

#[derive(Deserialize, Debug, Clone)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum View {
    All,
    Inbox,
    Recent,
    Favorites,
    Expiring,
    Collection { id: i64 },
    Tag { name: String },
}

#[derive(Deserialize)]
struct QueryArgs { view: View, #[serde(default)] q: String, #[serde(default)] sort: String }
#[derive(Deserialize)]
struct Ids { ids: Vec<i64> }
#[derive(Deserialize)]
struct Id { id: i64 }
#[derive(Deserialize)]
struct FlagArgs { ids: Vec<i64>, state: Option<String>, favorite: Option<bool>, #[serde(rename = "expireDays")] expire_days: Option<f64> }
#[derive(Deserialize)]
struct Rename { id: i64, name: String }
#[derive(Deserialize)]
struct MoveTo { ids: Vec<i64>, dir: String }
#[derive(Deserialize)]
struct TagArgs { ids: Vec<i64>, name: String }
#[derive(Deserialize)]
struct NewCollection { name: String, query: Option<String>, #[serde(default)] ids: Vec<i64> }
#[derive(Deserialize)]
struct EditCollection { id: i64, name: String, query: Option<String> }
#[derive(Deserialize)]
struct Collect { id: i64, ids: Vec<i64> }
#[derive(Deserialize)]
struct FolderArgs { path: String, #[serde(default)] recursive: bool, #[serde(rename = "onlyShots", default)] only_shots: bool }
#[derive(Deserialize)]
struct EditFolder { id: i64, recursive: bool, #[serde(rename = "onlyShots")] only_shots: bool }
#[derive(Deserialize)]
struct Paths { paths: Vec<String> }

fn args<T: DeserializeOwned>(v: Value) -> Result<T> {
    Ok(serde_json::from_value(v)?)
}

fn plural(n: usize, one: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") }
}

impl App {
    pub fn call(&self, cmd: &str, a: Value) -> Result<Value> {
        let out = match cmd {
            "bootstrap" => return self.bootstrap(),
            "query" => return self.query(args(a)?),
            "rows" => return Ok(serde_json::to_value(self.rows(&args::<Ids>(a)?.ids)?)?),
            "text" => {
                let t: String = self.db().query_row("SELECT text FROM shots WHERE id=?1", [args::<Id>(a)?.id], |r| r.get(0))?;
                return Ok(json!(t));
            }
            "membership" => return self.membership(args::<Id>(a)?.id),
            "sweep" => return self.sweep_groups(),
            "pending" => { let (t, o) = self.pending(); return Ok(json!({"thumbs": t, "text": o})) }

            "set_flags" => self.set_flags(args(a)?)?,
            "rename" => { let r: Rename = args(a)?; self.rename(r.id, &r.name)? }
            "move" => { let r: MoveTo = args(a)?; self.move_to(&r.ids, Path::new(&r.dir))? }
            "trash" => json!(self.trash(&args::<Ids>(a)?.ids, None)?),
            "undo" => json!(self.undo()?),

            "tag" => {
                let r: TagArgs = args(a)?;
                let name = tag_name(&r.name)?;
                let ids = self.tag(&r.ids, &name)?;
                if !ids.is_empty() { self.remember(format!("Tag “{name}”"), Action::Tagged { tag: name, ids }); }
                Value::Null
            }
            "untag" => {
                let r: TagArgs = args(a)?;
                let ids = self.untag(&r.ids, &r.name)?;
                if !ids.is_empty() { self.remember(format!("Remove tag “{}”", r.name), Action::Untagged { tag: r.name, ids }); }
                Value::Null
            }
            "create_collection" => {
                let r: NewCollection = args(a)?;
                let id = {
                    let db = self.db();
                    db.execute("INSERT INTO collections(name,query) VALUES(?1,?2)", params![title(&r.name)?, clean_query(r.query)?])?;
                    db.last_insert_rowid()
                };
                self.collect(id, &r.ids)?;
                json!(id)
            }
            "edit_collection" => {
                let r: EditCollection = args(a)?;
                self.db().execute("UPDATE collections SET name=?1,query=?2 WHERE id=?3 AND (query IS NULL)=(?2 IS NULL)",
                    params![title(&r.name)?, clean_query(r.query)?, r.id])?;
                Value::Null
            }
            "delete_collection" => { self.delete_collection(args::<Id>(a)?.id)?; Value::Null }
            "collect" => {
                let r: Collect = args(a)?;
                let ids = self.collect(r.id, &r.ids)?;
                let n = ids.len();
                if n > 0 { self.remember("Add to collection", Action::Collected { collection: r.id, ids }); }
                json!(n)
            }
            "uncollect" => {
                let r: Collect = args(a)?;
                let mut gone = vec![];
                { let db = self.db();
                  for id in r.ids { if db.execute("DELETE FROM collection_items WHERE collection_id=?1 AND shot_id=?2", [r.id, id])? > 0 { gone.push(id) } } }
                if !gone.is_empty() { self.remember("Remove from collection", Action::Uncollected { collection: r.id, ids: gone }); }
                Value::Null
            }

            "add_folder" => { self.add_folder(args(a)?)?; Value::Null }
            "edit_folder" => {
                let r: EditFolder = args(a)?;
                self.db().execute("UPDATE folders SET recursive=?1,only_shots=?2 WHERE id=?3", params![r.recursive, r.only_shots, r.id])?;
                self.request_scan();
                Value::Null
            }
            "remove_folder" => { self.remove_folder(args::<Id>(a)?.id)?; Value::Null }
            "rescan" => { self.request_scan(); return Ok(Value::Null) }
            "import" => json!(self.import(&args::<Paths>(a)?.paths)?),
            "save_settings" => {
                let s: Settings = args(a)?;
                s.save(&self.db())?;
                let stop_reading = !s.read_text && self.settings().read_text;
                *self.settings.lock().unwrap() = s;
                let forgotten = if stop_reading { self.forget_text() } else { Ok(()) };
                self.kick();
                self.emit(Event::Settings);
                if stop_reading { self.emit(Event::Changed); }
                forgotten?;
                return Ok(Value::Null);
            }
            "clear_thumbnails" => {
                let _ = std::fs::remove_dir_all(&self.thumbs_dir);
                std::fs::create_dir_all(&self.thumbs_dir).map_err(|e| Error::io(&e, &self.thumbs_dir))?;
                self.db().execute("UPDATE shots SET thumb='pending',attempts=0", [])?;
                self.kick();
                Value::Null
            }
            "thumbnail_bytes" => return Ok(json!(dir_size(&self.thumbs_dir))),
            "dismiss_recovery" => { self.db().execute("DELETE FROM meta WHERE key='recovery'", [])?; return Ok(Value::Null) }

            "copy" => {
                let ids = args::<Ids>(a)?.ids;
                self.copy(&ids)?;
                return Ok(json!(ids.len()));
            }
            "copy_text" => {
                let id = args::<Id>(a)?.id;
                let t: String = self.db().query_row("SELECT text FROM shots WHERE id=?1", [id], |r| r.get(0))?;
                if t.trim().is_empty() { return Err(Error::NotFound("There’s no text in this screenshot.".into())); }
                self.platform.copy_text(t.trim())?;
                return Ok(Value::Null);
            }
            "open" => { for p in self.existing(&args::<Ids>(a)?.ids)? { self.platform.open(&p)?; } return Ok(Value::Null) }
            "reveal" => { let p = self.existing(&args::<Ids>(a)?.ids)?; self.platform.reveal(&p)?; return Ok(Value::Null) }

            "stack" => return self.stack_state(),
            "stack_toggle" => { self.stack_toggle(); return self.stack_state() }
            "stack_add" => {
                { let mut s = self.stack.lock().unwrap(); s.active = true;
                  for id in args::<Ids>(a)?.ids { if !s.items.contains(&id) { s.items.push_back(id) } } }
                self.emit(Event::Stack);
                return self.stack_state();
            }
            "stack_remove" => {
                { let ids = args::<Ids>(a)?.ids; self.stack.lock().unwrap().items.retain(|i| !ids.contains(i)); }
                self.emit(Event::Stack);
                return self.stack_state();
            }
            _ => return Err(Error::Invalid(format!("Unknown command “{cmd}”."))),
        };
        self.emit(Event::Changed);
        Ok(out)
    }

    fn bootstrap(&self) -> Result<Value> {
        let save_dir = self.save_dir();
        let db = self.db();
        let count = |w: &str| -> rusqlite::Result<i64> {
            db.query_row(&format!("SELECT count(*) FROM shots s WHERE {LIVE} AND {w}"), [], |r| r.get(0))
        };
        let mut st = db.prepare("SELECT f.id,f.path,f.recursive,f.only_shots,f.status,
            (SELECT count(*) FROM shots s WHERE s.folder_id=f.id AND s.state!='trashed' AND s.missing_since IS NULL) FROM folders f ORDER BY f.id")?;
        let folders = st.query_map([], |r| Ok(json!({
            "id": r.get::<_, i64>(0)?, "path": r.get::<_, String>(1)?, "recursive": r.get::<_, bool>(2)?,
            "onlyShots": r.get::<_, bool>(3)?, "status": r.get::<_, String>(4)?, "count": r.get::<_, i64>(5)?,
        })))?.collect::<rusqlite::Result<Vec<_>>>()?;
        let mut st = db.prepare("SELECT id,name,query FROM collections ORDER BY query IS NOT NULL, name COLLATE NOCASE")?;
        let raw = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<String>>(2)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut collections = vec![];
        for (id, name, q) in raw {
            let (w, p) = where_for(&View::Collection { id }, q.as_deref(), "");
            let n: i64 = db.query_row(&format!("SELECT count(*) FROM shots s WHERE {w}"), params_from_iter(p), |r| r.get(0))?;
            collections.push(json!({"id": id, "name": name, "query": q, "count": n}));
        }
        let mut st = db.prepare("SELECT t.name,count(*) FROM tags t JOIN shot_tags st ON st.tag_id=t.id JOIN shots s ON s.id=st.shot_id
            WHERE s.state!='trashed' AND s.missing_since IS NULL GROUP BY t.id ORDER BY t.name COLLATE NOCASE")?;
        let tags = st.query_map([], |r| Ok(json!({"name": r.get::<_, String>(0)?, "count": r.get::<_, i64>(1)?})))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut st = db.prepare("SELECT app,count(*) c FROM shots s WHERE app IS NOT NULL AND s.state!='trashed' AND s.missing_since IS NULL GROUP BY app ORDER BY c DESC LIMIT 40")?;
        let apps = st.query_map([], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        let recovery: Option<String> = db.query_row("SELECT value FROM meta WHERE key='recovery'", [], |r| r.get(0)).optional()?;
        Ok(json!({
            "settings": self.settings(),
            "saveDir": save_dir,
            "folders": folders, "collections": collections, "tags": tags, "apps": apps,
            "counts": {
                "all": count("1")?, "inbox": count("s.state='inbox'")?, "favorites": count("s.favorite=1")?,
                "expiring": count("s.expires IS NOT NULL")?,
                "recent": count(&format!("s.added>={}", now() - RECENT_DAYS * DAY))?,
            },
            "undo": self.undo_label(),
            "ocr": self.platform.ocr_available(),
            "recovery": recovery,
        }))
    }

    fn query(&self, a: QueryArgs) -> Result<Value> {
        let db = self.db();
        let smart: Option<String> = match a.view {
            View::Collection { id } => db.query_row("SELECT query FROM collections WHERE id=?1", [id], |r| r.get(0)).optional()?.flatten(),
            _ => None,
        };
        let problems = query::compile(&a.q).problems;
        let (w, p) = where_for(&a.view, smart.as_deref(), &a.q);
        let order = match a.sort.as_str() {
            "oldest" => "s.created ASC, s.id ASC",
            "name" => "s.name COLLATE NOCASE ASC, s.id",
            "size" => "s.size DESC, s.id",
            _ => "s.created DESC, s.id DESC",
        };
        let mut st = db.prepare(&format!("SELECT s.id,s.created FROM shots s WHERE {w} ORDER BY {order}"))?;
        let rows = st.query_map(params_from_iter(p), |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut groups: Vec<(String, usize)> = vec![];
        if !matches!(a.sort.as_str(), "name" | "size") {
            let today = Local::now().date_naive();
            for (_, t) in &rows {
                let label = period(*t, today);
                match groups.last_mut() {
                    Some((l, n)) if *l == label => *n += 1,
                    _ => groups.push((label, 1)),
                }
            }
        }
        Ok(json!({
            "ids": rows.iter().map(|r| r.0).collect::<Vec<_>>(),
            "groups": groups.iter().map(|(label, count)| json!({"label": label, "count": count})).collect::<Vec<_>>(),
            "problems": problems,
        }))
    }

    pub fn rows(&self, ids: &[i64]) -> Result<Vec<Shot>> {
        let db = self.db();
        let mut st = db.prepare_cached(&format!("SELECT {COLUMNS} FROM shots s WHERE s.id=?1 AND s.state!='trashed'"))?;
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(s) = st.query_row([id], shot).optional()? { out.push(s) }
        }
        Ok(out)
    }

    fn membership(&self, id: i64) -> Result<Value> {
        let db = self.db();
        let mut st = db.prepare("SELECT collection_id FROM collection_items WHERE shot_id=?1")?;
        let v = st.query_map([id], |r| r.get::<_, i64>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(json!(v))
    }

    /// The inbox as a list of groups, newest first. Near-identical shots taken close together
    /// share a group so the best one can be chosen. A group never holds more than can be shown at
    /// once, because keeping one shot moves the rest of its group to the Trash.
    fn sweep_groups(&self) -> Result<Value> {
        struct Item { id: i64, created: i64, w: i64, h: i64, print: Option<Vec<u8>> }
        // Shots taken a moment ago can only be compared once they've been read. That takes milliseconds
        // each, so wait for it, but never long enough to notice on a big backlog.
        let until = std::time::Instant::now() + std::time::Duration::from_millis(2500);
        while std::time::Instant::now() < until {
            let waiting: bool = self.db().query_row(
                "SELECT EXISTS(SELECT 1 FROM shots WHERE state='inbox' AND thumb='pending' AND missing_since IS NULL)", [], |r| r.get(0))?;
            if !waiting { break; }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        let items: Vec<Item> = {
            let db = self.db();
            let mut st = db.prepare("SELECT id,created,width,height,fingerprint FROM shots s
                WHERE s.state='inbox' AND s.missing_since IS NULL ORDER BY created DESC, id DESC")?;
            let rows = st.query_map([], |r| Ok(Item { id: r.get(0)?, created: r.get(1)?, w: r.get(2)?, h: r.get(3)?, print: r.get(4)? }))?;
            rows.collect::<rusqlite::Result<_>>()?
        };
        let mut groups: Vec<Vec<&Item>> = vec![];
        for i in &items {
            let alike = |g: &Vec<&Item>| {
                let near = g.last().unwrap().created - i.created <= ALIKE_SECONDS;
                near && g.len() < ALIKE_MOST && g.iter().any(|o| match (&o.print, &i.print) {
                    (Some(a), Some(b)) => {
                        // Same shape first: a wide strip and a square never count as versions of each other.
                        (o.w * i.h - i.w * o.h).abs() * 20 <= (o.w * i.h).max(1) && images::distance(a, b) <= ALIKE_BITS
                    }
                    _ => false,
                })
            };
            // Only recent groups can be within reach, so look back a little, not everywhere.
            let at = groups.iter().rev().take(12).position(alike).map(|p| groups.len() - 1 - p);
            match at {
                Some(g) => groups[g].push(i),
                None => groups.push(vec![i]),
            }
        }
        Ok(json!(groups.iter().map(|g| g.iter().map(|i| i.id).collect::<Vec<_>>()).collect::<Vec<_>>()))
    }

    fn set_flags(&self, a: FlagArgs) -> Result<Value> {
        if let Some(s) = &a.state {
            if s != "inbox" && s != "kept" { return Err(Error::Invalid("Unknown state.".into())); }
        }
        // Zero clears the expiry; anything else counts from now.
        let expires = a.expire_days.map(|d| (d > 0.0).then(|| now() + (d * DAY as f64) as i64));
        let mut before = vec![];
        {
            let mut db = self.db();
            let tx = db.transaction()?;
            for id in &a.ids {
                let old = tx.query_row("SELECT state,favorite,expires FROM shots WHERE id=?1 AND state!='trashed'", [id],
                    |r| Ok(Flags { id: *id, state: r.get(0)?, favorite: r.get(1)?, expires: r.get(2)? })).optional()?;
                let Some(old) = old else { continue };
                tx.execute("UPDATE shots SET state=?1,favorite=?2,expires=?3 WHERE id=?4", params![
                    a.state.as_ref().unwrap_or(&old.state), a.favorite.unwrap_or(old.favorite), expires.unwrap_or(old.expires), id])?;
                before.push(old);
            }
            tx.commit()?;
        }
        let label = match (a.expire_days, a.favorite, a.state.as_deref()) {
            (Some(d), ..) if d > 0.0 => "Set expiry",
            (Some(_), ..) => "Clear expiry",
            (_, Some(true), _) => "Favorite",
            (_, Some(false), _) => "Remove favorite",
            (_, _, Some("kept")) => "Keep",
            _ => "Move to Inbox",
        };
        if !before.is_empty() { self.remember(label, Action::Flags(before)); }
        Ok(Value::Null)
    }

    fn rename(&self, id: i64, typed: &str) -> Result<Value> {
        let old = self.path_of(id)?;
        let ext = old.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
        let stem = ops::new_name(typed, &ext.to_lowercase())?;
        let new = old.with_file_name(if ext.is_empty() { stem } else { format!("{stem}.{ext}") });
        if new == old { return Ok(Value::Null); }
        let _hold = self.scan_lock.lock().unwrap();
        ops::move_file(&old, &new)?;
        self.set_path(id, &new)?;
        self.remember("Rename", Action::Paths(vec![(id, old)]));
        Ok(Value::Null)
    }

    fn move_to(&self, ids: &[i64], dir: &Path) -> Result<Value> {
        if !dir.is_dir() { return Err(Error::NotFound("That folder doesn’t exist any more.".into())); }
        let dir = &ops::real_path(dir);
        let _hold = self.scan_lock.lock().unwrap();
        let mut done = vec![];
        let mut failed = None;
        for id in ids {
            let step = || -> Result<Option<PathBuf>> {
                let old = self.path_of(*id)?;
                if old.parent() == Some(dir.as_path()) { return Ok(None); }
                let new = ops::free_name(dir, &old);
                ops::move_file(&old, &new)?;
                self.set_path(*id, &new)?;
                Ok(Some(old))
            };
            match step() {
                Ok(Some(old)) => done.push((*id, old)),
                Ok(None) => {}
                Err(e) => { failed = Some(e); break }
            }
        }
        let n = done.len();
        if n > 0 { self.remember(format!("Move {}", plural(n, "file")), Action::Paths(done)); }
        self.emit(Event::Changed);
        match failed { Some(e) => Err(e), None => Ok(json!(n)) }
    }

    /// Move files to the Trash. Files that already vanished are simply dropped from view.
    pub fn trash(&self, ids: &[i64], label: Option<String>) -> Result<usize> {
        let _hold = self.scan_lock.lock().unwrap();
        let mut done = vec![];
        let mut failed = None;
        for id in ids {
            let path = match self.path_of(*id) { Ok(p) => p, Err(_) => continue };
            if !path.exists() {
                self.db().execute("UPDATE shots SET missing_since=?1 WHERE id=?2 AND missing_since IS NULL", params![now(), id])?;
                continue;
            }
            match self.platform.trash(&path) {
                Ok(to) => {
                    self.db().execute("UPDATE shots SET state_before=state,state='trashed',trashed_path=?1,trashed_at=?2,expires=NULL WHERE id=?3 AND state!='trashed'",
                        params![to.to_string_lossy(), now(), id])?;
                    done.push(*id);
                }
                Err(e) => { failed = Some(e); break }
            }
        }
        { let mut s = self.stack.lock().unwrap(); s.items.retain(|i| !done.contains(i)); }
        let n = done.len();
        if n > 0 { self.remember(label.unwrap_or_else(|| format!("Move {} to Trash", plural(n, "screenshot"))), Action::Trash(done)); }
        // The files are in the Trash either way. If this fails, the next launch tries again.
        let _ = self.forget_gone();
        match failed { Some(e) => { self.emit(Event::Changed); Err(e) } None => Ok(n) }
    }

    /// Move shots whose time is up to the Trash. Call regularly.
    pub fn expire_due(&self) -> Result<usize> {
        let ids: Vec<i64> = {
            let db = self.db();
            let mut st = db.prepare_cached("SELECT id FROM shots s WHERE s.expires<=?1 AND s.state!='trashed' AND s.missing_since IS NULL")?;
            let v = st.query_map([now()], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            v
        };
        if ids.is_empty() { return Ok(0); }
        let n = self.trash(&ids, Some(format!("Expire {}", plural(ids.len(), "screenshot"))))?;
        if n > 0 {
            self.emit(Event::Changed);
            self.emit(Event::Notice { message: format!("{} expired and moved to the Trash", plural(n, "screenshot")), undo: true });
        }
        Ok(n)
    }

    fn delete_collection(&self, id: i64) -> Result<()> {
        let db = self.db();
        let (name, query): (String, Option<String>) = db.query_row("SELECT name,query FROM collections WHERE id=?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|_| Error::NotFound("That collection no longer exists.".into()))?;
        let ids = db.prepare("SELECT shot_id FROM collection_items WHERE collection_id=?1")?
            .query_map([id], |r| r.get(0))?.collect::<rusqlite::Result<Vec<i64>>>()?;
        db.execute("DELETE FROM collections WHERE id=?1", [id])?;
        drop(db);
        self.remember(format!("Delete collection “{name}”"), Action::CollectionDeleted { id, name, query, ids });
        Ok(())
    }

    fn add_folder(&self, a: FolderArgs) -> Result<()> {
        let path = PathBuf::from(&a.path);
        let path = path.canonicalize().map_err(|e| Error::io(&e, &path))?;
        if !path.is_dir() { return Err(Error::Invalid("Choose a folder, not a file.".into())); }
        if path.parent().is_none() { return Err(Error::Invalid("Choose a folder inside the disk instead of the whole disk.".into())); }
        let n = self.db().execute("INSERT OR IGNORE INTO folders(path,recursive,only_shots) VALUES(?1,?2,?3)",
            params![path.to_string_lossy(), a.recursive, a.only_shots])?;
        if n == 0 { return Err(Error::Conflict("Selects is already watching that folder.".into())); }
        self.request_scan();
        Ok(())
    }

    fn remove_folder(&self, id: i64) -> Result<()> {
        let _hold = self.scan_lock.lock().unwrap();
        let mut db = self.db();
        let tx = db.transaction()?;
        let ids: Vec<i64> = {
            let mut st = tx.prepare("SELECT id FROM shots WHERE folder_id=?1")?;
            let rows = st.query_map([id], |r| r.get(0))?;
            rows.collect::<rusqlite::Result<_>>()?
        };
        tx.execute("DELETE FROM search WHERE rowid IN (SELECT id FROM shots WHERE folder_id=?1)", [id])?;
        tx.execute("DELETE FROM shots WHERE folder_id=?1", [id])?;
        tx.execute("DELETE FROM folders WHERE id=?1", [id])?;
        tx.execute("DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM shot_tags)", [])?;
        tx.commit()?;
        self.remove_thumbs(&ids);
        drop(db);
        self.request_scan();
        Ok(())
    }

    /// Copy images dropped onto the window into the save folder. Files already in the library,
    /// or identical to one that is, are left alone.
    fn import(&self, paths: &[String]) -> Result<Value> {
        let dir = self.save_dir();
        std::fs::create_dir_all(&dir).map_err(|e| Error::io(&e, &dir))?;
        let dir = ops::real_path(&dir);
        let _hold = self.scan_lock.lock().unwrap();
        let (mut added, mut skipped, mut unsupported) = (vec![], 0, 0);
        for p in paths {
            let p = Path::new(p);
            if !p.is_file() || !images::supported(&ops::split_name(p).1) { unsupported += 1; continue }
            let size = std::fs::metadata(p).map_err(|e| Error::io(&e, p))?.len() as i64;
            let known: bool = self.db().query_row("SELECT EXISTS(SELECT 1 FROM shots WHERE path=?1 AND state!='trashed')", [p.to_string_lossy()], |r| r.get(0))?;
            let same_size: Vec<String> = {
                let db = self.db();
                let mut st = db.prepare("SELECT path FROM shots s WHERE s.size=?1 AND s.state!='trashed' AND s.missing_since IS NULL")?;
                let v = st.query_map([size], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
                v
            };
            if known { skipped += 1; continue }
            let hash = images::hash_file(p)?;
            if same_size.iter().any(|q| images::hash_file(Path::new(q)).is_ok_and(|h| h == hash)) { skipped += 1; continue }
            let dest = ops::free_name(&dir, p);
            std::fs::copy(p, &dest).map_err(|e| Error::io(&e, &dest))?;
            let folder = self.folder_for(&dest)?;
            added.push(self.insert(&scan::file_info(&dest)?, folder, "inbox", None)?);
        }
        self.kick();
        Ok(json!({"added": added.len(), "duplicates": skipped, "unsupported": unsupported}))
    }

    fn existing(&self, ids: &[i64]) -> Result<Vec<PathBuf>> {
        let mut out = vec![];
        for id in ids {
            let p = self.path_of(*id)?;
            if !p.exists() {
                self.request_scan();
                return Err(Error::NotFound(format!("“{}” was moved or deleted outside Selects.", ops::split_name(&p).0)));
            }
            out.push(p);
        }
        Ok(out)
    }

    fn copy(&self, ids: &[i64]) -> Result<()> {
        let paths = self.existing(ids)?;
        match paths.as_slice() {
            [] => Ok(()),
            [one] => self.platform.copy_image(one, self.settings().copy_file_too),
            // Only files survive as separate items when several are pasted at once.
            many => self.platform.copy_files(many),
        }
    }

    // ---- Capturing ----

    /// Take over a finished capture from a temporary file: clipboard first, because that's what
    /// the person is waiting for, then the library.
    pub fn finish_capture(&self, temp: &Path, app: Option<String>) -> Result<i64> {
        let dir = self.save_dir();
        std::fs::create_dir_all(&dir).map_err(|e| Error::io(&e, &dir))?;
        let dir = ops::real_path(&dir);
        let id = {
            let _hold = self.scan_lock.lock().unwrap();
            let stamp = Local::now().format("Screenshot %Y-%m-%d at %H.%M.%S.png").to_string();
            let dest = ops::free_name(&dir, Path::new(&stamp));
            ops::move_file(temp, &dest)?;
            let copied = self.settings().auto_copy;
            let copy = if copied { self.platform.copy_image(&dest, self.settings().copy_file_too) } else { Ok(()) };
            let folder = self.folder_for(&dest)?;
            let id = self.insert(&scan::file_info(&dest)?, folder, "inbox", app.as_deref())?;
            self.push_if_stacking(id);
            self.emit(Event::Captured { id, copied: copied && copy.is_ok() });
            copy?;
            id
        };
        self.kick();
        self.emit(Event::Changed);
        Ok(id)
    }

    /// Screenshots taken with the macOS shortcuts, noticed by the folder watcher.
    pub fn arrived(&self, ids: &[i64]) {
        let Ok(mut shots) = self.rows(ids) else { return };
        // Files synced or copied in from elsewhere are old; only react to fresh captures.
        shots.retain(|s| (0..30).contains(&(now() - s.created)));
        shots.sort_by_key(|s| s.created);
        for s in &shots { self.push_if_stacking(s.id); }
        if let Some(s) = shots.last() {
            let copied = self.settings().auto_copy && self.platform.copy_image(Path::new(&s.path), self.settings().copy_file_too).is_ok();
            self.emit(Event::Captured { id: s.id, copied });
        }
    }

    // ---- Paste Stack ----

    fn push_if_stacking(&self, id: i64) {
        let mut s = self.stack.lock().unwrap();
        if s.active && !s.items.contains(&id) {
            s.items.push_back(id);
            drop(s);
            self.emit(Event::Stack);
        }
    }

    pub fn stack_toggle(&self) -> bool {
        let active = {
            let mut s = self.stack.lock().unwrap();
            s.active = !s.active;
            s.items.clear();
            s.active
        };
        self.emit(Event::Stack);
        active
    }

    fn stack_state(&self) -> Result<Value> {
        let s = self.stack.lock().unwrap();
        Ok(json!({"active": s.active, "items": s.items}))
    }

    /// Put the next stacked shot on the clipboard. Returns how many remain, or `None` when the
    /// stack was already empty.
    pub fn stack_next(&self) -> Result<Option<usize>> {
        loop {
            let (id, left) = {
                let mut s = self.stack.lock().unwrap();
                let Some(id) = s.items.pop_front() else { return Ok(None) };
                if s.items.is_empty() { s.active = false; }
                (id, s.items.len())
            };
            self.emit(Event::Stack);
            // Skip shots deleted since they were stacked.
            let Ok(paths) = self.existing(&[id]) else { continue };
            self.platform.copy_image(&paths[0], self.settings().copy_file_too)?;
            return Ok(Some(left));
        }
    }

    /// The most recent area capture, for “repeat last area”.
    pub fn last_capture_rect(&self) -> Option<[f64; 4]> {
        let paths: Vec<String> = {
            let db = self.db();
            let mut st = db.prepare("SELECT path FROM shots s WHERE s.state!='trashed' AND s.missing_since IS NULL ORDER BY created DESC LIMIT 30").ok()?;
            let v = st.query_map([], |r| r.get(0)).ok()?.flatten().collect();
            v
        };
        paths.iter().find_map(|p| self.platform.capture_rect(Path::new(p)))
    }

    /// File and MIME type behind a shot, for the preview.
    pub fn original(&self, id: i64) -> Result<(PathBuf, &'static str)> {
        let p = self.path_of(id)?;
        let mime = images::mime(&ops::split_name(&p).1);
        Ok((p, mime))
    }

    /// A small picture to carry under the pointer while dragging.
    pub fn drag_image(&self, id: i64) -> Result<PathBuf> {
        let out = self.drag_path();
        images::shrink(&self.thumb_path(id), &out, 160)?;
        Ok(out)
    }
}

const LIVE: &str = "s.state!='trashed' AND s.missing_since IS NULL";

fn where_for(view: &View, smart: Option<&str>, q: &str) -> (String, Vec<Sql>) {
    let mut w = vec![LIVE.to_string()];
    let mut p: Vec<Sql> = vec![];
    match view {
        View::All => {}
        View::Inbox => w.push("s.state='inbox'".into()),
        View::Recent => { w.push("s.added>=?".into()); p.push((now() - RECENT_DAYS * DAY).into()) }
        View::Favorites => w.push("s.favorite=1".into()),
        View::Expiring => w.push("s.expires IS NOT NULL".into()),
        View::Collection { id } => match smart {
            Some(s) => { let c = query::compile(s); w.extend(c.clauses); p.extend(c.params) }
            None => { w.push("s.id IN (SELECT shot_id FROM collection_items WHERE collection_id=?)".into()); p.push((*id).into()) }
        },
        View::Tag { name } => {
            w.push("s.id IN (SELECT st.shot_id FROM shot_tags st JOIN tags t ON t.id=st.tag_id WHERE t.name=?)".into());
            p.push(name.clone().into());
        }
    }
    let c = query::compile(q);
    w.extend(c.clauses);
    p.extend(c.params);
    (w.join(" AND "), p)
}

fn period(t: i64, today: chrono::NaiveDate) -> String {
    let Some(d) = DateTime::from_timestamp(t, 0) else { return "Unknown date".into() };
    let d = d.with_timezone(&Local).date_naive();
    match (today - d).num_days() {
        i64::MIN..=0 => "Today".into(),
        1 => "Yesterday".into(),
        2..=6 => d.format("%A").to_string(),
        _ if d.year() == today.year() => d.format("%B").to_string(),
        _ => d.format("%B %Y").to_string(),
    }
}

fn title(s: &str) -> Result<String> {
    let s = s.trim();
    if s.is_empty() { return Err(Error::Invalid("Give the collection a name.".into())); }
    Ok(s.chars().take(80).collect())
}

fn tag_name(s: &str) -> Result<String> {
    let s = s.trim().trim_start_matches('#').replace(['"', '\u{1f}'], "");
    if s.is_empty() { return Err(Error::Invalid("Type a tag first.".into())); }
    Ok(s.chars().take(40).collect())
}

fn clean_query(q: Option<String>) -> Result<Option<String>> {
    let Some(q) = q else { return Ok(None) };
    let q = q.trim().to_string();
    if q.is_empty() { return Err(Error::Invalid("Add at least one rule.".into())); }
    if let Some(p) = query::compile(&q).problems.first() {
        return Err(Error::Invalid(format!("Selects doesn’t understand “{p}”.")));
    }
    Ok(Some(q))
}

fn dir_size(p: &Path) -> u64 {
    std::fs::read_dir(p).map(|d| d.flatten().map(|e| match e.metadata() {
        Ok(m) if m.is_dir() => dir_size(&e.path()),
        Ok(m) => m.len(),
        Err(_) => 0,
    }).sum()).unwrap_or(0)
}

