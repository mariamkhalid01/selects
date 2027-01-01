# Developing Selects

From an empty machine to a change that’s ready to publish. [ARCHITECTURE.md](ARCHITECTURE.md) explains how it works; [CONTRIBUTING.md](CONTRIBUTING.md) has the short list of rules for pull requests.

- [Setting up](#setting-up)
- [Running it](#running-it)
- [Building](#building)
- [Testing](#testing)
- [Debugging](#debugging)
- [Conventions](#conventions)
- [Adding a feature](#adding-a-feature)
- [Changing something that exists](#changing-something-that-exists)
- [Common problems](#common-problems)

## Setting up

| You need | For | Version used by the checks |
| --- | --- | --- |
| Node.js | The interface and the build | 22 |
| Rust, from [rustup.rs](https://rustup.rs) | The engine and the app | Stable. None is pinned. |
| Xcode command line tools | Building and running the Mac app | `xcode-select --install` |
| Chromium for Playwright | Interface tests, demo content, icons | Installed below |
| Tesseract, optional | Text recognition when running without a Mac | Any |

You need a Mac only for the app itself. The engine and the interface can be developed and tested on Linux. Windows hasn’t been tried.

```bash
git clone https://github.com/mariamkhalid01/selects.git
```

```bash
cd selects && npm ci
```

```bash
npx playwright install chromium
```

`npm ci` installs exactly what `package-lock.json` says. Use `npm install` only when changing dependencies. Rust dependencies are fetched by the first build, which takes a few minutes.

## Running it

### In a browser, on any system

```bash
demo/run.sh start
```

Open http://localhost:1420. This builds the development server, starts it with a **temporary library**, starts Vite, and adds sample screenshots. Changes to `src/` show at once. Changes to Rust need a stop and start.

```bash
demo/run.sh stop
```

Everything but macOS works for real here: search, tags, Sweep, renaming, Trash (a folder), undo. Capture, pins, dragging to other apps, and permissions answer “This needs the Mac app.”

To keep a library between runs, start the two parts yourself. Both folders are created as needed:

```bash
cargo run -p selects-devserver -- /tmp/selects-home /tmp/selects-shots
```

```bash
npm run dev
```

### The Mac app

```bash
npx tauri dev
```

**This opens your real library**, because it has the same identifier as the installed app. It also hands over to an installed copy that is already running and exits, so quit that first, even when using a separate library:

```bash
SELECTS_HOME=/tmp/selects-dev npx tauri dev
```

macOS treats a development build as a different app. It will ask for permissions, and with `tauri dev` they may be given to your terminal instead.

## Building

| Command | Makes |
| --- | --- |
| `npm run build` | The interface, type-checked, in `dist/` |
| `npx tauri build` | `Selects.app` and a DMG. Mac only. |
| `npx tauri build --bundles app` | Just the app, faster |

Packaging, signing and publishing are in [MACOS_DISTRIBUTION.md](MACOS_DISTRIBUTION.md).

## Testing

| Command | Covers | Needs |
| --- | --- | --- |
| `npm run typecheck` | TypeScript in `src/` | |
| `cargo test -p selects-core` | 31 tests of the engine on real temporary folders, including damage, moved files, interrupted work and 20,000 entries | |
| `npm run test:e2e` | 16 tests of the interface with the real engine | Chromium |
| `cargo test -p selects` | 4 tests of the Trash, clipboard and text recognition. **Replaces your clipboard.** | A Mac |
| `scripts/mac-menubar.sh path/to/Selects.app` | Menu bar only: Dock icon, windows and capturing. Types keys and **replaces your clipboard.** | A Mac |
| `scripts/mac-restart.sh path/to/Selects.app` | Reset and restart, from Settings. **Forgets the screen recording permission for Selects.** | A Mac |
| `scripts/mac-smoke.sh path/to/Selects.app` | Launches a build, checks that a new file is found, previewed and read | A Mac |

`npm run test:e2e` builds the interface and the development server first, then gives each test its own server and library.

One engine test, or one interface test:

```bash
cargo test -p selects-core moved_and_renamed
```

```bash
npm run test:e2e -- -g "sweep"
```

GitHub runs all of these on every push to `main` and every pull request. The Mac job also launches the app and keeps its photographs as an artifact called `mac-screenshots`. `scripts/mac-photos.sh` goes further and is meant for a build machine only: it types keys and replaces the clipboard.

**What no test covers:** permission prompts, choosing an area by hand, repeating an area, dragging to other apps, pressing ⌘V elsewhere, several displays, and updating. Try the ones you touch by hand.

## Debugging

| Looking at | How |
| --- | --- |
| The interface in a browser | The usual developer tools. Each request is a `POST /api/call` with `{cmd, args}`. |
| The interface in the app | Selects replaces the right-click menu, and ⌥⌘I is its own inspector. Try Safari’s Develop menu with a development build, or work in the browser version, which is easier. |
| The engine | `eprintln!` or `dbg!`. Output appears in the terminal. There is no logging. |
| The engine, directly | See below |
| The database | `sqlite3 "$HOME/Library/Application Support/app.selects.mac/library.db"`. Quit Selects before changing anything. |
| A file’s capture information | `xattr -l file.png` and `mdls file.png` |
| Permissions | `tccutil reset All app.selects.mac` forgets them all |

With `demo/run.sh start` running, any command can be tried from a terminal:

```bash
curl -s http://127.0.0.1:1421 -d '{"cmd":"query","args":{"view":{"kind":"all"},"q":"tag:travel","sort":"newest"}}'
```

The development server adds three commands the app doesn’t have: `dev_capture`, `dev_clipboard` and `dev_expire`.

## Conventions

- **Rust returns `Result`** with a message a person can read. Say what happened and, if it helps, what to do. Keep `unwrap` for what can’t fail.
- **Nothing overwrites or permanently deletes a person’s file.** Use `ops::move_file`, `ops::free_name` and `Platform::trash`, never `std::fs` directly.
- **Take `scan_lock` before moving files**, and before the database.
- **The engine doesn’t know about macOS.** Anything from the system goes through `Platform`.
- **The interface doesn’t guess.** It asks the engine, and redraws when told.
- **Only `bridge.ts` and a few files that use `inApp` know where they run.**
- **No network requests**, and nothing that makes one.
- **No setting or button without something behind it.**
- **Words on screen** are plain sentences in sentence case. Menu items follow the Mac’s title case.
- **Comments say why**, not what.
- TypeScript is strict, including `noUncheckedIndexedAccess`. There’s no linter or formatter configured; follow the file you’re in.

## Adding a feature

Example: a note on a screenshot. Follow this order, and each step can be tested before the next.

1. **Storage.** Add a column, with a migration. See below.
2. **Engine.** Add a branch to `App::call` in `commands.rs` and a method for the work. If it changes the library, let it reach the end of `call`, which sends `Changed`. If it can be undone, add a variant to `Action` and its reverse in `undo.rs`, and call `remember`. If it should be searchable, include it in `db::reindex`.
3. **Engine test** in `crates/core/tests/library.rs`.
4. **Types.** Add the field to `Shot` in both `commands.rs` and `src/lib/types.ts`. Nothing checks that they match.
5. **Action** in `src/state/actions.ts`, through `attempt`, so failures are shown.
6. **Interface.** Put it where people look: inspector, context menu (`shotMenu`), and a shortcut in `keyboard.ts` if it’s used often. A menu item needs the same id in `menu.rs` and in `commands` in `keyboard.ts`.
7. **Interface test** in `e2e/`.
8. **Documents.** [FEATURES.md](FEATURES.md), and [SECURITY_AND_PRIVACY.md](SECURITY_AND_PRIVACY.md) if something new is stored, read or asked for.

**If it needs macOS**, either add a method to `Platform`, with a stand-in in `GenericPlatform`, when the engine needs it; or a branch in `dispatch` in `main.rs`, when only the interface does. Then give `crates/devserver/src/main.rs` an answer for it, and `native.rs` a stand-in in `mod other`.

**If it needs a new permission**, add the sentence to `Info.plist`, make it work without, and describe both in [MACOS_DISTRIBUTION.md](MACOS_DISTRIBUTION.md#what-selects-uses).

### Changing the database

There is one schema and no migrations. `try_open` only creates a new library when `user_version` is 0. **Editing `SCHEMA` alone breaks every existing library**, because it never runs again for them. The first change should:

1. Raise `SCHEMA_VERSION` to 2.
2. Leave `SCHEMA` creating the newest version.
3. Add a step for version 1 that changes it and sets `user_version`, in one transaction.
4. Make a backup before migrating.
5. Test with a version 1 file.

An older Selects refuses a newer library, so people can’t go back after updating. Mention it in the changelog.

## Changing something that exists

| To change | Look at |
| --- | --- |
| What counts as a screenshot | `NAME_STARTS` and `scan_folder` in `scan.rs` |
| A search filter | `filter` in `query.rs`; `rules.ts` for smart collections; `Search` in `Toolbar.tsx` for suggestions; the table in the README |
| How alike look-alikes are, and how many at once | `ALIKE_BITS`, `ALIKE_SECONDS` and `ALIKE_MOST` in `commands.rs`. Sweep must be able to show a whole group. |
| Thumbnail quality | `THUMB_EDGE` and `analyse` in `images.rs`, then Rebuild in Settings |
| Default shortcuts | `default_shortcuts` in `settings.rs`, and the README. People who have saved settings keep theirs. |
| Names of new captures | `finish_capture` in `commands.rs` |
| A setting | `Settings` in `settings.rs`, `types.ts`, `Settings.tsx`. New fields need a default. |
| The icon or DMG background | `brand/`, then `node brand/render.mjs` |
| The website | `site/public/`. Pushing to `main` publishes it. |
| README pictures | `demo/run.sh start && node demo/shoot.mjs && demo/run.sh stop` |

## Common problems

| Problem | Cause and fix |
| --- | --- |
| `Port 1420 is already in use` | An earlier Vite is running. `demo/run.sh stop`, or set `VITE_PORT`. The engine’s port is `PORT` for the server and `ENGINE_PORT` for Vite. |
| The page is blank or nothing loads in the browser | The development server isn’t running. See `.dev/engine.log`. |
| `npx tauri dev` exits at once | Another Selects is running. Quit it. |
| Playwright can’t find a browser | `npx playwright install chromium` |
| Searching for text in images finds nothing on Linux | Install Tesseract. `GenericPlatform` uses it in place of Vision. |
| `cargo build` fails on Linux about WebKit or GTK | You’re building the whole workspace. Use `-p selects-core` or `-p selects-devserver`. |
| The DMG window isn’t arranged | `CI` is `true`. Build with `CI=false`. |
| Captures fail in a new build, though the permission is on | The permission belongs to the previous build. Remove Selects from the list and allow it again. |
| Checks fail on “Version is the same everywhere” | `package.json` and `site/public/index.html` differ |
