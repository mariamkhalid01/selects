use selects_core::{db, App, Error, GenericPlatform};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct Lib { _d: tempfile::TempDir, root: PathBuf, app: Arc<App>, os: Arc<GenericPlatform> }

fn open(root: &Path) -> (Arc<App>, Arc<GenericPlatform>) {
    let os = Arc::new(GenericPlatform::new(root.join("trash"), root.join("shots")));
    (App::open(&root.join("data"), &root.join("cache"), os.clone(), |_| {}).unwrap(), os)
}

/// `seed` changes the picture's layout, so different seeds look different to the fingerprint.
fn png(path: &Path, w: u32, h: u32, seed: u32) {
    let img = image::RgbImage::from_fn(w, h, |x, y| {
        let cell = (x * 9 / w + 1) * 7919 + (y * 9 / h + 1) * 104729 + seed * 1299709;
        let v = (cell.wrapping_mul(2654435761) >> 24) as u8;
        image::Rgb([v, v, v])
    });
    img.save(path).unwrap();
}

impl Lib {
    fn new() -> Self {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().canonicalize().unwrap();
        std::fs::create_dir_all(root.join("shots")).unwrap();
        let (app, os) = open(&root);
        app.call("add_folder", json!({"path": root.join("shots"), "onlyShots": false})).unwrap();
        Lib { _d: d, root, app, os }
    }
    fn shot(&self, name: &str) -> PathBuf { self.root.join("shots").join(name) }
    fn sync(&self) { self.app.scan_all().unwrap(); self.app.index_all(); }
    fn find(&self, q: &str) -> Vec<i64> { self.view(json!({"kind":"all"}), q) }
    fn view(&self, view: Value, q: &str) -> Vec<i64> {
        let r = self.app.call("query", json!({"view": view, "q": q, "sort": "name"})).unwrap();
        r["ids"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect()
    }
    fn names(&self, q: &str) -> Vec<String> {
        self.app.rows(&self.find(q)).unwrap().into_iter().map(|s| s.name).collect()
    }
}

#[test]
fn finds_images_and_ignores_everything_else() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    std::fs::write(l.shot("notes.txt"), "x").unwrap();
    std::fs::write(l.shot(".hidden.png"), "x").unwrap();
    std::fs::write(l.shot("broken.png"), "not an image").unwrap();
    l.sync();
    assert_eq!(l.names(""), ["a", "broken"]);
    let rows = l.app.rows(&l.find("")).unwrap();
    assert_eq!((rows[0].width, rows[0].height, rows[0].thumb.as_str()), (40, 30, "ready"));
    assert!(l.app.thumb_path(rows[0].id).exists());
    assert_eq!(rows[1].thumb, "failed", "an unreadable file is shown as such, not dropped");
    l.sync();
    assert_eq!(l.find("").len(), 2, "scanning twice adds nothing");
}

#[test]
fn only_screenshots_are_picked_from_mixed_folders() {
    let l = Lib::new();
    let desk = l.root.join("desktop");
    std::fs::create_dir_all(&desk).unwrap();
    png(&desk.join("Screenshot 2026-12-30 at 10.00.00.png"), 20, 20, 1);
    png(&desk.join("holiday.png"), 20, 20, 2);
    l.app.call("add_folder", json!({"path": desk, "onlyShots": true})).unwrap();
    l.sync();
    assert_eq!(l.names("").len(), 1);
}

#[test]
fn search_covers_names_tags_types_dimensions_folders_and_sizes() {
    let l = Lib::new();
    png(&l.shot("Invoice March.png"), 64, 48, 1);
    png(&l.shot("Boarding pass.jpg"), 100, 50, 2);
    l.sync();
    let invoice = l.find("invoice")[0];
    l.app.call("tag", json!({"ids":[invoice], "name":"#Taxes"})).unwrap();
    assert_eq!(l.find("tag:taxes"), [invoice]);
    assert_eq!(l.find("taxes"), [invoice]);
    assert_eq!(l.find("oice"), [invoice], "matches inside words");
    assert_eq!(l.find("in"), l.find("in"), "short terms work");
    assert_eq!(l.names("type:jpeg"), ["Boarding pass"]);
    assert_eq!(l.find("64x48"), [invoice]);
    assert_eq!(l.names("width>64"), ["Boarding pass"]);
    assert_eq!(l.find("folder:shots").len(), 2);
    assert_eq!(l.find("folder:invoice").len(), 0, "folder: looks at folders, not names");
    assert_eq!(l.find("date:today").len(), 2);
    assert_eq!(l.find("before:today").len(), 0);
    assert_eq!(l.find("size>1gb").len(), 0);
    assert_eq!(l.names("-tag:taxes"), ["Boarding pass"]);
    assert_eq!(l.find("100%\" OR 1=1 --").len(), 0, "odd input is harmless");
}

