# Security and privacy

What Selects can see, what it keeps, and how sure we are. Written from the source on `main`. Where the published version 0.1.0 differs, it says so. The short version for users is [PRIVACY.md](PRIVACY.md).

## In short

- **Selects sends nothing anywhere.** There is no account, server, analytics, crash report or update check.
- **It isn’t sealed off from the world.** It copies screenshots to the clipboard, which other apps can read, and links open in your browser.
- **It stores the text it finds in your screenshots**, unencrypted, until you delete the screenshot or turn reading off.
- **It isn’t sandboxed.** Like most Mac apps from outside the App Store, it runs with your own access to your files.

## Does anything leave the Mac?

**Not through Selects, as far as the source shows.** What that rests on:

| Checked | Result |
| --- | --- |
| Network calls in `src/`, `crates/core/src/`, `src-tauri/src/` | None. The two `fetch` calls in `bridge.ts` talk to the local development server and only run outside the app. |
| Libraries compiled into the Mac app | No HTTP client and no TLS library. `tokio` is included, and is used for work inside the app and for a local socket. |
| What the page may connect to | The content security policy allows only the app itself. Images, fonts and scripts come from inside it. |
| Text recognition | Apple’s Vision framework, which works on the device |

**Not checked:** the traffic of the running app has not been recorded on a Mac. Anyone can do so with a tool such as Little Snitch or `nettop`.

**What can still carry things out:**

| Way | Detail | How to stop it |
| --- | --- | --- |
| The clipboard | Each new screenshot replaces its contents. Any running app can read it, clipboard managers keep it, and **Universal Clipboard can pass it to your other Apple devices**. | Settings, General, Copy new screenshots |
| Synced folders | If your screenshots or library are in iCloud Drive, Dropbox or similar, that service uploads them. With “Desktop & Documents Folders” on, iCloud includes the Desktop. | Save somewhere else |
| Backups | Time Machine includes the library | Exclude it |
| Links | Check for Updates, Source code and Report a problem open GitHub in your browser. Nothing about you is added to the address. | Don’t click them |
| The app you paste into | Out of Selects’ hands | |

The website is separate. It’s hosted by Vercel, which sees visitors’ addresses as any host does.

## What Selects reads

| What | Why | When |
| --- | --- | --- |
| Images in watched folders | Thumbnails, search, finding duplicates | When found or changed |
| Names, sizes and dates in those folders | Noticing changes | At least once a minute while running |
| Extended attributes on those images | Whether it’s a screenshot, and where on the screen | When found, and for Repeat Last Area |
| Images you drop on the window | Adding them | When dropped |
| The screen | Capturing | Only when you ask |
| The name of the app in front | Shown with captures, and searchable | When you capture with Selects |
| Two macOS screenshot settings | Where screenshots go, and the corner preview | Often, while in use |

It never reads the clipboard, your typing, window titles, browser history or location. Shortcuts are registered with macOS, which reports only those exact combinations.

## What Selects keeps

In `~/Library/Application Support/app.selects.mac/`:

| File | Holds |
| --- | --- |
| `library.db` | For each screenshot: path, name, dates, size, app, tags, favorite, limits, a SHA-256 hash, a visual fingerprint, and **all recognized text**. Also folders, collections and settings. |
| `library.backup` | A copy of the same, up to a day old at the last launch |
| `library.damaged-…` | A damaged library, if there ever was one. Kept until you remove it. |

In `~/Library/Caches/app.selects.mac/`: a thumbnail of each image, up to 720 pixels, **large enough to read much of the text in it**.

Elsewhere: captures in progress in the system’s temporary folder, `~/Library/LaunchAgents/Selects.plist` if you chose Open at login, and a few layout choices in the web view’s storage.

**None of it is encrypted by Selects.** FileVault protects it while the Mac is off or locked at startup. Any program running as you can read it once you’re logged in. Your screenshots are in the same position, but the library puts what they say in one searchable file.

### What stays after you delete something

| You do | What goes | What stays |
| --- | --- | --- |
| Move a screenshot to the Trash, or delete its file | Its preview and recognized text, at once | The file, until you empty the Trash. Its name, tags and other details for 30 days, in case it comes back. |
| Empty the Trash | The file | As above |
| Stop watching a folder | Entries, tags, text and previews, at once | The files |
| Turn off Read text in screenshots | All recognized text, in the backup too | Previews, which can be readable themselves |
| Delete the app | The app | All of the above, and the changed macOS preview setting if you used it |

