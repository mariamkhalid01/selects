# Features

Every feature, 46 in all, one at a time. This describes `main`; the [changelog](../CHANGELOG.md) lists what isn’t in a published version yet. Anything not listed here doesn’t exist yet; ideas are in [ROADMAP.md](ROADMAP.md).

Paths without a folder are in `crates/core/src/` for `commands.rs`, `scan.rs`, `watch.rs`, `indexer.rs`, `images.rs`, `query.rs`, `ops.rs`, `undo.rs`, `forget.rs` and `db.rs`; in `src-tauri/src/` for `capture.rs`, `native.rs`, `menu.rs`, `shortcuts.rs`, `windows.rs` and `main.rs`; and in `src/` for TypeScript.

“Not verified” means the code is there and looks right, but no one has recorded seeing it work on a real Mac. [IMPLEMENTATION_AUDIT.md](IMPLEMENTATION_AUDIT.md) lists what has been checked and how.

- [Capturing](#capturing)
  - [Capture an area](#capture-an-area)
  - [Capture a window](#capture-a-window)
  - [Capture the screen](#capture-the-screen)
  - [Repeat last area](#repeat-last-area)
  - [Copy text from the screen](#copy-text-from-the-screen)
  - [Copy new screenshots automatically](#copy-new-screenshots-automatically)
  - [Noticing Apple’s own screenshots](#noticing-apples-own-screenshots)
  - [Instant ⇧⌘3 and ⇧⌘4](#instant-3-and-4)
  - [Capture panel](#capture-panel)
  - [Capture sound](#capture-sound)
- [Using what you captured](#using-what-you-captured)
  - [Paste Stack](#paste-stack)
  - [Copy](#copy)
  - [Copy recognized text](#copy-recognized-text)
  - [Drag out](#drag-out)
  - [Pin to screen](#pin-to-screen)
  - [Open and Show in Finder](#open-and-show-in-finder)
- [The library](#the-library)
  - [Watched folders](#watched-folders)
  - [Recognizing moved files](#recognizing-moved-files)
  - [Grid and list](#grid-and-list)
  - [Selecting and the keyboard](#selecting-and-the-keyboard)
  - [Built-in views](#built-in-views)
  - [Quick Look](#quick-look)
  - [Inspector](#inspector)
  - [Favorites](#favorites)
  - [Tags](#tags)
  - [Collections](#collections)
  - [Smart collections](#smart-collections)
  - [Adding images by dropping them](#adding-images-by-dropping-them)
- [Keeping it tidy](#keeping-it-tidy)
  - [Inbox](#inbox)
  - [Sweep](#sweep)
  - [Time limits](#time-limits)
  - [Rename](#rename)
  - [Move to a folder](#move-to-a-folder)
  - [Move to Trash](#move-to-trash)
  - [Undo](#undo)
- [Finding things](#finding-things)
  - [Search](#search)
  - [Reading text in screenshots](#reading-text-in-screenshots)
- [The app itself](#the-app-itself)
  - [First launch](#first-launch)
  - [Menu bar icon and menus](#menu-bar-icon-and-menus)
  - [Menu bar only](#menu-bar-only)
  - [System-wide shortcuts](#system-wide-shortcuts)
  - [Open at login](#open-at-login)
  - [Appearance](#appearance)
  - [Backup and repair](#backup-and-repair)
  - [Thumbnail cache](#thumbnail-cache)
  - [Checking for updates](#checking-for-updates)

## Capturing

All captures run Apple’s own `/usr/sbin/screencapture`. Only one can run at a time; a second press while the crosshair is up is ignored.

### Capture an area

| | |
| --- | --- |
| **What it does** | Drag a rectangle, get a picture of it. |
| **Why it exists** | The most common kind of screenshot. |
| **How to use it** | ⌥⌘4, the menu bar icon, File menu, or the camera button in the toolbar. |
| **What happens inside** | `run` checks permission, notes the app in front, and hides the library if you clicked from it. `shoot` runs `screencapture -i -s` into a temporary file. `finish_capture` moves it to the save folder as `Screenshot 2026-12-31 at 14.05.09.png`, copies it, and adds it to the Inbox. |
| **Source** | `src-tauri/src/capture.rs`; `finish_capture` in `crates/core/src/commands.rs` |
| **macOS APIs and libraries** | `screencapture`, `CGRequestScreenCaptureAccess`, `NSWorkspace` |
| **Permission** | Screen recording; access to the save folder |
| **Limits** | Escape cancels silently. macOS has to be asked once, and the app reopened after allowing it. Nothing can be drawn on the picture. |

### Capture a window

| | |
| --- | --- |
| **What it does** | Click a window to capture it. |
| **Why it exists** | Clean edges without careful dragging. |
| **How to use it** | ⌥⌘5, or the same menus. |
| **What happens inside** | As above with `screencapture -i -w`. |
| **Source** | `capture.rs` |
| **macOS APIs and libraries** | `screencapture` |
| **Permission** | Screen recording |
| **Limits** | Includes the window’s shadow; there is no option to leave it out. |

### Capture the screen

| | |
| --- | --- |
| **What it does** | Captures every display at once. |
| **Why it exists** | For when the moment matters more than the framing. |
| **How to use it** | ⌥⌘3, or the same menus. |
| **What happens inside** | `native::screen_count` counts displays, and one file is made for each. All are filed; the clipboard ends up with the last. |
| **Source** | `capture.rs`, `native.rs` |
| **macOS APIs and libraries** | `screencapture`, `CGGetActiveDisplayList` |
| **Permission** | Screen recording |
| **Limits** | You can’t choose a single display. Files from the same second are numbered. Not tested with several displays. |

### Repeat last area

| | |
| --- | --- |
| **What it does** | Captures the same rectangle again, without dragging. |
| **Why it exists** | Before and after pictures, and documenting steps. |
| **How to use it** | ⌥⌘6, or the same menus. |
| **What happens inside** | `last_capture_rect` looks through the 30 newest shots for the rectangle macOS stored in the file, then runs `screencapture -R`. |
| **Source** | `capture.rs`; `last_capture_rect` in `commands.rs`; `capture_rect` in `native.rs` |
| **macOS APIs and libraries** | `screencapture`, extended attributes |
| **Permission** | Screen recording |
| **Limits** | The attributes aren’t documented by Apple, and can be lost when a file is copied or edited. If displays were rearranged, the area may be somewhere else. **Not verified on a real Mac.** |

### Copy text from the screen

| | |
| --- | --- |
| **What it does** | Drag over anything and get its text on the clipboard. No picture is kept. |
| **Why it exists** | Error messages, videos and images you can’t select text in. |
| **How to use it** | ⌥⌘7, or the same menus. |
| **What happens inside** | Captures an area silently, recognizes the text, deletes the picture, copies the text. |
| **Source** | `shoot` in `capture.rs`; `recognize_text` in `native.rs` |
| **macOS APIs and libraries** | `screencapture`, Vision |
| **Permission** | Screen recording |
| **Limits** | The capture panel says how many words were copied. Works even when reading text in screenshots is turned off. |

### Copy new screenshots automatically

| | |
| --- | --- |
| **What it does** | Every new screenshot is on the clipboard at once. |
| **Why it exists** | Most screenshots are taken to be pasted somewhere right away. |
| **How to use it** | On by default. Settings, General. |
| **What happens inside** | `finish_capture` copies before touching the database. For Apple’s shortcuts, `arrived` copies the newest file created in the last 30 seconds. PNG data is passed on unchanged; other formats become TIFF. “Copy the file as well” adds a link to the file so it can be pasted in Finder. |
| **Source** | `commands.rs`; `copy_image` in `native.rs` |
| **macOS APIs and libraries** | `NSPasteboard` |
| **Permission** | None |
| **Limits** | Replaces what was on the clipboard. With “Copy the file as well”, some apps attach the file instead of showing the picture. Other apps, clipboard managers and Universal Clipboard can read it. |

### Noticing Apple’s own screenshots

| | |
| --- | --- |
| **What it does** | ⇧⌘3 and ⇧⌘4 land in the library and on the clipboard too. |
| **Why it exists** | Nobody should have to relearn a habit. |
| **How to use it** | Automatic for watched folders. |
| **What happens inside** | `watch.rs` hears about the new file, `scan_all` adds it, `arrived` copies it and shows the capture panel. |
| **Source** | `watch.rs`, `scan.rs`, `arrived` in `commands.rs` |
| **macOS APIs and libraries** | FSEvents, extended attributes |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | With Apple’s corner preview on, the file only appears once the preview goes away. The app it was taken in isn’t recorded. Screenshots sent straight to the clipboard never become files, so Selects doesn’t see them. |

### Instant ⇧⌘3 and ⇧⌘4

| | |
| --- | --- |
| **What it does** | Turns off the small preview macOS shows in the corner. |
| **Why it exists** | That preview delays every screenshot by several seconds. |
| **How to use it** | Offered on first launch, and in Settings, General. |
| **What happens inside** | `set_floating_thumbnail` runs `defaults write com.apple.screencapture show-thumbnail`. |
| **Source** | `native.rs`, `Welcome.tsx`, `Settings.tsx` |
| **macOS APIs and libraries** | `/usr/bin/defaults` |
| **Permission** | None |
| **Limits** | **Changes a macOS setting** for every capture, and it stays changed after Selects is removed. Turn it back on in Selects, or press ⇧⌘5 and use Options. Whether it takes effect at once on every macOS version isn’t verified. |

### Capture panel

| | |
| --- | --- |
| **What it does** | A small panel confirms each capture and offers For a day, Keep, Pin and Trash. |
| **Why it exists** | Deciding takes one click while you still remember what it was. |
| **How to use it** | Appears after each capture. Click the picture to open the library. |
| **What happens inside** | A `Captured` event calls `show_hud`. The window is shown without taking focus and hides after 4.5 seconds, unless the pointer is over it. |
| **Source** | `hud` in `windows.rs`, `src/windows/Hud.tsx` |
| **macOS APIs and libraries** | `NSWindow.orderFrontRegardless` |
| **Permission** | None |
| **Limits** | Can’t be turned off or moved. Mouse only. |

### Capture sound

| | |
| --- | --- |
| **What it does** | Plays Apple’s shutter sound. |
| **Why it exists** | Confirms the capture without looking. |
| **How to use it** | Settings, General. |
| **What happens inside** | When off, `-x` is passed to `screencapture`. |
| **Source** | `capture.rs` |
| **macOS APIs and libraries** | `screencapture` |
| **Permission** | None |
| **Limits** | Only for captures made with Selects. |

## Using what you captured

### Paste Stack

| | |
| --- | --- |
| **What it does** | Take several screenshots, then paste them one by one in the order you took them. |
| **Why it exists** | Reports and bug descriptions need several pictures, and the clipboard holds one. |
| **How to use it** | ⌥⌘9 to start and stop, ⌥⌘0 to paste the next. “Add to Paste Stack” in the context menu. The queue shows at the bottom of the library. |
| **What happens inside** | A list of ids in memory. `stack_next` takes the first, skips deleted files and copies it. `paste_next` then presses ⌘V, or tells you to. |
| **Source** | Stack functions in `commands.rs`; `paste_next` in `capture.rs`; `press_paste` in `native.rs`; `StackBar.tsx` |
| **macOS APIs and libraries** | `NSPasteboard`, `AXIsProcessTrusted`, `CGEventPost` |
| **Permission** | Accessibility, optional. Without it you press ⌘V yourself. |
| **Limits** | Lost when you quit. Stopping clears it, and so does pasting the last one. ⌘V is sent as a key position, so a keyboard layout where V is elsewhere, such as Dvorak, may get the wrong key. Not verified in other apps. |

### Copy

| | |
| --- | --- |
| **What it does** | Copies the picture, or several as files. |
| **Why it exists** | The library is useful only if things come back out easily. |
| **How to use it** | ⌘C, context menu, inspector. |
| **What happens inside** | One shot goes as image data, several as file references, because only files stay separate when pasted. |
| **Source** | `copy` in `commands.rs` |
| **macOS APIs and libraries** | `NSPasteboard` |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | Apps that accept pictures but not files can’t take several at once. |

### Copy recognized text

| | |
| --- | --- |
| **What it does** | Copies all text found in a screenshot. |
| **Why it exists** | Retyping is slow. |
| **How to use it** | Inspector, viewer, or context menu, once text has been read. |
| **What happens inside** | Reads the stored text and copies it. |
| **Source** | `copy_text` in `commands.rs` |
| **macOS APIs and libraries** | `NSPasteboard` |
| **Permission** | None |
| **Limits** | All or nothing in one click. Part of it can be selected in the inspector. |

### Drag out

| | |
| --- | --- |
| **What it does** | Drag screenshots into any app that accepts files. |
| **Why it exists** | The fastest way into a mail, chat or folder. |
| **How to use it** | Drag from the grid or list. |
| **What happens inside** | `beginDrag` starts a native file drag with every selected path. `drag_image` makes the small picture under the pointer. |
| **Source** | `src/lib/drag.ts`; `drag_image` in `commands.rs` |
| **macOS APIs and libraries** | `tauri-plugin-drag` |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | Not verified with specific apps. In the development browser only drags inside the page work. |

### Pin to screen

| | |
| --- | --- |
| **What it does** | Keeps a screenshot floating above everything. |
| **Why it exists** | Copying values from one place to another. |
| **How to use it** | ⌘P, the capture panel, context menu, inspector. |
| **What happens inside** | A borderless window that stays on top, on every Space, at half the pixel size. Right-click for Copy, See Through and Unpin. Double-click or Escape closes it. |
| **Source** | `pin` in `windows.rs`, `src/windows/Pin.tsx` |
| **macOS APIs and libraries** | `NSWindow` |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | Up to eight per command. Pins don’t return after quitting. See Through changes opacity; clicks still land on the pin. |

### Open and Show in Finder

| | |
| --- | --- |
| **What it does** | Opens in the default app, or selects the file in Finder. |
| **Why it exists** | Selects doesn’t edit images, so handing over has to be easy. |
| **How to use it** | ⌘O and ⇧⌘R, context menu, inspector, viewer. |
| **What happens inside** | Runs `/usr/bin/open`, or asks `NSWorkspace` to select the files. |
| **Source** | `open` and `reveal` in `native.rs` |
| **macOS APIs and libraries** | `open`, `NSWorkspace` |
| **Permission** | None |
| **Limits** | There is no list of apps to open with. |

## The library

### Watched folders

| | |
| --- | --- |
| **What it does** | Shows the images in folders you choose. |
| **Why it exists** | Screenshots are already somewhere. They shouldn’t need importing. |
| **How to use it** | First launch; Settings, Folders; ⇧⌘O. |
| **What happens inside** | `add_folder` stores the path, and the watcher scans it. Each folder can include the folders inside it, and can be limited to screenshots. |
| **Source** | `scan.rs`, `watch.rs`; folder commands in `commands.rs` |
| **macOS APIs and libraries** | FSEvents, `NSOpenPanel` through `tauri-plugin-dialog` |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | PNG, JPEG, HEIC, WebP, GIF, TIFF and BMP. Looks 12 folders deep, and skips hidden files and app bundles. **Stop watching forgets tags and collections for that folder’s screenshots and can’t be undone**; the app asks first. Folders added with ⇧⌘O start with all images, the one from first launch with screenshots only. |

### Recognizing moved files

| | |
| --- | --- |
| **What it does** | Tags follow a file that was renamed or moved in Finder. |
| **Why it exists** | Otherwise tidying up in Finder would lose your work. |
| **How to use it** | Automatic. |
| **What happens inside** | `relink` compares size, then SHA-256, with entries whose file is gone. |
| **Source** | `relink` in `scan.rs` |
| **macOS APIs and libraries** | None |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | Only inside watched folders. A file that was moved *and* edited is new. Entries wait 30 days. |

### Grid and list

| | |
| --- | --- |
| **What it does** | Browse thumbnails grouped by date, or a compact list. |
| **Why it exists** | Screenshots are recognized by looking, not by name. |
| **How to use it** | ⌘1 and ⌘2. Sort menu: newest, oldest, name, largest. Thumbnail size and names in Settings. |
| **What happens inside** | `query` returns ids and groups, and `build` lays out lines. Only what’s visible is drawn and loaded. |
| **Source** | `src/components/Library.tsx`; `query` in `commands.rs` |
| **macOS APIs and libraries** | None |
| **Permission** | None |
| **Limits** | Sorting by name or size drops the date groups. List columns can’t be changed. |

### Selecting and the keyboard

| | |
| --- | --- |
| **What it does** | Click, ⌘-click, ⇧-click, drag a rectangle, or use the arrow keys. |
| **Why it exists** | Working through many files shouldn’t need a mouse. |
| **How to use it** | In the library: Space preview, Return rename, F favorite, T tag, K keep, ⌫ Trash, ⌘A all, / search. |
| **What happens inside** | `select` in `actions.ts`; keys in `keyboard.ts`, which ignores the second copy of a key that also arrives from the menu. |
| **Source** | `keyboard.ts`, `actions.ts`, `Library.tsx` |
| **macOS APIs and libraries** | None |
| **Permission** | None |
| **Limits** | Shortcuts inside the library can’t be changed. |

### Built-in views

| | |
| --- | --- |
| **What it does** | All Screenshots, Inbox, Recently Added (last 7 days), Favorites, Expiring. |
| **Why it exists** | The questions people ask most, one click away. |
| **How to use it** | Sidebar. Expiring appears only when something is. |
| **What happens inside** | `where_for` adds the condition for each `View`. |
| **Source** | `Sidebar.tsx`; `where_for` in `commands.rs` |
| **macOS APIs and libraries** | None |
| **Permission** | None |
| **Limits** | Can’t be hidden or reordered. |

### Quick Look

| | |
| --- | --- |
| **What it does** | Shows one screenshot large, with zoom and pan. |
| **Why it exists** | Reading small text. |
| **How to use it** | Space or double-click. Arrow keys move. Pinch, ⌘-scroll, +, −, 0 and Z zoom. |
| **What happens inside** | `Stage` shows the thumbnail until the original has loaded. The neighbors are loaded ahead. |
| **Source** | `src/components/Viewer.tsx` |
| **macOS APIs and libraries** | WebKit gesture events |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | Selects’ own viewer, not Apple’s Quick Look. Large files are read whole. A format WebKit can’t show gives an explanation instead. |

### Inspector

| | |
| --- | --- |
| **What it does** | Name, date, app, size, folder, tags and text of what’s selected. |
| **Why it exists** | Details when wanted, out of the way when not. |
| **How to use it** | ⌥⌘I. |
| **What happens inside** | Loads text only when one shot is selected. With several, shows shared tags and actions for all. |
| **Source** | `src/components/Inspector.tsx` |
| **macOS APIs and libraries** | None |
| **Permission** | None |
| **Limits** | Doesn’t list which collections a screenshot is in, although the engine has a command for it (`membership`). |

### Favorites

| | |
| --- | --- |
| **What it does** | Marks the important ones. |
| **Why it exists** | The simplest possible organization. |
| **How to use it** | F, context menu, inspector, or drop on Favorites. |
| **What happens inside** | Sets a flag through `set_flags`. |
| **Source** | `set_flags` in `commands.rs` |
| **macOS APIs and libraries** | None |
| **Permission** | None |
| **Limits** | Known only to Selects. |

### Tags

| | |
| --- | --- |
| **What it does** | Free labels, as many as you like. |
| **Why it exists** | A screenshot often belongs to several subjects. |
| **How to use it** | T or ⌘T, inspector, or drop on a tag in the sidebar. Known tags complete with Tab or Return. |
| **What happens inside** | Stored in `tags` and `shot_tags`, and searchable at once. A tag nobody uses disappears. |
| **Source** | `tag` and `untag` in `undo.rs`; `TagEditor` in `Inspector.tsx` |
| **macOS APIs and libraries** | None |
| **Permission** | None |
| **Limits** | **Not Finder tags.** Can’t be renamed or colored. 40 characters at most. |

### Collections

| | |
| --- | --- |
| **What it does** | Groups you fill by hand. |
| **Why it exists** | Projects cut across folders and dates. |
| **How to use it** | ⌘N, context menu, or drag onto the sidebar. |
| **What happens inside** | Rows in `collection_items`. Files don’t move. |
| **Source** | Collection commands in `commands.rs`; `Dialogs.tsx` |
| **macOS APIs and libraries** | None |
| **Permission** | None |
| **Limits** | No nesting and no order of your own. Creating and renaming one can’t be undone; deleting can. |

### Smart collections

| | |
| --- | --- |
| **What it does** | Groups that fill themselves from rules. |
| **Why it exists** | For anything that can be described instead of collected. |
| **How to use it** | ⌥⌘N or the plus in the sidebar. The editor counts matches as you go. “This week” and “Large files” come with the app. |
| **What happens inside** | Rules are saved as search text and run each time. |
| **Source** | `src/lib/rules.ts`, `Smart` in `Dialogs.tsx`, `query.rs` |
| **macOS APIs and libraries** | None |
| **Permission** | None |
| **Limits** | Every rule must match; there is no “any of”. ⌥⌘N starts from the current search, but **a search like `size>500kb` is turned into a rule that won’t save**, because the editor assumes megabytes. |

### Adding images by dropping them

| | |
| --- | --- |
| **What it does** | Drop images on the window to add them. |
| **Why it exists** | For pictures from elsewhere. |
| **How to use it** | Drag from Finder onto the library. |
| **What happens inside** | `import` copies files to the save folder, skipping exact duplicates. |
| **Source** | `import` in `commands.rs`; `listenForDrops` in `drag.ts` |
| **macOS APIs and libraries** | Tauri drag events |
| **Permission** | Access to the save folder |
| **Limits** | Always copies; the original stays. Folders are skipped. Can’t be undone. |

## Keeping it tidy

### Inbox

| | |
| --- | --- |
| **What it does** | New screenshots wait here until you decide. |
| **Why it exists** | Without one, “new” and “kept” look the same and nothing is ever cleared. |
| **How to use it** | Sidebar. K keeps, and setting a time limit also does. “Return to Inbox” in the context menu. |
| **What happens inside** | `state` is `inbox` or `kept`. A dot marks new ones. |
| **Source** | `set_flags` in `commands.rs`, `Sidebar.tsx` |
| **macOS APIs and libraries** | None |
| **Permission** | None |
| **Limits** | Everything found in a newly added folder starts in the Inbox, which can be thousands. |

### Sweep

| | |
| --- | --- |
| **What it does** | Goes through the Inbox one screenshot at a time. Look-alikes are shown together so you can keep the best. |
| **Why it exists** | Cleaning up is only tolerable if it’s quick. |
| **How to use it** | ⇧⌘S, or Sweep in the Inbox. K keep, X trash, D a day, W a week, Space skip, arrows choose, ⌘Z go back. |
| **What happens inside** | `sweep_groups` compares fingerprints. `decide` keeps the chosen one and moves the others to the Trash. |
| **Source** | `src/components/Sweep.tsx`; `sweep_groups` in `commands.rs`, `images.rs` |
| **macOS APIs and libraries** | None |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | Shows at most nine look-alikes at once; more come as a further group. Version 0.1.0 trashed the whole group even when it was larger than nine. |

### Time limits

| | |
| --- | --- |
| **What it does** | A screenshot moves to the Trash after a day, a week or a month. |
| **Why it exists** | Most screenshots are useful for an hour. |
| **How to use it** | Capture panel, Sweep, or “Keep for” in the context menu. |
| **What happens inside** | `expires` holds the moment. `expire_due` checks every minute, and the notice offers Undo. |
| **Source** | `set_flags`, `expire_due` in `commands.rs`; timer in `main.rs` |
| **macOS APIs and libraries** | `NSFileManager` |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | Only while Selects runs; anything overdue goes at the next launch. Undoing keeps the screenshot and clears the limit. macOS empties the Trash only if you tell it to. |

### Rename

| | |
| --- | --- |
| **What it does** | Renames the actual file. |
| **Why it exists** | “Screenshot 2026-12-31 at 14.05.09” says nothing. |
| **How to use it** | Return, context menu, or click the name in the inspector. |
| **What happens inside** | `new_name` checks what you typed, `move_file` refuses to replace anything. |
| **Source** | `rename` in `commands.rs`; `ops.rs` |
| **macOS APIs and libraries** | None |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | One at a time. **There are no automatic or suggested names.** The extension can’t be changed. |

### Move to a folder

| | |
| --- | --- |
| **What it does** | Moves files on disk. |
| **Why it exists** | For when a screenshot belongs with a project. |
| **How to use it** | Context menu, or the inspector with several selected. |
| **What happens inside** | Takes a free name if needed. Across disks it copies, checks the length, then removes. |
| **Source** | `move_to` in `commands.rs`; `ops.rs` |
| **macOS APIs and libraries** | None |
| **Permission** | Access to both folders |
| **Limits** | A file moved to a folder that isn’t watched stays listed. If it’s later deleted or renamed elsewhere, the entry remains and says so when you try to use it. |

### Move to Trash

| | |
| --- | --- |
| **What it does** | Deletes the way Finder does. |
| **Why it exists** | Mistakes must be recoverable. |
| **How to use it** | ⌫ or ⌘⌫, and most menus. Asks first from ten upward. |
| **What happens inside** | Calls macOS, remembers where the file went, hides the entry for 30 days, and removes its preview and text. |
| **Source** | `trash` in `commands.rs`, `forget.rs`, `native.rs` |
| **macOS APIs and libraries** | `NSFileManager.trashItemAtURL` |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | The preview and recognized text go at once, and are made again if you undo. Name and tags stay for 30 days. See [Security and privacy](SECURITY_AND_PRIVACY.md#what-stays-after-you-delete-something). |

### Undo

| | |
| --- | --- |
| **What it does** | Reverses the last hundred actions. |
| **Why it exists** | Lets everything else be fast, with fewer questions. |
| **How to use it** | ⌘Z, or Undo in a message. |
| **What happens inside** | `remember` stores what’s needed to go back. `reverse` does it. |
| **Source** | `crates/core/src/undo.rs` |
| **macOS APIs and libraries** | None |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | Covers Trash, rename, move, tags, favorites, keep, limits, and adding to or deleting collections. Not importing, folders, settings, or creating and editing collections. No redo. Forgotten when you quit. |

## Finding things

### Search

| | |
| --- | --- |
| **What it does** | Finds screenshots by name, tag, app, and the words inside them, with filters. |
| **Why it exists** | “The one with the error message” is how people remember. |
| **How to use it** | ⌘F or /. Suggestions appear as you type. The filter button builds the same filters by menu. |
| **What happens inside** | `compile` turns the text into SQL. See [Architecture](ARCHITECTURE.md#search). The language is in the [README](../README.md#search). |
| **Source** | `crates/core/src/query.rs`; `Search` in `Toolbar.tsx` |
| **macOS APIs and libraries** | SQLite FTS5 |
| **Permission** | None |
| **Limits** | Words under three letters don’t search recognized text. No typing mistakes allowed, no “or”. The menu replaces an earlier date, type or size filter, but app names with a space **add up**, so choosing a second one finds nothing. |

### Reading text in screenshots

| | |
| --- | --- |
| **What it does** | Recognizes text in the background so it can be searched. |
| **Why it exists** | Makes search useful without naming anything. |
| **How to use it** | On by default. Settings, Privacy. |
| **What happens inside** | After thumbnails, one image at a time: `VNRecognizeTextRequest` at its accurate level, with the language detected. |
| **Source** | `recognize_text` in `native.rs`; `indexer.rs` |
| **macOS APIs and libraries** | Vision |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | On your Mac only. A large first scan takes a while. Turning it off also removes the text already found; turning it on reads everything again. A failed image isn’t tried again until it changes. |

## The app itself

### First launch

| | |
| --- | --- |
| **What it does** | Asks where your screenshots are, and offers Instant ⇧⌘4. |
| **Why it exists** | One decision, with a good default. |
| **How to use it** | The first time. |
| **What happens inside** | Suggests the macOS screenshot folder and adds it, limited to screenshots. |
| **Source** | `src/windows/Welcome.tsx` |
| **macOS APIs and libraries** | `defaults` |
| **Permission** | Access to the folder, if macOS protects it (Desktop, Documents, Downloads, removable disks) |
| **Limits** | Doesn’t mention Screen recording; that comes up at the first capture. |

### Menu bar icon and menus

| | |
| --- | --- |
| **What it does** | Capture, Paste Stack and Settings from anywhere. |
| **Why it exists** | Selects should be reachable with its window closed. |
| **How to use it** | The icon at the top right, and the usual menus. |
| **What happens inside** | `menu.rs` builds both and rebuilds them when shortcuts or the stack change. |
| **Source** | `src-tauri/src/menu.rs` |
| **macOS APIs and libraries** | Tauri menu and tray |
| **Permission** | None |
| **Limits** | The icon can’t be hidden. |

### Menu bar only

| | |
| --- | --- |
| **What it does** | Keeps Selects out of the Dock and ⌘Tab while the library and Settings are closed. |
| **Why it exists** | The app has to run for shortcuts to work, but it doesn’t have to take up room. |
| **How to use it** | Settings, General. Off by default. Open the library from the menu bar icon, or by opening the app again. |
| **What happens inside** | `leave_dock_when_closed` switches the app to an accessory about a second after the last window closes, and removes the library window to free memory. `in_dock` switches back before a window opens. |
| **Source** | `src-tauri/src/windows.rs`, `main.rs` |
| **macOS APIs and libraries** | `NSApplication` activation policy, through Tauri |
| **Permission** | None |
| **Limits** | The Dock icon is there while a window is open, because macOS only shows an app’s menus then. The library opens in its starting view each time. If a crowded menu bar hides the icon, open Selects from Applications. |

### System-wide shortcuts

| | |
| --- | --- |
| **What it does** | Seven shortcuts that work in every app, all changeable. |
| **Why it exists** | Capturing has to work while you’re elsewhere. |
| **How to use it** | Settings, Shortcuts. ⌫ turns one off. |
| **What happens inside** | `apply` registers each, and ones that fail are listed as taken. Paste next acts when you let go, so held keys don’t mix with ⌘V. |
| **Source** | `shortcuts.rs`, `Settings.tsx` |
| **macOS APIs and libraries** | `tauri-plugin-global-shortcut` |
| **Permission** | None |
| **Limits** | Can’t detect every clash; some apps listen in ways macOS doesn’t report. |

### Open at login

| | |
| --- | --- |
| **What it does** | Starts hidden in the menu bar. |
| **Why it exists** | Capturing only works while the app runs. |
| **How to use it** | Settings, General. Off by default. |
| **What happens inside** | Writes `~/Library/LaunchAgents/Selects.plist`, which starts the app with `--hidden`. |
| **Source** | `main.rs` |
| **macOS APIs and libraries** | `tauri-plugin-autostart`, launchd |
| **Permission** | None |
| **Limits** | Turn it off before deleting the app, or the file stays behind. Moving the app breaks it until turned off and on. |

### Appearance

| | |
| --- | --- |
| **What it does** | Light, dark, or like the system. |
| **Why it exists** | Expected on a Mac. |
| **How to use it** | Settings, General. |
| **What happens inside** | Sets the theme on the app, and the colors in `tokens.css` follow. |
| **Source** | `apply_appearance` in `main.rs`, `tokens.css` |
| **macOS APIs and libraries** | Tauri `set_theme` |
| **Permission** | None |
| **Limits** | No accent colors. |

### Backup and repair

| | |
| --- | --- |
| **What it does** | Restores the library if its file is damaged, and says so. |
| **Why it exists** | Tags and collections exist nowhere else. |
| **How to use it** | Automatic. |
| **What happens inside** | See [Architecture](ARCHITECTURE.md#the-database). |
| **Source** | `db.rs`; `housekeeping` in `lib.rs` |
| **macOS APIs and libraries** | SQLite |
| **Permission** | None |
| **Limits** | One backup, on the same disk, made at launch. Not a substitute for Time Machine. |

### Thumbnail cache

| | |
| --- | --- |
| **What it does** | Shows how much space previews use and rebuilds them. |
| **Why it exists** | Previews are disposable and shouldn’t be a mystery. |
| **How to use it** | Settings, General. |
| **What happens inside** | `clear_thumbnails` deletes the folder and marks everything for a new preview. |
| **Source** | `commands.rs`, `indexer.rs` |
| **macOS APIs and libraries** | None |
| **Permission** | None |
| **Limits** | None known. |

### Checking for updates

| | |
| --- | --- |
| **What it does** | Opens the releases page in your browser. |
| **Why it exists** | Keeps the app free of network code. |
| **How to use it** | Selects menu, or Settings, About. |
| **What happens inside** | `open_link` opens one of a few fixed addresses. |
| **Source** | `dispatch` in `main.rs` |
| **macOS APIs and libraries** | `open` |
| **Permission** | None |
| **Limits** | Doesn’t compare versions or tell you about new ones. |