#[test]
fn moved_and_renamed_files_keep_their_tags() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    l.sync();
    let id = l.find("")[0];
    l.app.call("tag", json!({"ids":[id], "name":"keep"})).unwrap();
    std::fs::rename(l.shot("a.png"), l.shot("renamed in Finder.png")).unwrap();
    l.sync();
    assert_eq!(l.find("tag:keep"), [id]);
    assert_eq!(l.names(""), ["renamed in Finder"]);
}

#[test]
fn deleted_files_disappear_and_come_back_with_their_metadata() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    l.sync();
    let id = l.find("")[0];
    l.app.call("set_flags", json!({"ids":[id], "favorite":true})).unwrap();
    std::fs::rename(l.shot("a.png"), l.root.join("a.png")).unwrap();
    l.sync();
    assert!(l.find("").is_empty());
    assert!(matches!(l.app.call("open", json!({"ids":[id]})), Err(Error::NotFound(_))));
    std::fs::rename(l.root.join("a.png"), l.shot("a.png")).unwrap();
    l.sync();
    assert_eq!(l.find("is:favorite"), [id]);
}

#[test]
fn an_unplugged_folder_does_not_empty_the_library() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    l.sync();
    std::fs::rename(l.root.join("shots"), l.root.join("away")).unwrap();
    l.sync();
    assert_eq!(l.find("").len(), 1);
    let b = l.app.call("bootstrap", json!({})).unwrap();
    assert_eq!(b["folders"][0]["status"], "unavailable");
}

#[test]
fn trash_can_be_undone_even_if_the_name_was_taken() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    l.sync();
    let id = l.find("")[0];
    l.app.call("trash", json!({"ids":[id]})).unwrap();
    assert!(!l.shot("a.png").exists());
    assert!(l.find("").is_empty());
    std::fs::write(l.shot("a.png"), "someone else").unwrap();
    assert_eq!(l.app.undo().unwrap().unwrap(), "Move 1 screenshot to Trash");
    assert_eq!(std::fs::read_to_string(l.shot("a.png")).unwrap(), "someone else");
    assert!(l.shot("a 2.png").exists());
    assert_eq!(l.find("is:new"), [id], "goes back to the state it had");
}

#[test]
fn rename_and_move_are_safe_and_undoable() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    png(&l.shot("b.png"), 40, 30, 2);
    l.sync();
    let a = l.find("name:a")[0];
    let clash = l.app.call("rename", json!({"id":a, "name":"b"}));
    assert!(matches!(clash, Err(Error::Conflict(_))));
    l.app.call("rename", json!({"id":a, "name":"Better name"})).unwrap();
    assert!(l.shot("Better name.png").exists());
    let other = l.root.join("other");
    std::fs::create_dir(&other).unwrap();
    std::fs::write(other.join("Better name.png"), "taken").unwrap();
    l.app.call("move", json!({"ids":[a], "dir":other})).unwrap();
    assert!(other.join("Better name 2.png").exists());
    l.app.undo().unwrap();
    l.app.undo().unwrap();
    assert!(l.shot("a.png").exists());
    assert_eq!(l.names(""), ["a", "b"]);
}

#[test]
fn collections_smart_collections_and_their_undo() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    png(&l.shot("b.png"), 80, 30, 2);
    l.sync();
    let ids = l.find("");
    let c = l.app.call("create_collection", json!({"name":"Trip", "ids":[ids[0]]})).unwrap();
    let smart = l.app.call("create_collection", json!({"name":"Wide", "query":"width>50"})).unwrap();
    assert_eq!(l.view(json!({"kind":"collection","id":c}), ""), [ids[0]]);
    assert_eq!(l.view(json!({"kind":"collection","id":smart}), ""), [ids[1]]);
    assert!(l.app.call("create_collection", json!({"name":"x", "query":"size>huge"})).is_err());
    l.app.call("delete_collection", json!({"id":c})).unwrap();
    assert!(l.shot("a.png").exists(), "deleting a collection never touches files");
    l.app.undo().unwrap();
    assert_eq!(l.view(json!({"kind":"collection","id":c}), ""), [ids[0]]);
}

