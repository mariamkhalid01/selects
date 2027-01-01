//! The Selects engine. `App::call` is the single entry point used by the desktop app and by the
//! development server, so both run exactly the same code.

mod commands;
pub mod db;
mod error;
mod forget;
pub mod images;
mod indexer;
pub mod ops;
mod platform;
pub mod query;
mod scan;
mod settings;
mod undo;
mod watch;

pub use commands::{Shot, COLUMNS};
pub use error::{Error, Result};
pub use platform::{GenericPlatform, Platform};
pub use settings::{default_shortcuts, Appearance, Settings};

use rusqlite::Connection;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc::Sender, Arc, Condvar, Mutex, MutexGuard};

#[derive(Debug, Clone)]
pub enum Event {
    /// Library contents changed; lists should refresh.
    Changed,
    Thumbs(Vec<i64>),
    Text(i64),
    Settings,
    Stack,
    /// Something worth telling the person about, with an optional undo.
    Notice { message: String, undo: bool },
    Captured { id: i64, copied: bool },
}

impl Event {
    pub fn to_json(&self) -> Value {
        match self {
            Event::Changed => json!({"type":"changed"}),
            Event::Thumbs(ids) => json!({"type":"thumbs","ids":ids}),
            Event::Text(id) => json!({"type":"text","id":id}),
            Event::Settings => json!({"type":"settings"}),
            Event::Stack => json!({"type":"stack"}),
            Event::Notice { message, undo } => json!({"type":"notice","message":message,"undo":undo}),
            Event::Captured { id, copied } => json!({"type":"captured","id":id,"copied":copied}),
        }
    }
}

type Listener = Box<dyn Fn(Event) + Send + Sync>;

pub struct App {
    db: Mutex<Connection>,
    db_path: PathBuf,
    thumbs_dir: PathBuf,
    pub platform: Arc<dyn Platform>,
    listener: Listener,
    settings: Mutex<Settings>,
    undo: Mutex<Vec<undo::Entry>>,
    stack: Mutex<Stack>,
    scan_lock: Mutex<()>,
    kicked: Mutex<bool>,
    kick_signal: Condvar,
    rescan: Mutex<Option<Sender<()>>>,
    stopping: AtomicBool,
}

#[derive(Default)]
struct Stack {
    active: bool,
    items: VecDeque<i64>,
}

pub fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

impl App {
    pub fn open(
        data_dir: &Path,
        cache_dir: &Path,
        platform: Arc<dyn Platform>,
        listener: impl Fn(Event) + Send + Sync + 'static,
    ) -> Result<Arc<Self>> {
        let thumbs_dir = cache_dir.join("thumbnails");
        for d in [data_dir, &thumbs_dir] {
            std::fs::create_dir_all(d).map_err(|e| Error::io(&e, d))?;
        }
        let db_path = data_dir.join("library.db");
        let opened = db::open(&db_path)?;
        let settings = Settings::load(&opened.db)?;
        let app = Arc::new(Self {
            db: Mutex::new(opened.db),
            db_path,
            thumbs_dir,
            platform,
            listener: Box::new(listener),
            settings: Mutex::new(settings),
            undo: Mutex::default(),
            stack: Mutex::default(),
            scan_lock: Mutex::default(),
            kicked: Mutex::default(),
            kick_signal: Condvar::new(),
            rescan: Mutex::default(),
            stopping: AtomicBool::new(false),
        });
        if let Some(r) = opened.recovered {
            let msg = match r {
                db::Recovery::FromBackup => "The library was damaged, so Selects restored its last backup. Your screenshots weren’t affected.",
                db::Recovery::StartedFresh => "The library was damaged and has been rebuilt. Your screenshots are safe, but tags and collections were lost.",
            };
            app.db().execute("INSERT OR REPLACE INTO meta(key,value) VALUES('recovery',?1)", [msg])?;
        }
        app.housekeeping()?;
        Ok(app)
    }

    pub(crate) fn db(&self) -> MutexGuard<'_, Connection> {
        // A panic elsewhere can't leave SQLite half-written, so the connection stays usable.
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn emit(&self, e: Event) {
        (self.listener)(e)
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn save_dir(&self) -> PathBuf {
        let dir = self.settings().save_dir.map(PathBuf::from).unwrap_or_else(|| self.platform.system_screenshot_dir());
        ops::real_path(&dir)
    }

    pub fn stop(&self) {
        self.stopping.store(true, Ordering::Relaxed);
        self.kick();
    }

    /// Forget entries whose file has been gone for a month, clear out what deleted screenshots left
    /// behind, ask again for thumbnails that cache clean-up removed, and keep a daily backup.
    fn housekeeping(&self) -> Result<()> {
        if !self.settings().read_text {
            self.forget_text()?;
        }
        self.forget_gone()?;
        let db = self.db();
        let month_ago = now() - 30 * 86400;
        db.execute("DELETE FROM search WHERE rowid IN (SELECT id FROM shots WHERE missing_since<?1 OR trashed_at<?1)", [month_ago])?;
        db.execute("DELETE FROM shots WHERE missing_since<?1 OR trashed_at<?1", [month_ago])?;
        self.remove_stray_thumbs(&db)?;
        let empty = std::fs::read_dir(&self.thumbs_dir).map(|mut d| d.next().is_none()).unwrap_or(true);
        if empty {
            db.execute("UPDATE shots SET thumb='pending',attempts=0 WHERE thumb='ready'", [])?;
        }
        let stale = std::fs::metadata(db::backup_path(&self.db_path))
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_none_or(|age| age.as_secs() > 86400);
        if stale {
            db::backup(&db, &self.db_path)?;
        }
        Ok(())
    }
}
