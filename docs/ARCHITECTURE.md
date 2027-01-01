# Architecture

How Selects is built, and why. Everything here describes version 0.1.1 as it is in this repository. Known weaknesses are in [IMPLEMENTATION_AUDIT.md](IMPLEMENTATION_AUDIT.md), and plans are in [ROADMAP.md](ROADMAP.md).

- [The short version](#the-short-version)
- [Technology](#technology)
- [Directory map](#directory-map)
- [Startup and shutdown](#startup-and-shutdown)
- [How the parts talk to each other](#how-the-parts-talk-to-each-other)
- [What happens to a screenshot](#what-happens-to-a-screenshot)
- [Files on disk](#files-on-disk)
- [The database](#the-database)
- [Search](#search)
- [Interface state](#interface-state)
- [Windows](#windows)
- [macOS integration](#macos-integration)
- [Threads and locks](#threads-and-locks)
- [Errors](#errors)
- [Security boundaries](#security-boundaries)
- [Decisions and their cost](#decisions-and-their-cost)

## The short version

Selects is one process with two halves. A **Rust engine** (`crates/core`) owns the library: it scans folders, keeps the database, makes thumbnails, runs searches and performs undo. A **React interface** (`src`) draws it. Between them, a thin **Mac layer** (`src-tauri`) provides windows, menus, shortcuts, capture and the native APIs.

Three rules shape most of the code:

1. **The files are the truth.** Screenshots stay ordinary files in ordinary folders. The database only holds what Selects knows *about* them, and can be rebuilt from the folders, apart from tags, collections and similar choices.
2. **The engine knows nothing about macOS.** It reaches the system through one trait, `Platform`. That's what makes it possible to test the real engine on Linux.
3. **There is one way in.** Every request from the interface is `{cmd, args}` sent to one function.

```mermaid
flowchart TB
  subgraph process["Selects.app, one process"]
    subgraph web["Interface: React in WKWebView, src/"]
      windows["Windows<br/>main, settings, capture panel, pins"]
      store["State<br/>state/store.ts, state/actions.ts"]
      bridge["lib/bridge.ts"]
      windows --> store --> bridge
    end
    subgraph mac["Mac layer: src-tauri/src/"]
      main["main.rs<br/>call, dispatch, serve"]
      capture["capture.rs"]
      menus["menu.rs, shortcuts.rs, windows.rs"]
      native["native.rs<br/>implements Platform"]
    end
    subgraph core["Engine: crates/core/src/"]
      app["App::call in commands.rs"]
      workers["Background threads<br/>indexer.rs, watch.rs and scan.rs"]
      ops["ops.rs, images.rs, query.rs, undo.rs"]
    end
  end
  bridge -- "call(cmd, args)" --> main
  main --> app
  main --> capture
  menus --> capture
  capture --> app
  app --> ops
  app -- "Platform trait" --> native
  workers -- "Platform trait" --> native
  app -. "library events" .-> bridge
  workers -. "library events" .-> bridge
  ops --> db[("SQLite<br/>library.db")]
  workers --> db
  workers --> thumbs[("Thumbnail cache")]
  workers --> files[("Your folders")]
  ops --> files
  native --> macos["macOS frameworks and tools"]
  capture --> macos
```

## Technology

| Part | Choice | Why |
| --- | --- | --- |
| App shell | Tauri 2 | A small app that uses the web view already in macOS instead of shipping a browser. The published Apple silicon DMG is a few megabytes. |
| Engine | Rust, edition 2021 workspace | Hashing, decoding and scanning thousands of images needs real threads and predictable memory. |
| Interface | React 19, TypeScript in strict mode, Vite | Familiar to contributors. No component library and no state library: the needs are small, and both would make a native look harder. |
| Database | SQLite through `rusqlite`, compiled in | One file, transactions, and full-text search built in. Compiling it in means the same version everywhere, with the FTS5 trigram tokenizer guaranteed. |
| Images | The `image` crate, with `/usr/bin/sips` for HEIC | Decodes common formats in-process. HEIC has no free decoder in that crate, and macOS ships one. |
| File watching | `notify`, which uses FSEvents on macOS | Changes arrive without polling. |
| Text recognition | Apple’s Vision framework through `objc2-vision` | Accurate, on the device, free, and nothing to download. |
| Native calls | `objc2` crates and a few C declarations | Direct calls, with no Swift or Objective-C build step. |
| Interface tests | Playwright against `crates/devserver` | Tests use the real engine, not mocks. |

Exact versions are in `package-lock.json` and `Cargo.lock`.

## Directory map

| Path | Responsibility |
| --- | --- |
| **`crates/core/`** | **The engine, `selects-core`** |
| `src/lib.rs` | The `App` struct, the `Event` enum, opening a library, housekeeping |
| `src/commands.rs` | `App::call` and nearly every operation: queries, flags, rename, trash, import, capture filing, Sweep groups, Paste Stack |
| `src/db.rs` | Schema, opening, damage detection, backup, `reindex` |
| `src/scan.rs` | Walking folders, deciding what counts as a screenshot, recognizing moved files |
| `src/watch.rs` | The watcher thread |
| `src/indexer.rs` | The thumbnail and text recognition thread |
| `src/images.rs` | Decoding, thumbnails, SHA-256, visual fingerprints |
| `src/query.rs` | The search language, compiled to SQL |
| `src/ops.rs` | Renaming and moving files without overwriting |
| `src/forget.rs` | Removing previews and text of deleted screenshots |
| `src/undo.rs` | The undo list, plus tagging and collecting, which undo needs to reverse |
| `src/settings.rs` | The `Settings` struct and default shortcuts |
| `src/platform.rs` | The `Platform` trait, and `GenericPlatform` for tests |
| `src/error.rs` | Six kinds of error with messages fit to show |
| `tests/library.rs` | Integration tests on temporary folders |
| **`src-tauri/`** | **The Mac app, `selects`** |
| `src/main.rs` | Startup, the `call` command, the `shot://` image protocol, expiry timer |
| `src/capture.rs` | Runs `screencapture` and files the result; Paste next |
| `src/native.rs` | `Platform` for macOS, permissions, keystroke, macOS settings |
| `src/shortcuts.rs` | System-wide shortcuts |
| `src/menu.rs` | Menu bar menus and the status item |
| `src/windows.rs` | Creating and placing windows |
| `tauri.conf.json`, `Info.plist` | Packaging, signing identity, content security policy, permission texts |
| `capabilities/main.json` | Which Tauri functions the web views may call |
| `icons/`, `dmg/`, `fixtures/` | App icons, DMG background, one test image |
| **`src/`** | **The interface** |
| `main.tsx` | Picks the window from the address: `#/settings`, `#/hud`, `#/pin/<id>`, otherwise the library |
| `windows/` | `Main`, `Settings`, `Hud` (the capture panel), `Pin`, `Welcome` |
| `components/` | `Library` (grid and list), `Sidebar`, `Toolbar` with search, `Inspector`, `Viewer`, `Sweep`, `StackBar`, `Dialogs`, `Thumb`, `icons`, `Mark` |
| `state/store.ts` | All shared state, row loading, event handling |
| `state/actions.ts` | Everything a person can do, and the context menu |
| `lib/bridge.ts` | The only file that knows whether it runs in the app or in a browser |
| `lib/keyboard.ts`, `lib/drag.ts`, `lib/contextMenu.ts` | Shortcuts inside the window, dragging, menus |
| `lib/rules.ts`, `lib/format.ts`, `lib/types.ts` | Smart collection rules, text formatting, shared types |
| `styles/` | `tokens.css` for colors and controls, `app.css` for layout |
| **Around the app** | |
| `crates/devserver/` | The engine behind `http://127.0.0.1:1421`, for development and tests. Never shipped. |
| `e2e/` | Interface tests. `app.ts` starts one engine per test. |
| `demo/` | A disposable library with sample screenshots |
| `scripts/` | Checks that launch and photograph a built app on a Mac |
| `brand/` | Draws the icons and the DMG background |
| `site/public/`, `vercel.json` | The website, plain files with no build step |
| `.github/workflows/` | `ci.yml` checks, `release.yml` builds and publishes DMGs, `photos.yml` photographs the app |

## Startup and shutdown

```mermaid
sequenceDiagram
  participant macOS
  participant Main as main.rs
  participant Lib as Engine, App open
  participant Web as Interface
  macOS->>Main: launch
  Main->>Main: single-instance plugin, a second copy hands over and exits
  Main->>Main: login item, dialog, drag and shortcut plugins, shot protocol
  Main->>Lib: App::open(data, cache, platform, listener)
  Lib->>Lib: db::open, check, create or restore
  Lib->>Lib: load settings, then housekeeping
  Main->>Main: appearance, menu::install
  Main->>Web: windows::create_main, hidden when started with --hidden
  Main->>Main: shortcuts::apply
  Main->>Lib: start_indexer and start_watching
  Main->>Main: expiry thread, expire_due every 60 s
  Web->>Main: bootstrap, query, system, stack, pending
  Main-->>Web: settings, folders, counts, ids
  alt not onboarded
    Web->>Web: Welcome
  else
    Web->>Web: Main
  end
  Lib-->>Web: changed, thumbs and text events as work finishes
```

- **Housekeeping** runs once per launch. It forgets entries whose file has been missing or in the Trash for 30 days, clears previews and text that should be gone, asks for new thumbnails if the cache folder was emptied, and writes a backup if the last one is over a day old. Because it only runs at launch, an app left running for weeks makes no new backup in that time.
- **Closing the main window hides it.** Selects stays in the menu bar for the next capture. Clicking the Dock icon brings the window back. With **Menu bar only** on, the window is removed instead and the Dock icon goes too (`leave_dock_when_closed` in `windows.rs`). After a hidden start, the library window isn’t made until someone opens it. Quit ends the process.
- **On exit**, `App::stop` tells the indexer to finish. Unfinished work is marked in the database, so it continues next time.
- **`SELECTS_HOME`** replaces both the data and cache folders. Scripts use it to stay away from a real library.

## How the parts talk to each other

```mermaid
flowchart LR
  subgraph ui["Interface"]
    act["actions.ts"]
    st["store.ts"]
    img["img tags"]
  end
  subgraph rs["Rust"]
    ipc["main.rs: call"]
    disp["dispatch"]
    core["App::call"]
    serve["serve"]
    listener["event listener"]
  end
  act -- "1. cmd and args" --> ipc --> disp
  disp -- "needs macOS" --> nat["capture, windows, native"]
  disp -- "everything else" --> core
  core -- "2. result or error" --> act
  core -- "3. Event" --> listener
  listener -- "library event" --> st
  listener -- "Captured" --> hud["capture panel"]
  st -- "4. bootstrap, query, rows" --> ipc
  img -- "shot://localhost/thumb/id" --> serve
  serve --> cache[("thumbnails")]
  serve --> orig[("original files")]
```

**Requests.** `call()` in `bridge.ts` invokes the single Tauri command `call` in `main.rs`. That moves the work off the main thread and hands it to `dispatch`, which handles commands that need macOS and passes the rest to `App::call`. In a browser the same `{cmd, args}` goes by HTTP to the development server, which calls the same `App::call`.

**Events.** The engine reports what changed, not the new data: `changed`, `thumbs`, `text`, `settings`, `stack`, `notice`, `captured`. The interface then asks for what it needs. This costs an extra request, and means there is never a second copy of the truth to keep in step.

**Images.** The web view can’t read files directly. It asks for `shot://localhost/thumb/<id>` or `/full/<id>`, and `serve` in `main.rs` looks the id up. The page never supplies a path. Addresses include the file’s modification time, so pictures can be cached forever without going stale.

## What happens to a screenshot

There are two ways in: a capture made with Selects, and a file that appears in a watched folder, which is how Apple’s ⇧⌘4 arrives.

```mermaid
flowchart TD
  s["Shortcut, menu or toolbar"] --> run["capture::run"]
  run --> perm{"Screen recording<br/>allowed?"}
  perm -- no --> ask["macOS asks; Selects explains<br/>what to turn on"]
  perm -- yes --> sc["/usr/sbin/screencapture<br/>to a temporary file"]
  sc -- "text mode" --> ocrnow["Recognize text, delete the image,<br/>copy the text"]
  sc -- "picture" --> fin["App::finish_capture"]
  fin --> mv["Move to the save folder<br/>Screenshot date at time.png"]
  mv --> clip["Copy to the clipboard<br/>if Copy new screenshots is on"]
  clip --> ins["Insert, state inbox"]
  ins --> stack["Add to the Paste Stack if it’s on"]
  stack --> panel["Captured event: capture panel"]

  f["A file appears in a watched folder"] --> w["watch.rs waits for quiet,<br/>then scan_all"]
  w --> known{"Known?"}
  known -- "same path" --> upd["Update if size or date changed"]
  known -- "moved or renamed" --> rel["relink by size and SHA-256"]
  known -- new --> is{"Folder takes only<br/>screenshots?"}
  is -- "yes, and it isn’t one" --> skip["Ignored"]
  is -- "no, or it is one" --> ins2["Insert, state inbox"]
  ins2 --> arr{"Created in the<br/>last 30 seconds?"}
  arr -- yes --> arrived["App::arrived: copy, Paste Stack, panel"]

  ins --> idx
  ins2 --> idx["indexer.rs"]
  arr -- no --> idx
  idx --> th["Thumbnail 720 px, size,<br/>SHA-256, fingerprint"]
  th --> txt["Text recognition,<br/>one image at a time"]
  txt --> fts["reindex: searchable"]
```

Details that matter when changing this:

- **The clipboard comes before the database** in `finish_capture`, because pasting is what people are waiting for.
- **A file counts as a screenshot** if macOS marked it (`kMDItemIsScreenCapture` in its extended attributes) or its name starts like one in any of about thirty spellings (`NAME_STARTS` in `scan.rs`).
- **The watcher waits** until 150 ms pass without another change, two seconds at most, so a file isn’t read half-written. It also rescans every 60 seconds to notice reconnected disks.
- **Only the newest file of a burst is copied.** All of them join the Paste Stack.
- **Thumbnails** use up to half the processor cores, four at most. An image that fails three times is marked `failed`. If the file changes while it is being read, the result is thrown away.
- **Fingerprints** are 256-bit difference hashes. Sweep treats two shots as look-alikes when at most 18 bits differ, their shapes match within about 5%, and they were taken within 15 minutes. A group stops at nine (`ALIKE_MOST`), because keeping one trashes the rest and all of them must be visible.

## Files on disk

| What | Where |
| --- | --- |
| Screenshots | Wherever you keep them. New captures go to the macOS screenshot folder unless you choose another. |
| Library | `~/Library/Application Support/app.selects.mac/library.db`, with `-wal` and `-shm` files beside it while running |
| Backup | `library.backup` in the same folder |
| A damaged library that was set aside | `library.damaged-<time>` in the same folder |
| Thumbnails | `~/Library/Caches/app.selects.mac/thumbnails/<id ÷ 1000>/<id>.img` |
| Captures in progress | `$TMPDIR/selects-<process id>/` |
| Login item, if turned on | `~/Library/LaunchAgents/Selects.plist` |
| Layout choices: sort, grid or list, open panels | The web view’s own local storage |

**Safety rules**, all in `ops.rs`: a move refuses to replace an existing file, a name that is taken gets a number, and moving to another disk copies, checks the length, and only then removes the original. Deleting a screenshot always means the Trash. The only images Selects deletes outright are its own temporary files and thumbnails.

Paths are stored with links resolved (`ops::real_path`), so a folder reached through a link isn’t treated as a second folder.

**Missing is not deleted.** If a folder can’t be read, its shots stay and the folder is marked `denied` or `unavailable`. If one file is gone, its entry is hidden and kept for 30 days. If it reappears, even elsewhere in a watched folder, its tags return.

**Deleted means unreadable.** When a file goes to the Trash or is missing, `forget_gone` removes its thumbnail and recognized text at once. Its name, tags and hash stay for the 30 days, so that it can come back. The preview and text are then made again. `secure_delete` makes SQLite overwrite what it deletes.

## The database

One SQLite file in write-ahead mode. The schema is the `SCHEMA` constant in `db.rs`.

```mermaid
erDiagram
  folders ||--o{ shots : contains
  shots ||--o{ shot_tags : has
  tags ||--o{ shot_tags : names
  shots ||--o{ collection_items : "is in"
  collections ||--o{ collection_items : groups
  shots ||--|| search : "indexed as"
  shots {
    int id
    text path
    text state "inbox, kept or trashed"
    int favorite
    int expires
    int missing_since
    text hash "SHA-256"
    blob fingerprint
    text thumb "pending, ready or failed"
    text ocr "pending, done or failed"
    text text "recognized text"
  }
  folders {
    text path
    int recursive
    int only_shots
    text status
  }
  collections {
    text name
    text query "empty for hand-picked"
  }
  search {
    text name
    text text
    text app
    text tags
  }
```

`meta` holds the settings as JSON, and a message to show after a recovery.

**Damage.** `db::open` runs a quick check. A damaged file is renamed, never deleted. The backup is restored if it’s good; otherwise a new library is created and the folders are scanned again. The person is told which happened. A locked file is reported as it is, not treated as damaged. A library from a newer version is refused, so an older app can’t spoil it.

**Versions.** `user_version` is 1. There are no migrations yet because there has only been one schema. The first change to it must add them: see [DEVELOPMENT.md](DEVELOPMENT.md#changing-the-database).

## Search

`query.rs` turns what you type into SQL conditions with bound parameters. Nothing typed is ever pasted into SQL.

| You type | It becomes |
| --- | --- |
| A word of three letters or more | A lookup in the FTS5 trigram index over names, text, apps and tags. Trigrams match in the middle of words and in languages without spaces. |
| A shorter word | A scan of names, apps and tags. Recognized text is not searched, because scanning all of it would be slow. |
| `field:value`, `size>5mb`, `1920x1080` | A condition on a column |
| `-field:value` | The same condition, negated. Only filters can be negated, so `-5` is still a search for “-5”. |
| A filter with a value that makes no sense | Nothing, and the term is listed in `problems`, which the search field shows |

Smart collections store the same text, so there is one language to maintain. `rules.ts` converts it to and from the rows in the editor.

A query returns only ids and date groups. The interface loads rows as they scroll into view. The test `large_libraries_stay_fast` covers 20,000 entries.

The index is updated by `db::reindex` whenever a name, tag, app or text changes. Code that changes one of those and doesn’t call it leaves search out of date.

## Interface state

`store.ts` holds one immutable `State` object, with `get`, `set` and a `useStore` hook built on React’s `useSyncExternalStore`. Rows live in a separate map with a listener per row, so one new thumbnail redraws one cell, not the grid.

- **Rows are fetched in batches** of up to 300, only for what is on screen.
- **Late answers are dropped.** Each `refresh` takes a number, and results from an older one are ignored. Typing quickly can’t show old results.
- **The grid is virtual.** `build` in `Library.tsx` works out the position of every line, and only lines near the visible part are drawn.
- **Nothing is assumed.** Actions call the engine and wait for the event instead of guessing the result.
- **Each window has its own store.** Windows share nothing but the engine.

## Windows

| Window | Made by | Notes |
| --- | --- | --- |
| Library | `create_main` | Transparent, with the macOS sidebar material behind it. Opens at 1180 × 760 or smaller if the display is. |
| Settings | `settings` | Fixed size |
| Capture panel | `hud` | Floats at the bottom right of the display with the pointer, and never takes focus |
| Pin | `pin` | One per screenshot, always on top, on every Space, with a fixed aspect ratio |

## macOS integration

| What | How | Where |
| --- | --- | --- |
| Taking screenshots | `/usr/sbin/screencapture` | `capture.rs` |
| Permission to capture | `CGPreflightScreenCaptureAccess`, `CGRequestScreenCaptureAccess` | `native.rs` |
| Pressing ⌘V | `AXIsProcessTrusted`, `CGEventPost` | `native.rs` |
| Text recognition | Vision, `VNRecognizeTextRequest` | `native.rs` |
| Clipboard, write only | `NSPasteboard` | `native.rs` |
| Trash | `NSFileManager.trashItemAtURL` | `native.rs` |
| Show in Finder, current app | `NSWorkspace` | `native.rs` |
| Is it a screenshot, and where was it taken | Extended attributes `com.apple.metadata:kMDItemIsScreenCapture`, `…ScreenCaptureType`, `…ScreenCaptureGlobalRect` | `native.rs` |
| Where macOS saves screenshots, and its corner preview | `/usr/bin/defaults` on `com.apple.screencapture` | `native.rs` |
| HEIC previews | `/usr/bin/sips` | `native.rs` |
| Opening files and links | `/usr/bin/open` | `native.rs` |
| Folder changes | FSEvents, through `notify` | `watch.rs` |
| System-wide shortcuts | `tauri-plugin-global-shortcut` | `shortcuts.rs` |
| Login item | `tauri-plugin-autostart`, a LaunchAgent | `main.rs` |
| Dragging files out | `tauri-plugin-drag` | `lib/drag.ts` |

Two of these rest on things Apple doesn’t document as an interface: the two capture-position attributes, and the `show-thumbnail` setting. Both could change in any macOS release. Repeat Last Area and Instant ⇧⌘4 would stop working; nothing else would.

## Threads and locks

| Thread | Work |
| --- | --- |
| Main | Windows, menus, events from macOS |
| Blocking pool | One task per request from the interface, and per image served |
| `indexer` | Thumbnails on short-lived worker threads, then text |
| `watcher` | Scanning |
| Expiry | `expire_due` once a minute |
| One per shortcut press | Capture or paste, so a shortcut never blocks the app |

There is a single database connection behind a mutex. That’s simple and has been fast enough, and it means a long query delays everything else. `scan_lock` is held by anything that moves files, so a scan can’t see a file halfway through a rename and treat it as new. Always take `scan_lock` before the database, as existing code does; the other way round can deadlock.

## Errors

Every failure is one of six kinds (`not_found`, `permission`, `conflict`, `invalid`, `unsupported`, `internal`), each with a sentence written for the person using the app. Rust returns `Result`, `Failure` carries kind and message to the interface, and `fail` in `store.ts` shows the message. Shortcut failures also appear in the capture panel, since the window may be hidden.

- If the library can’t be opened for a reason other than damage, `App::open` fails and **the app doesn’t start**. Nothing explains why outside the system log. The “couldn’t open its library” screen in `Main.tsx` only covers a failed first request.
- A few background results are ignored on purpose or by omission (`let _ =`), such as a failed expiry pass. They are tried again later but never reported.
- There is no log file.

## Security boundaries

- **The page is treated as less trusted than Rust.** The content security policy allows scripts only from the app and connections only to the app itself. Capabilities list the few window functions it may use. Links come from a fixed list in `dispatch`.
- **But the page can name paths** for three commands: `add_folder`, `move` and `import`. Code running in the page could use them on any file the person can access. Nothing loads outside code, so this is a second line of defense that is missing, not an open door.
- **The app isn’t sandboxed.** It can reach whatever you can, apart from what macOS protects.

The full picture is in [SECURITY_AND_PRIVACY.md](SECURITY_AND_PRIVACY.md).

## Decisions and their cost

| Decision | What it gives | What it costs |
| --- | --- | --- |
| Use Apple’s `screencapture` | Selection that works as people expect, on every display, with little code | No scrolling capture, no custom overlay, no frozen screen. Depends on a command line tool and its options. |
| Leave files where they are | Nothing to import, nothing locked in | The library has to cope with files moving, disappearing and being renamed by other apps |
| Web interface | Fast to build, testable in any browser | Some things are imitated, not native. Each window is a web view and uses memory accordingly. |
| One generic `call` command | One place to look, same path in tests and app | TypeScript types are written by hand in `types.ts` and can drift from Rust. The compiler won’t notice. |
| Undo in memory | Simple, and can’t go stale on disk | Quitting loses it. The Trash still has the files. |
| Transparent window, `macOSPrivateApi` | The real sidebar material | Rules out the Mac App Store as the app stands |
| No sandbox | Any folder, `screencapture`, ⌘V for you | More to trust, and also rules out the App Store |
| No update check | No network code at all | People don’t find out about fixes unless they look |