#[test]
fn sweep_groups_versions_of_the_same_screen() {
    let l = Lib::new();
    png(&l.shot("one.png"), 900, 600, 1);
    // The same screen with a small change in one corner.
    let mut img = image::open(l.shot("one.png")).unwrap().to_rgb8();
    for x in 0..60 { for y in 0..40 { img.put_pixel(x, y, image::Rgb([200, 0, 0])); } }
    img.save(l.shot("two.png")).unwrap();
    png(&l.shot("other.png"), 900, 600, 77);
    l.sync();
    let g = l.app.call("sweep", json!({})).unwrap();
    let mut sizes: Vec<usize> = g.as_array().unwrap().iter().map(|g| g.as_array().unwrap().len()).collect();
    sizes.sort();
    assert_eq!(sizes, [1, 2]);
    l.app.call("set_flags", json!({"ids": l.find(""), "state":"kept"})).unwrap();
    assert_eq!(l.app.call("sweep", json!({})).unwrap(), json!([]));
}

/// Keeping one shot trashes the rest of its group, so a group must fit on screen.
#[test]
fn sweep_never_groups_more_than_it_can_show() {
    let l = Lib::new();
    png(&l.shot("0.png"), 90, 60, 1);
    for n in 1..21 { std::fs::copy(l.shot("0.png"), l.shot(&format!("{n}.png"))).unwrap(); }
    l.sync();
    let g = l.app.call("sweep", json!({})).unwrap();
    let sizes: Vec<usize> = g.as_array().unwrap().iter().map(|g| g.as_array().unwrap().len()).collect();
    assert_eq!(sizes, [9, 9, 3], "nothing is left out either");
}

#[test]
fn expired_shots_go_to_the_trash_and_can_be_rescued() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    png(&l.shot("b.png"), 40, 30, 2);
    l.sync();
    let ids = l.find("");
    l.app.call("set_flags", json!({"ids":[ids[0]], "expireDays":7, "state":"kept"})).unwrap();
    assert_eq!(l.app.expire_due().unwrap(), 0);
    l.app.call("set_flags", json!({"ids":[ids[0]], "expireDays":0.0000001})).unwrap();
    assert_eq!(l.app.expire_due().unwrap(), 1);
    assert_eq!(l.find(""), [ids[1]]);
    l.app.undo().unwrap();
    assert!(l.shot("a.png").exists());
    assert_eq!(l.app.expire_due().unwrap(), 0, "a rescued shot doesn't expire again at once");
}

#[test]
fn captures_are_copied_saved_and_stacked_in_order() {
    let l = Lib::new();
    let tmp = |n: u32| { let p = l.root.join(format!("cap{n}.png")); png(&p, 20 + n, 20, n); p };
    let first = l.app.finish_capture(&tmp(1), Some("Figma".into())).unwrap();
    let clip = l.os.clipboard.lock().unwrap()[0].clone();
    assert!(clip.starts_with("image:") && clip.contains("Screenshot "), "{clip}");
    assert_eq!(l.find("app:figma"), [first]);

    l.app.stack_toggle();
    let a = l.app.finish_capture(&tmp(2), None).unwrap();
    let b = l.app.finish_capture(&tmp(3), None).unwrap();
    assert_eq!(l.app.call("stack", json!({})).unwrap()["items"], json!([a, b]));
    assert_eq!(l.app.stack_next().unwrap(), Some(1));
    let path_a = l.app.rows(&[a]).unwrap()[0].path.clone();
    assert!(l.os.clipboard.lock().unwrap()[0].ends_with(&path_a));
    assert_eq!(l.app.stack_next().unwrap(), Some(0));
    assert_eq!(l.app.stack_next().unwrap(), None);
    l.sync();
    assert_eq!(l.find("").len(), 3, "the watcher doesn't add captures a second time");
}

#[test]
fn auto_copy_can_be_turned_off() {
    let l = Lib::new();
    let mut s = serde_json::to_value(l.app.settings()).unwrap();
    s["autoCopy"] = json!(false);
    l.app.call("save_settings", s).unwrap();
    let p = l.root.join("c.png");
    png(&p, 20, 20, 1);
    l.app.finish_capture(&p, None).unwrap();
    assert!(l.os.clipboard.lock().unwrap().is_empty());
}

#[test]
fn importing_copies_once() {
    let l = Lib::new();
    let p = l.root.join("Dropped.png");
    png(&p, 40, 30, 5);
    let r = l.app.call("import", json!({"paths":[p]})).unwrap();
    assert_eq!(r["added"], 1);
    assert!(p.exists(), "the original stays where it was");
    let r = l.app.call("import", json!({"paths":[p, l.shot("Dropped.png"), l.root.join("nope.txt")]})).unwrap();
    assert_eq!((&r["added"], &r["duplicates"], &r["unsupported"]), (&json!(0), &json!(2), &json!(1)));
}

