//! Reacting to changes on disk while the app is open.

use crate::{App, Event};
use notify::{RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

impl App {
    /// Scan now, then watch. `on_new` receives shots that appeared after the first scan.
    pub fn start_watching(self: &Arc<Self>, on_new: impl Fn(&Arc<App>, Vec<i64>) + Send + 'static) {
        let app = Arc::downgrade(self);
        let (tx, rx) = mpsc::channel::<()>();
        *self.rescan.lock().unwrap() = Some(tx.clone());
        std::thread::Builder::new()
            .name("watcher".into())
            .spawn(move || {
                let mut first = true;
                let mut watcher: Option<notify::RecommendedWatcher> = None;
                let mut watched: Vec<(PathBuf, bool)> = vec![];
                loop {
                    let Some(app) = app.upgrade() else { return };
                    let folders: Vec<_> =
                        app.folders().unwrap_or_default().into_iter().map(|f| (f.path, f.recursive)).collect();
                    let changed = folders != watched || watcher.is_none();
                    let folders_same = folders == watched;
                    if changed {
                        // Start listening before scanning, so nothing slips in between.
                        let tx = tx.clone();
                        watcher = notify::recommended_watcher(move |e: notify::Result<notify::Event>| {
                            if e.map(|e| !e.kind.is_access()).unwrap_or(true) {
                                let _ = tx.send(());
                            }
                        })
                        .ok();
                        if let Some(w) = watcher.as_mut() {
                            for (p, recursive) in &folders {
                                let mode = if *recursive { RecursiveMode::Recursive } else { RecursiveMode::NonRecursive };
                                let _ = w.watch(p, mode);
                            }
                        }
                        watched = folders;
                    }
                    let added = app.scan_all().unwrap_or_default();
                    // Files found because a folder was just added are not new captures.
                    if !first && folders_same && !added.is_empty() {
                        on_new(&app, added);
                    }
                    first = false;
                    app.emit(Event::Changed);
                    drop(app);

                    // Wait for a change (or a minute, to notice reconnected disks), then let the
                    // burst of events that follows a capture settle.
                    if rx.recv_timeout(Duration::from_secs(60)) == Err(mpsc::RecvTimeoutError::Disconnected) {
                        return;
                    }
                    let deadline = Instant::now() + Duration::from_secs(2);
                    while Instant::now() < deadline && rx.recv_timeout(Duration::from_millis(150)).is_ok() {}
                }
            })
            .expect("start watcher thread");
    }

    pub fn request_scan(&self) {
        if let Some(tx) = self.rescan.lock().unwrap().as_ref() {
            let _ = tx.send(());
        }
    }
}
