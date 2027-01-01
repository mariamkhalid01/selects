<img src="site/public/icon.png" width="96" alt="">

# Selects

A screenshot library for macOS. Paste it now, find it later, clear out the rest.

<picture><source srcset="site/public/img/library-dark.webp" media="(prefers-color-scheme: dark)"><img src="site/public/img/library-light.webp" alt="The Selects library with sample screenshots"></picture>

[Website](https://selects-mac.vercel.app/) | [Download](https://github.com/mariamkhalid01/selects/releases/latest) | [How to install](docs/INSTALL.md) | [All documents](#documents)

> **Early version.** Selects is new and has had little use on real Macs. Your screenshots stay ordinary files and deleted ones go to the Trash, but please [report](https://github.com/mariamkhalid01/selects/issues) anything odd. Known problems are listed in the [audit](docs/IMPLEMENTATION_AUDIT.md#defects-found).

## Why it exists

Screenshots are easy to take and hard to live with. You take one to paste it somewhere, and the file stays on the Desktop. A month later there are four hundred, all named after the time, and the one you need is among them.

Selects handles the three moments that matter: **right away**, when you want to paste it; **later**, when you want to find it; and **eventually**, when it should go.

The name comes from photography. On a contact sheet, the selects are the frames worth keeping.

## Principles

- **Your files stay yours.** Ordinary images in ordinary folders. Stop using Selects and nothing is locked in.
- **Nothing leaves your Mac.** No account, no server, no analytics.
- **Mistakes can be undone.** Nothing is overwritten, and deleting means the Trash.
- **Your habits still work.** ⇧⌘4 lands in Selects too.
- **Only what’s real.** No buttons for things that don’t work yet.

## What it does

- **Copies every capture.** Screenshots you take with Selects, or with macOS itself, land on your clipboard and in your library.
- **Paste Stack.** Take several screenshots, then paste them one by one in the same order.
- **Searches the text inside images**, along with names, tags, apps, dates, dimensions and sizes. Recognition uses the Vision framework in macOS, on your Mac.
- **Sweep.** Go through new screenshots with two keys. Near-identical ones are shown together so you can keep the best.
- **Expiring screenshots.** Keep one for a day or a week, then it moves to the Trash.
- **Pin to screen, repeat last area, copy text from screen.**
- **Collections, smart collections, tags and favorites** that never move your files.
- **Undo** for renaming, moving, tagging and trashing.

Each one is described in [FEATURES](docs/FEATURES.md), with its limits.

## Screenshots

These show the real interface with sample content.

**Searching for a word inside an image**

<picture><source srcset="site/public/img/search-dark.webp" media="(prefers-color-scheme: dark)"><img src="site/public/img/search-light.webp" alt="Search results for a word found inside screenshots"></picture>

**The panel after a capture**

<picture><source srcset="site/public/img/panel-dark.webp" media="(prefers-color-scheme: dark)"><img src="site/public/img/panel-light.webp" alt="A small panel that says the screenshot was copied, with buttons to keep, pin or trash it" width="420"></picture>

Sweep and Settings, photographed on a Mac, are on the [`mac-photos` branch](https://github.com/mariamkhalid01/selects/tree/mac-photos).

## Install

You need **macOS 13 or later**, on Apple silicon or Intel.

1. Download the DMG for your Mac from the [latest release](https://github.com/mariamkhalid01/selects/releases/latest).
2. Open it and drag Selects onto Applications.
3. Open Selects from Applications.

**macOS will stop it the first time**, saying Apple could not verify it. That’s because the project doesn’t have a paid Apple Developer account, not because something was found. If you trust it, [approve it in System Settings](docs/INSTALL.md#the-warning-on-first-launch). You can also [build it yourself](#for-developers).

## Get started

1. Selects asks where your screenshots are and suggests the folder macOS uses. Choose **Open my library**.
2. Press ⌥⌘4 and drag over something. macOS asks for permission to record the screen. Allow it and reopen Selects.
3. Try again, then paste anywhere with ⌘V.
4. Press ⌘F and type a word you remember seeing in a screenshot.
5. When the Inbox fills up, press ⇧⌘S. K keeps, X goes to the Trash, ⌘Z goes back.

Closing the window leaves Selects in the menu bar, ready for the next capture. To keep it out of the Dock as well, turn on **Menu bar only** in Settings, General. Selects has to be running for its shortcuts to work, so turn on **Open at login** too if you don’t want to think about it.

### Shortcuts

These work in every app and can be changed in Settings.

| | |
| --- | --- |
| ⌥⌘4 | Capture an area |
| ⌥⌘5 | Capture a window |
| ⌥⌘3 | Capture the screen |
| ⌥⌘6 | Repeat the last area |
| ⌥⌘7 | Copy text from the screen |
| ⌥⌘9 | Start or stop the Paste Stack |
| ⌥⌘0 | Paste the next one |

In the library: Space previews, Return renames, F favorites, T tags, K keeps, ⌫ moves to the Trash, ⌘Z undoes.

### Search

Type words, or combine them with filters:

| Filter | Example |
| --- | --- |
| Name, text in the image | `name:invoice` `text:total` |
| Tag, app, folder | `tag:travel` `app:figma` `folder:desktop` |
| File type | `type:png` |
| Date taken or added | `date:today` `date:week` `date:2026-12` `after:2026-11-01` `added:week` |
| Size and dimensions | `size>5mb` `width>2000` `1920x1080` |
| State | `is:favorite` `is:new` `is:kept` `is:untagged` `is:expiring` |
| Leave out | `-tag:work` |
| Words with a space | `tag:"to do"` |

Words under three letters search names, apps and tags, but not the text in images.

## Current limits

- Every new user has to approve the app by hand, and macOS may ask for permissions again after an update.
- Selects doesn’t tell you about new versions. Look at the releases page now and then.
- Files are named by date and time. There are no automatic names.
- There’s no markup, video, scrolling capture or sharing by link.
- Tags are Selects’ own, not Finder’s.
- English only.

## Privacy

Selects makes no network requests. It does keep the text it reads from your screenshots, unencrypted, on your Mac, and puts new screenshots on the clipboard, where other apps can see them. [Short version](docs/PRIVACY.md). [Full version](docs/SECURITY_AND_PRIVACY.md).

## What’s next

Fixing what the audit found, and testing on many more Macs. After that, names taken from what’s in the picture, and builds that open without a warning. See the [roadmap](docs/ROADMAP.md).

## For developers

Selects is a Rust engine and a React interface in a [Tauri](https://tauri.app) app. You need Node 22, Rust, and a Mac with the Xcode command line tools.

```bash
npm ci
```

```bash
npx tauri build
```

The engine and the interface also run on Linux, in a browser, with sample screenshots:

```bash
npx playwright install chromium
```

```bash
demo/run.sh start
```

Then open http://localhost:1420. [DEVELOPMENT](docs/DEVELOPMENT.md) has the rest.

## Contributing

Reports from real use help most right now, especially about permissions, several displays and Intel Macs. For code, read [CONTRIBUTING](docs/CONTRIBUTING.md) first. Please don’t attach private screenshots to issues.

## Documents

| For | Read |
| --- | --- |
| Using it | [INSTALL](docs/INSTALL.md), [FEATURES](docs/FEATURES.md), [PRIVACY](docs/PRIVACY.md) |
| Working on it | [CONTRIBUTING](docs/CONTRIBUTING.md), [DEVELOPMENT](docs/DEVELOPMENT.md), [ARCHITECTURE](docs/ARCHITECTURE.md) |
| Publishing it | [MACOS_DISTRIBUTION](docs/MACOS_DISTRIBUTION.md), [CHANGELOG](CHANGELOG.md) |
| Judging it | [IMPLEMENTATION_AUDIT](docs/IMPLEMENTATION_AUDIT.md), [SECURITY_AND_PRIVACY](docs/SECURITY_AND_PRIVACY.md), [ROADMAP](docs/ROADMAP.md) |

## License

[MIT](LICENSE). The website uses Schibsted Grotesk under the [SIL Open Font License](site/public/font-license.txt).