#[test]
fn a_damaged_library_is_restored_from_backup() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    l.sync();
    l.app.call("tag", json!({"ids": l.find(""), "name":"precious"})).unwrap();
    let path = l.root.join("data/library.db");
    db::backup(&db::open(&path).unwrap().db, &path).unwrap();
    let root = l.root.clone();
    let Lib { app, _d, .. } = l;
    drop(app);
    std::fs::write(&path, vec![7u8; 9000]).unwrap();
    let _ = std::fs::remove_file(root.join("data/library.db-wal"));
    let (app, _) = open(&root);
    let b = app.call("bootstrap", json!({})).unwrap();
    assert_eq!(b["tags"][0]["name"], "precious");
    assert!(b["recovery"].as_str().unwrap().contains("backup"));
    assert!(std::fs::read_dir(root.join("data")).unwrap().flatten().any(|e| e.file_name().to_string_lossy().contains("damaged")));
}

#[test]
fn interrupted_indexing_resumes() {
    let l = Lib::new();
    for n in 0..5 { png(&l.shot(&format!("{n}.png")), 40, 30, n); }
    l.app.scan_all().unwrap(); // found, but no thumbnails made yet
    let root = l.root.clone();
    let Lib { app, _d, .. } = l;
    drop(app);
    let (app, _) = open(&root);
    assert_eq!(app.pending().0, 5);
    app.index_all();
    assert_eq!(app.pending().0, 0);
}

#[test]
fn removing_a_folder_leaves_its_files() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    l.sync();
    let id = l.find("")[0];
    l.app.call("remove_folder", json!({"id":1})).unwrap();
    assert!(l.find("").is_empty());
    assert!(l.shot("a.png").exists());
    assert!(!l.app.thumb_path(id).exists(), "but not its previews");
}

/// Search has to feel instant in a big library. Generous limits: this guards against
/// accidental full scans, it isn't a benchmark.
#[test]
fn large_libraries_stay_fast() {
    let l = Lib::new();
    let d = db::open(&l.root.join("data/library.db")).unwrap().db;
    d.execute_batch("
      WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<20000)
      INSERT INTO shots(path,name,ext,size,mtime,created,added,state,thumb,ocr,text)
      SELECT '/x/'||i||'.png','Screenshot '||i,'png',i*100,i,1700000000+i*900,1700000000,'kept','ready','done',
        'the quick brown fox '||i||' jumps over a lazy dog and orders lunch '||(i*7919) FROM n;
      INSERT INTO search(rowid,name,text,app,tags) SELECT id,name,text,'','' FROM shots;").unwrap();
    for q in ["", "lunch", "79190", "size>1mb date:2024"] {
        let t = std::time::Instant::now();
        let n = l.find(q).len();
        let ms = t.elapsed().as_millis();
        println!("{q:?}: {n} results in {ms} ms");
        assert!(ms < 600, "{q:?} took {ms} ms");
    }
}

/// A Desktop moved to another disk is a link. Reaching it by either path must give one entry.
#[cfg(unix)]
#[test]
fn a_linked_folder_does_not_list_captures_twice() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().canonicalize().unwrap();
    for f in ["real", "other"] { std::fs::create_dir(root.join(f)).unwrap(); }
    std::os::unix::fs::symlink(root.join("real"), root.join("shots")).unwrap();
    std::os::unix::fs::symlink(root.join("other"), root.join("link")).unwrap();
    let (app, _os) = open(&root);
    for f in ["shots", "other"] { app.call("add_folder", json!({"path": root.join(f), "onlyShots": false})).unwrap(); }
    png(&root.join("temp.png"), 40, 30, 1);
    let id = app.finish_capture(&root.join("temp.png"), Some("Maps".into())).unwrap();
    let count = || app.call("query", json!({"view": {"kind":"all"}, "q": "", "sort": "name"})).unwrap()["ids"].as_array().unwrap().len();
    app.scan_all().unwrap();
    assert_eq!(count(), 1);
    app.call("move", json!({"ids": [id], "dir": root.join("link")})).unwrap();
    app.scan_all().unwrap();
    assert_eq!(count(), 1);
}

/// Give a shot some recognized text, whether or not this machine can read any.
fn write_text(root: &Path, id: i64, text: &str) {
    let d = db::open(&root.join("data/library.db")).unwrap().db;
    d.execute("UPDATE shots SET ocr='done',text=?1 WHERE id=?2", rusqlite::params![text, id]).unwrap();
    db::reindex(&d, id).unwrap();
}

