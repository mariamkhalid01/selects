# How Selects is put together

```
src/                React and TypeScript interface
src-tauri/          The Mac app: windows, menus, shortcuts, capture, native APIs
crates/core/        The engine: library, search, thumbnails, undo. No interface, no macOS code
crates/devserver/   The same engine behind a local port, for development and tests
site/public/        The website, plain files with no build step
brand/              Scripts that draw the icon
```

**One entry point.** The interface sends `{cmd, args}` to `App::call` in `crates/core/src/commands.rs`. In the app that travels over Tauri; in a browser, over the development server. Both run the same code, so the browser tests exercise the real engine. Commands that need macOS live in `src-tauri/src/main.rs`.

**The files are the truth.** SQLite holds what Selects knows about them. Folders are watched and rescanned, and a moved or renamed file is recognized by its content, so its tags follow it. Moving never overwrites. Deleting always means the Trash.

**The operating system is a trait.** `Platform` in `crates/core/src/platform.rs` covers the Trash, clipboard and text recognition. `src-tauri/src/native.rs` implements it for macOS. Tests use a plain filesystem version.

**Large libraries.** A query returns only ids. Rows are loaded as they scroll into view, and the grid draws only what’s on screen. Search uses SQLite’s full-text index. A test checks that queries stay fast with 20,000 screenshots.

**Damage.** The database is backed up daily. If it can’t be opened, Selects sets it aside, restores the backup, rescans, and says so.

**Captures** use macOS’s own `screencapture`, so selection works as people expect.
