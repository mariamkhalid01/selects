# Implementation audit

What was checked in version 0.1.0, how, and what wasn’t. Done on January 1, 2027, by reading all of the source, running the tests, inspecting the published files and reproducing suspected problems. No app code was changed during the audit itself.

*The working name “Snap” in early plans and “Selects” are the same app.*

- [Summary](#summary)
- [Defects found](#defects-found)
- [Verified](#verified)
- [Needs testing on a real Mac](#needs-testing-on-a-real-mac)
- [Assumptions nobody has confirmed](#assumptions-nobody-has-confirmed)
- [Technical debt](#technical-debt)
- [What stands in the way of distribution](#what-stands-in-the-way-of-distribution)
- [Recommended next steps](#recommended-next-steps)
- [Missing documents](#missing-documents)

## Summary

Every feature in [FEATURES.md](FEATURES.md) is implemented. There are no placeholders, dead buttons or invented data. The engine is well tested. The parts that only exist on a Mac are not: several have never been seen working by anyone who wrote it down.

Two things had to be fixed before inviting more people: Sweep could trash pictures it didn’t show, and deleted screenshots left readable traces. **Both were fixed on `main` the same day. The published version 0.1.0 still has them.**

## Defects found

“Reproduced” means it was made to happen with the real engine on a temporary library. “Read” means the source makes it clear but it wasn’t run.

| # | Problem | Weight | How we know | Where |
| --- | --- | --- | --- | --- |
| 1, fixed | **Sweep trashes look-alikes it doesn’t show.** With more than nine in a group, nine are drawn and the rest go to the Trash with them. They can be restored. | High | Reproduced: 12 alike, 9 shown, 11 trashed | `Sweep.tsx`, `group.slice(0, 9)` and `decide`. Now groups stop at nine and every one is drawn. |
| 2, fixed | **Thumbnails of deleted screenshots stay** until Rebuild is pressed | High, privacy | Reproduced, for the Trash and for a folder no longer watched | No code removed them. Now `forget.rs` does, and clears old ones at launch. |
| 3, fixed | **Recognized text stays** and can still be searched after reading is turned off | Medium, privacy | Reproduced | `save_settings` only affected new images. Now `forget_text` clears it, in the backup too. |
| 4 | **The app closes without explanation** if its library can’t be opened for a reason other than damage, for example one from a newer version | Medium | Read | `expect("start Selects")` in `main.rs` |
| 5 | **Copied text isn’t confirmed** when the library window is hidden, which is when that shortcut is used | Medium | Read | `capture.rs` emits `Notice`; `Hud.tsx` doesn’t listen for it |
| 6 | **The daily backup happens only at launch.** The 30-day clean-up too. | Medium | Read | `housekeeping` is called once, in `App::open` |
| 7 | **If copying a new capture fails**, the picture is filed but the library isn’t told to refresh, and its thumbnail waits up to five seconds | Low | Read | `copy?` before `kick` in `finish_capture` |
| 8 | **If a capture can’t be saved**, it stays in the temporary folder and only an error is shown. The picture isn’t copied either. | Medium | Read | `finish_capture` moves before it copies |
| 9 | **A search such as `size>500kb` can’t become a smart collection.** The editor adds “mb” to it. | Low | Reproduced | `toRules` and `toQuery` in `rules.ts` |
| 10 | **Choosing a second app with a space in its name finds nothing**, as both filters are kept | Low | Reproduced | `addFilter` in `actions.ts` doesn’t expect quotes |
| 11 | **Files in folders that aren’t watched** stay listed after they’re deleted elsewhere. Happens after Move to Folder, or with a save folder that isn’t watched. | Low | Read | `scan_folder` only checks its own folder |
| 12 | **⌘V may press another key** on layouts where V is elsewhere | Medium for those people | Read | Fixed key code 9 in `press_paste` |
| 13 | **Opening at login leaves a file behind** if the app is deleted first | Low | Read, in the plugin’s source | `~/Library/LaunchAgents/Selects.plist` |

## Verified

| What | How |
| --- | --- |
| Engine: finding files, moved files, missing files and disks, search, tags, collections, rename, move, Trash, undo, import, time limits, Paste Stack order, damage and backup, interrupted work, 20,000 entries | 31 tests, all passing |
| Interface: Inbox, Sweep, Paste Stack, settings, first launch, files changing on disk, search, rename, Trash, large batches, collections, smart collections, sorting, viewer, missing files | 16 tests in Chromium with the real engine, all passing |
| On a Mac: Trash, clipboard, text recognition | 4 tests, run by the Checks workflow |
| On a Mac: the built app starts, finds a new screenshot, makes its thumbnail and reads it | `scripts/mac-smoke.sh`, same workflow |
| On a Mac: a new file is copied by itself; ⌥⌘3 captures, saves one file and copies it; library, search, Sweep and Settings look right | `scripts/mac-photos.sh`, with [photographs](https://github.com/mariamkhalid01/selects/tree/mac-photos) |
| The published DMGs: checksums, structure, Applications shortcut, signature, processor | Release workflow, and downloaded again for comparison |
| The published Apple silicon app: ad-hoc, hardened runtime, four permission texts, macOS 13 | Read from the file |
| No network code | Searched the source and the list of libraries |
| The commands in these documents | `npm ci`, type check, build, engine and interface tests, and the demo were run on Linux. `npx tauri build` with the Mac tests was run by GitHub. |

The Mac workflows run on macOS 15 on Apple silicon, where permissions are already given. They prove nothing about permission prompts.

## Needs testing on a real Mac

In order of how much depends on it.

| Test | Why |
| --- | --- |
| Update from one version to the next | Are permissions lost? Nobody knows, as there has been one version. |
| Each permission: first question, refuse, allow later, take away while running | No automated test can |
| Capture an area and a window by hand, with and without sound | Only the whole screen has been checked |
| Repeat last area | Depends on undocumented data |
| Copy text from the screen | The parts are tested, not the whole |
| Paste Stack into Mail, Slack, Google Docs, Figma and Pages, with and without Accessibility | Apps treat the clipboard differently |
| Dragging to Finder, a browser and a chat, and back onto the sidebar | Only tried inside a page |
| Two displays of different sharpness | Panel position, one file per display, pins |
| Instant ⇧⌘4 on every macOS version | Does it take effect at once? |
| Open at login, then restart | Never tried |
| The Intel app on an Intel Mac | **It has never been started.** Only its contents were checked. |
| macOS 13, 14 and the newest | Only 15 is covered |
| Shared, external and iCloud folders, including files not downloaded yet | Reading may hang or download them |
| VoiceOver | Roles and labels exist; nobody has listened |
| A day, and a week, of normal use | Memory, battery, warmth |

## Assumptions nobody has confirmed

- The three attributes macOS writes on screenshots keep their names and meaning.
- `show-thumbnail` is read again for each capture.
- `screencapture` uses the permission given to Selects, as macOS counts the app that started it.
- Developer ID signing and notarization work without entitlements.
- The web view doesn’t keep copies of pictures on disk. They’re served with a long cache time, and WebKit decides.
- Clearing the web view’s storage is the only thing left after following INSTALL.md.

## Technical debt

| Area | The debt | When it will hurt |
| --- | --- | --- |
| Database | No migrations | With the first change to the schema. **Do this first.** |
| Types | `types.ts` repeats Rust structures by hand | Silently, on any change |
| Database access | One connection, one lock | Very large libraries |
| Commands | `App::call` takes untyped JSON; most of the engine is in `commands.rs` | As it grows |
| Trust | The page can pass any path to `move`, `import` and `add_folder` | If foreign code ever runs in it |
| Files | Hashing, showing and copying read whole files | Very large images |
| Scanning | Everything is looked at again each minute | Huge folders, network drives |
| Diagnosis | No log, and some errors are ignored | The first report that can’t be reproduced |
| Dependence | `screencapture`, its options and its attributes | Any macOS release |
| Unused code | The commands `membership` and `rescan`, and the `license` link, have no button | Not at all |
| Tools | No linter, formatter, dependency updates or vulnerability checks | Slowly |
| Undo | In memory, and not for everything | When someone expects it |

Worth protecting: one path into the engine, the `Platform` trait, careful file handling, and tests that use the real thing.

## What stands in the way of distribution

Nothing prevents it; version 0.1.0 is public. This is what limits it.

| | Blocks | Fix | Cost |
| --- | --- | --- | --- |
| Not notarized | Everyone has to approve it by hand. Some won’t, and managed Macs may not allow it. | Developer ID and notarization | 99 USD a year |
| Permissions may be lost with updates | People who rely on it | The same, or perhaps a self-signed certificate | The same, or free |
| Defects 1 to 3 in the published version | Trust | Publish a new version | Minutes |
| Intel never started | Intel users | One test | Borrowing a Mac |
| No word of new versions | Everyone who has a bug that’s fixed | Say so clearly; decide about a check later | |
| No way to report security problems privately | Researchers | A repository setting and `SECURITY.md` | Minutes |

## Recommended next steps

1. Publish a version with the fixes for Sweep and leftover traces (1 to 3).
2. Check on a Mac that updating from 0.1.0 clears the old traces.
3. Add database migrations, before any new feature needs them.
4. Work through the Mac tests, starting with updates and permissions.
5. Explain a failed start, confirm copied text, keep a capture that can’t be saved (4, 5, 8).
6. Add `SECURITY.md` and private reporting.
7. Decide about the Apple Developer Program, based on how many people use it.
8. Then new features: smart names first.

## Missing documents

- `SECURITY.md` and a code of conduct
- Pictures of capturing, the capture panel on a real desktop, and the first launch warning
- A record of the Mac tests above, once someone has done them
- Notes on accessibility
