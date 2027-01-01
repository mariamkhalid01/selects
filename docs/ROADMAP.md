# Roadmap

What Selects could become. **Nothing here exists yet unless it says so, and nothing is promised.** What does exist is in [FEATURES.md](FEATURES.md).

## Where things stand

**Version 0.1.0 can** capture areas, windows and screens, and copy each one at once; pick up Apple’s own screenshots; paste several in order; search the text inside images; organize with tags, collections and smart collections; clear the Inbox with Sweep and time limits; and undo most of it.

**What holds it back:**

- It’s new. Automated tests are good, but it has had little use on real Macs.
- The first launch needs approval in System Settings, and permissions may be lost with each update.
- Sweep can trash look-alikes it didn’t show.
- Traces of deleted screenshots stay in the cache and the library.
- No automatic names, no Finder tags, no markup.

Details are in the [audit](IMPLEMENTATION_AUDIT.md).

## How to read the tables

**Value** is how much it helps people. **Effort** is for one developer who knows the code: small is days, medium is a week or two, large is more. **Risk** is the chance that it turns out harder than it looks or breaks something. Each table is in suggested order.

## Short term: make what’s there trustworthy

| | Value | Effort | Risk | Depends on |
| --- | --- | --- | --- | --- |
| **Show every look-alike in Sweep**, or only trash what was shown | High | Small | Low | |
| **Delete thumbnails with their screenshots**, and stored text when reading is turned off | High | Small | Low | |
| **Try everything on real Macs**, following the [list](IMPLEMENTATION_AUDIT.md#needs-testing-on-a-real-mac) | High | Medium | Low | Several Macs, macOS 13 to the newest |
| **Confirm copied text in the capture panel** | Medium | Small | Low | |
| **Explain a failed start** instead of closing | Medium | Small | Low | |
| **Explain screen recording on first launch** | High | Small | Low | |
| **Steps for changing the database** before anything needs them | High later | Small | Medium: it touches people’s libraries | |
| **Back up while running**, not only at launch | Medium | Small | Low | |
| **Fix the two filter mistakes**: sizes not in MB, app names with spaces | Low | Small | Low | |
| **Paste on every keyboard layout** | Medium | Small | Medium: needs testing with real layouts | |
| **Release the hold on the database during long queries** | Low until libraries are very large | Medium | Medium | |
| **Test a self-signed certificate** to keep permissions after updates | High | Small | Unknown until tried | |

## Medium term: make it faster to live with

| | Value | Effort | Risk | Depends on |
| --- | --- | --- | --- | --- |
| **Smart names**, such as “Safari, Invoice 2041” from the app and the first line of text | High | Medium | Medium: a bad name is worse than a date | Text and app name, both already there. Renaming already exists and can be undone. |
| **Notarized builds** | High | Small | Low | [99 USD a year](MACOS_DISTRIBUTION.md#moving-to-signed-and-notarized-builds) |
| **Look inside a screenshot**: highlight where the search word is | High | Medium | Low | Storing positions. Vision gives them; today they’re thrown away. |
| **Capture recipes**: one shortcut that captures, tags and files | Medium | Medium | Low | |
| **Suggestions for hiding** emails, keys and card numbers before sharing | High | Medium to large | Medium: missing one is worse than not offering | Positions of text, and drawing on a copy |
| **Finder tags**, both ways | Medium | Medium | Medium: two places can disagree | Writing extended attributes |
| **Any-of rules** and nested conditions in smart collections | Medium | Medium | Low | The search language |
| **Rename many at once** | Medium | Small | Low | |
| **Share menu and Open With** | Medium | Small | Low | `NSSharingServicePicker` |
| **Shortcuts app actions**: capture, search, latest screenshot | Medium | Large | High: App Intents expect Swift, so a second language joins the build | |
| **Finder’s Services menu**: add to Selects | Low | Small | Low | |
| **Tell people about updates**, if they choose | Medium | Small | Low to build, high for trust: it’s the first network request | A decision, made openly |

**On smart names**, one choice has to come first: rename automatically with a way to turn it off, or only suggest. Suggesting is safer to begin with, because a name that changes by itself can break a link or a habit. It should work on the Mac alone, and never rename a file that already has a real name.

**On updates**: “Selects makes no network requests” is simple and can be checked. Any update check, even optional, turns it into “except when”. Notarization should come first.

## Long term: understand what’s in the picture

Text recognition and searching it **already exist**. These go further.

| | Value | Effort | Risk | Depends on |
| --- | --- | --- | --- | --- |
| **Recognize kinds** of screenshots: receipts, code, chats, errors | Medium | Large | High: being wrong is annoying | Simple rules on text and app go a long way before a model is needed |
| **Search by meaning**: “the blue pricing page” | High | Large | High: a model in the download or a newer macOS, memory, languages | A model that runs on the Mac. Keep today’s exact search beside it. |
| **Filing suggestions** learned from what you did before | Medium | Large | Medium | Enough use to learn from |
| **Scrolling capture** | High | Large | High: joining pictures of moving pages is hard to get right | ScreenCaptureKit instead of `screencapture` |
| **Detect data**: links, dates, codes you can click | Medium | Medium | Low | `NSDataDetector`, positions of text |
| **Send to other tools**, such as an issue tracker | Medium | Medium each | Medium: accounts, network, upkeep | A decision about the network promise. The Shortcuts app may do this without it. |
| **Translations** | Medium | Medium | Low | Moving words out of the code |
| **Mac App Store** | Low | Very large | High | [A different app](MACOS_DISTRIBUTION.md#ways-to-distribute-compared) |

## The order that makes sense

```mermaid
flowchart LR
  a["Fix Sweep and<br/>leftover traces"] --> b["Test on real Macs"]
  b --> c["Invite more people"]
  c --> d["Notarize"]
  d --> e["Consider an<br/>update check"]
  p["Store positions<br/>of text"] --> h["Highlight matches"]
  p --> r["Hiding suggestions"]
  p --> dd["Detect data"]
  m["Database migrations"] --> p
  n["Smart names<br/>as suggestions"] --> k["Recognize kinds"]
  k --> s["Filing suggestions"]
```

Migrations come before anything that stores something new. Storing where text was found is one piece of work that makes three features possible.

## Not planned

- **Uploading, share links or accounts.** Plenty of tools do this, and keeping screenshots private is the point of this one.
- **A full annotation editor.** Markup in macOS is good, and Open in Default App gets you there.
- **Video.** A different problem with a different interface.
- **Analytics.** Issues and conversations instead.
- **Cloud AI.** Anything that understands screenshots has to do it on the Mac.
