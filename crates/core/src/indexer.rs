//! Background work: thumbnails first, then text recognition. Progress lives in the database, so
//! quitting halfway simply continues next time.

use crate::{db, images, App, Event};
use rusqlite::params;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

const MAX_ATTEMPTS: i64 = 3;

struct Job {
    id: i64,
    path: PathBuf,
    mtime: i64,
}

impl App {
    pub fn start_indexer(self: &Arc<Self>) {
        let app = Arc::downgrade(self);
        std::thread::Builder::new()
            .name("indexer".into())
            .spawn(move || loop {
                let Some(app) = app.upgrade() else { return };
                if app.stopping.load(Ordering::Relaxed) {
                    return;
                }
                if !app.index_step() {
                    let guard = app.kicked.lock().unwrap();
                    let (mut g, _) = app
                        .kick_signal
                        .wait_timeout_while(guard, Duration::from_secs(5), |k| !*k)
                        .unwrap();
                    *g = false;
                }
            })
            .expect("start indexer thread");
    }

    pub(crate) fn kick(&self) {
        *self.kicked.lock().unwrap() = true;
        self.kick_signal.notify_all();
    }

    /// Finish everything pending. Used by tests and tools.
    pub fn index_all(&self) {
        while self.index_step() {}
    }

    fn jobs(&self, sql: &str, limit: i64) -> Vec<Job> {
        let db = self.db();
        let run = || -> rusqlite::Result<Vec<Job>> {
            let mut st = db.prepare_cached(sql)?;
            let rows = st.query_map([limit], |r| {
                Ok(Job {
                    id: r.get(0)?,
                    path: PathBuf::from(r.get::<_, String>(1)?),
                    mtime: r.get(2)?,
                })
            })?;
            rows.collect()
        };
        run().unwrap_or_default()
    }

    /// Do one batch. Returns false when there is nothing left.
    fn index_step(&self) -> bool {
        // Leave cores for the person using the Mac. Each worker holds one decoded image.
        let workers = std::thread::available_parallelism().map(|n| n.get() / 2).unwrap_or(1).clamp(1, 4);
        let batch = self.jobs(
            "SELECT id,path,mtime FROM shots WHERE thumb='pending' AND state!='trashed'
             AND missing_since IS NULL ORDER BY created DESC LIMIT ?1",
            workers as i64,
        );
        if !batch.is_empty() {
            std::thread::scope(|s| {
                for job in &batch {
                    s.spawn(|| self.make_thumb(job));
                }
            });
            self.emit(Event::Thumbs(batch.iter().map(|j| j.id).collect()));
            return true;
        }
        if !self.settings().read_text || !self.platform.ocr_available() {
            return false;
        }
        let next = self.jobs(
            "SELECT id,path,mtime FROM shots WHERE ocr='pending' AND thumb='ready' AND state!='trashed'
             AND missing_since IS NULL ORDER BY created DESC LIMIT ?1",
            1,
        );
        let Some(job) = next.first() else { return false };
        let result = self.platform.recognize_text(&job.path);
        let db = self.db();
        // Reading may have been turned off while this image was being read.
        if !self.settings().read_text {
            return false;
        }
        let (state, text) = match result {
            Ok(t) => ("done", t),
            Err(_) => ("failed", String::new()),
        };
        let _ = db.execute(
            "UPDATE shots SET ocr=?1,text=?2 WHERE id=?3 AND mtime=?4 AND state!='trashed' AND missing_since IS NULL",
            params![state, text, job.id, job.mtime],
        );
        let _ = db::reindex(&db, job.id);
        drop(db);
        self.emit(Event::Text(job.id));
        true
    }

    pub fn thumb_path(&self, id: i64) -> PathBuf {
        // One folder per thousand keeps directory listings short in large libraries.
        self.thumbs_dir.join(format!("{}", id / 1000)).join(format!("{id}.img"))
    }

    pub(crate) fn drag_path(&self) -> PathBuf {
        self.thumbs_dir.join("drag.png")
    }

    fn make_thumb(&self, job: &Job) {
        let out = self.thumb_path(job.id);
        let _ = std::fs::create_dir_all(out.parent().unwrap_or(Path::new(".")));
        let converted = out.with_extension("conv");
        let result = match images::analyse(&job.path, None, &out) {
            Err(crate::Error::Unsupported(_)) => self
                .platform
                .convert_for_thumbnail(&job.path, &converted)
                .and_then(|_| images::analyse(&job.path, Some(&converted), &out)),
            other => other,
        };
        let _ = std::fs::remove_file(&converted);
        let db = self.db();
        // These drop the result if the file changed or was deleted while we were reading it.
        let kept = match result {
            Ok(a) => db.execute(
                "UPDATE shots SET width=?1,height=?2,hash=?3,fingerprint=?4,thumb='ready'
                 WHERE id=?5 AND mtime=?6 AND state!='trashed' AND missing_since IS NULL",
                params![a.width, a.height, a.hash, a.fingerprint, job.id, job.mtime],
            ),
            // Give up after a few tries. A file still being written gets a new mtime and a clean slate.
            Err(_) => db.execute(
                "UPDATE shots SET attempts=attempts+1, thumb=CASE WHEN attempts+1>=?1 THEN 'failed' ELSE 'pending' END WHERE id=?2 AND mtime=?3",
                params![MAX_ATTEMPTS, job.id, job.mtime],
            ).map(|_| 0),
        };
        if kept.unwrap_or(0) == 0 {
            let _ = std::fs::remove_file(&out);
        }
    }

    pub fn pending(&self) -> (i64, i64) {
        let db = self.db();
        let n = |sql: &str| db.query_row(sql, [], |r| r.get(0)).unwrap_or(0);
        let live = "state!='trashed' AND missing_since IS NULL";
        (
            n(&format!("SELECT count(*) FROM shots WHERE thumb='pending' AND {live}")),
            if self.settings().read_text && self.platform.ocr_available() {
                n(&format!("SELECT count(*) FROM shots WHERE ocr='pending' AND thumb='ready' AND {live}"))
            } else {
                0
            },
        )
    }
}
