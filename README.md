<img src="site/public/icon.png" width="96" alt="">

# Selects

A screenshot library for macOS. Paste it now, find it later, clear out the rest.

<picture><source srcset="site/public/img/library-dark.webp" media="(prefers-color-scheme: dark)"><img src="site/public/img/library-light.webp" alt="The Selects library with sample screenshots"></picture>

[Website](https://mariamkhalid01.github.io/selects/) | [Download](https://github.com/mariamkhalid01/selects/releases/latest) | [How to install](docs/INSTALL.md) | [Roadmap](docs/ROADMAP.md)

> **Early version.** Selects is new and has had little use on real Macs. Your screenshots stay ordinary files and deleted ones go to the Trash, but please [report](https://github.com/mariamkhalid01/selects/issues) anything odd.

## What it does

- **Copies every capture.** Screenshots you take with Selects, or with macOS itself, land on your clipboard and in your library.
- **Paste Stack.** Take several screenshots, then paste them one by one in the same order.
- **Searches the text inside images**, along with names, tags, apps, dates, dimensions and sizes. Recognition uses the Vision framework in macOS, on your Mac.
- **Sweep.** Go through new screenshots with two keys. Near-identical ones are shown together so you can keep the best.
- **Expiring screenshots.** Keep one for a day or a week, then it moves to the Trash.
- **Pin to screen, repeat last area, copy text from screen.**
- **Collections, smart collections, tags and favorites** that never move your files.
- **Undo** for renaming, moving, tagging and trashing.

## Search

Type words, or combine them with filters:

| Filter | Example |
| --- | --- |
| Tag, app, folder | `tag:travel` `app:figma` `folder:desktop` |
| Date | `date:today` `date:week` `date:2026-12` `after:2026-11-01` |
| Size and dimensions | `size>5mb` `width>2000` `1920x1080` |
| State | `is:favorite` `is:new` `is:untagged` `is:expiring` |
| Leave out | `-tag:work` |

## Shortcuts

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

## Privacy

Selects makes no network requests. No account, analytics or automatic update check. [Details](docs/PRIVACY.md).

## Build it

You need Node 22, Rust and the Xcode command line tools.

```bash
npm install
npx tauri build
```

See [CONTRIBUTING](docs/CONTRIBUTING.md) to run it in development, and [ARCHITECTURE](docs/ARCHITECTURE.md) for how it’s put together.

## License

[MIT](LICENSE). The website uses Schibsted Grotesk under the [SIL Open Font License](site/public/font-license.txt).