/// Whether any file of the library contains this, as someone looking at the raw bytes would see it.
fn on_disk(root: &Path, needle: &str) -> Vec<String> {
    std::fs::read_dir(root.join("data")).unwrap().flatten()
        .filter(|f| std::fs::read(f.path()).unwrap().windows(needle.len()).any(|w| w == needle.as_bytes()))
        .map(|f| f.file_name().to_string_lossy().into_owned()).collect()
}

#[test]
fn deleting_leaves_no_preview_or_text_and_undo_makes_them_again() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    png(&l.shot("b.png"), 40, 30, 2);
    l.sync();
    let (a, b) = (l.find("name:a")[0], l.find("name:b")[0]);
    for id in [a, b] { write_text(&l.root, id, "quokka passphrase"); }
    assert_eq!(l.find("quokka").len(), 2);
    l.app.call("tag", json!({"ids":[a], "name":"kept tag"})).unwrap();
    l.app.drag_image(a).unwrap();

    l.app.call("trash", json!({"ids":[a]})).unwrap();
    assert!(!l.app.thumb_path(a).exists());
    assert!(!l.root.join("cache/thumbnails/drag.png").exists());
    assert_eq!(l.app.call("text", json!({"id":a})).unwrap(), json!(""));
    assert!(l.app.thumb_path(b).exists(), "others are left alone");
    l.app.index_all();
    assert!(!l.app.thumb_path(a).exists(), "nothing is made for a file in the Trash");

    l.app.undo().unwrap();
    l.app.index_all();
    assert!(l.app.thumb_path(a).exists());
    assert_eq!(l.find("tag:\"kept tag\""), [a]);

    // Deleted in Finder instead.
    std::fs::remove_file(l.shot("b.png")).unwrap();
    l.sync();
    assert!(!l.app.thumb_path(b).exists());
    let root = l.root.clone();
    let Lib { app, _d, .. } = l;
    drop(app);
    assert!(on_disk(&root, "quokka").is_empty(), "{:?}", on_disk(&root, "quokka"));
}

#[test]
fn a_file_moved_between_folders_keeps_its_text() {
    let l = Lib::new();
    let other = l.root.join("other");
    std::fs::create_dir_all(&other).unwrap();
    l.app.call("add_folder", json!({"path": other})).unwrap();
    png(&l.shot("a.png"), 40, 30, 1);
    l.sync();
    let id = l.find("")[0];
    write_text(&l.root, id, "quokka");
    std::fs::rename(l.shot("a.png"), other.join("a.png")).unwrap();
    l.sync();
    assert_eq!(l.find("quokka"), [id]);
}

#[test]
fn turning_off_reading_removes_the_text() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    l.sync();
    let id = l.find("")[0];
    write_text(&l.root, id, "quokka passphrase");
    {
        let d = db::open(&l.root.join("data/library.db")).unwrap().db;
        db::backup(&d, &l.root.join("data/library.db")).unwrap();
    }
    assert!(!on_disk(&l.root, "quokka").is_empty());
    let mut s = l.app.call("bootstrap", json!({})).unwrap()["settings"].clone();
    s["readText"] = json!(false);
    l.app.call("save_settings", s).unwrap();
    l.app.index_all();
    assert!(l.find("quokka").is_empty());
    assert_eq!(l.find("a"), [id], "names can still be searched");
    assert!(on_disk(&l.root, "quokka").is_empty(), "{:?}", on_disk(&l.root, "quokka"));
}

/// Version 0.1.0 left these behind.
#[test]
fn opening_clears_leftovers_of_an_older_version() {
    let l = Lib::new();
    png(&l.shot("a.png"), 40, 30, 1);
    png(&l.shot("b.png"), 40, 30, 2);
    l.sync();
    let (a, b) = (l.find("name:a")[0], l.find("name:b")[0]);
    l.app.call("trash", json!({"ids":[a]})).unwrap();
    write_text(&l.root, a, "quokka");
    let stray = l.app.thumb_path(5001);
    std::fs::create_dir_all(stray.parent().unwrap()).unwrap();
    for p in [&stray, &l.app.thumb_path(a)] { std::fs::copy(l.app.thumb_path(b), p).unwrap(); }
    let root = l.root.clone();
    let Lib { app, _d, .. } = l;
    drop(app);
    let (app, _) = open(&root);
    assert!(!stray.exists() && !app.thumb_path(a).exists());
    assert!(app.thumb_path(b).exists());
    assert_eq!(app.call("text", json!({"id":a})).unwrap(), json!(""));
}