**The backup lags behind.** `library.backup` is only renewed at launch, when it’s more than a day old. Until then it can hold the text and details of something you deleted. A library that was set aside as damaged keeps what it had.

**Inside the database file**, deleted content is overwritten, not just marked as free. Copies that macOS makes, such as Time Machine and disk snapshots, are beyond Selects’ reach.

**Version 0.1.0 kept more:** previews stayed indefinitely, text stayed for 30 days, and turning off reading left existing text in place. The next version clears these at its first launch. Until then, Rebuild in Settings, General clears the previews.

To clear everything, follow [Removing](INSTALL.md#removing).

## Permissions

| Permission | What it makes possible | What Selects does with it |
| --- | --- | --- |
| Screen & System Audio Recording | Seeing everything on your screen, at any time | Runs Apple’s `screencapture` when you ask. No recording in the background, and no audio. |
| Accessibility, optional | Controlling other apps and seeing what’s in them | Sends one ⌘V when you use Paste next |
| Folders | Reading and changing files in them | Reads images. Renames, moves and trashes only what you choose, or what a time limit you set says. |

macOS can’t grant these in smaller pieces. Allowing Accessibility trusts Selects with much more than it uses; leave it off if you don’t use the Paste Stack. How macOS handles them is in [MACOS_DISTRIBUTION.md](MACOS_DISTRIBUTION.md#permissions-and-privacy).

Programs started by Selects, all part of macOS: `screencapture`, `sips`, `defaults`, `open`. They’re called by full path, with arguments passed separately, so a strange file name can’t become a command.

## How your files are protected

- Nothing is overwritten: `ops::move_file` refuses, and `free_name` finds another name.
- Deleting means the Trash, always.
- Moving between disks removes the original only after the copy has the right length.
- A folder that can’t be read is never treated as empty.
- A damaged library is put aside, not erased.

In version 0.1.0, [Sweep can trash look-alikes it didn’t show you](IMPLEMENTATION_AUDIT.md#defects-found). They go to the Trash, so they can be put back. This is fixed for the next version.

## Inside the app

| Measure | Where |
| --- | --- |
| Content security policy: scripts only from the app, connections only to the app | `tauri.conf.json` |
| A short list of window functions the page may use | `capabilities/main.json` |
| Images are requested by number, never by path | `serve` in `main.rs` |
| Links come from a fixed list | `open_link` in `main.rs` |
| Search text is always passed as a parameter | `query.rs` |
| Very large images are refused, to protect memory | `MAX_PIXELS` in `images.rs` |
| Hardened runtime | Confirmed in the published app |

## Risks we know about

| Risk | How likely, how bad | What would help |
| --- | --- | --- |
| Someone with access to your account reads the library and learns what’s in years of screenshots | Needs access already; serious | Encryption, or excluding sensitive folders. Today: don’t watch folders with secrets in them. |
| The backup holds text of something deleted since it was made | Likely for a day or more; matters for sensitive ones | Renewing the backup while running |
| A password or private picture on the clipboard is picked up by another app | Depends on what you run | Turn off automatic copying |
| A malicious image file exploits a decoder | Unlikely. Decoding is mostly in Rust, which prevents the common kind of flaw. Apple’s code handles HEIC and text. | Keep dependencies current. Nothing checks this automatically yet. |
| A flaw lets foreign code run in the page | Unlikely; it could then move files through `move`, `import` and `add_folder` | Have Rust open the folder dialog and keep the path |
| A fake or altered download | Possible, since the signature names no one | Notarization. Today: download only from the release page and compare the checksum. |
| Another program imitates the local socket used to keep one copy running, in `/tmp` | Very unlikely; it could stop Selects from starting, but gets no data beyond the launch arguments and folder | Accept |

## Reporting a problem

There’s no private address for security reports yet, and `SECURITY.md` is missing. Until then, open an [issue](https://github.com/mariamkhalid01/selects/issues) that says you’ve found a security problem, **without the details**, and ask how to send them. Turning on private vulnerability reporting in the repository’s settings would solve this.

Don’t attach screenshots, or your `library.db`.
