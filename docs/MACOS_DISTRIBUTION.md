# Distributing Selects on macOS

How to package and publish Selects, what macOS does with the result, and what paying Apple would change.

Two kinds of statement are kept apart:

- **This project**: read from this repository or from the published 0.1.0 files.
- **Apple’s rules**: how macOS works for every app, with a link. Apple changes these; check the link before relying on one. Checked January 2027.

**In short.** Selects can be given away for free, and it is: version 0.1.0 is on GitHub. The price is that every new user has to approve it by hand in System Settings. Removing that step takes an Apple Developer Program membership, 99 USD a year, and no change to the app that we know of.

- [Where the project stands](#where-the-project-stands)
- [Code signing](#code-signing)
- [Notarization](#notarization)
- [Packaging](#packaging)
- [Publishing a release](#publishing-a-release)
- [Permissions and privacy](#permissions-and-privacy)
- [What people go through when installing](#what-people-go-through-when-installing)
- [Ways to distribute, compared](#ways-to-distribute-compared)
- [Moving to signed and notarized builds](#moving-to-signed-and-notarized-builds)
- [Checklists](#checklists)

## Where the project stands

| | Version 0.1.0 | Where it’s set |
| --- | --- | --- |
| Signature | Ad-hoc: no certificate, no name | `"signingIdentity": "-"` in `src-tauri/tauri.conf.json` |
| Hardened runtime | On | Tauri’s default. Confirmed in the published Apple silicon app: its signature flags are `0x10002`, which means ad-hoc plus hardened runtime. |
| Entitlements | None | No entitlements file is configured |
| Sandbox | No | The same |
| Notarized | No | Not possible without a Developer ID certificate |
| DMG signature | None | Tauri doesn’t sign a DMG when the identity is `-` |
| Lowest macOS | 13.0 | `minimumSystemVersion` |
| Builds | One DMG for Apple silicon, one for Intel | `.github/workflows/release.yml` |
| Updates | By hand | No update code |

## Code signing

**What it is.** A signature is a seal over the app’s files. It lets macOS tell whether anything changed after signing and, if a certificate was used, who signed it. It says nothing about whether the app is any good.

| Kind | Names the maker | Cost | Used for |
| --- | --- | --- | --- |
| None | No | Free | Nothing. Apple silicon Macs won’t run an app with no signature at all. |
| **Ad-hoc**, what Selects has | No | Free | Running on any Mac, after approval |
| Apple Development | Yes, for testing | Free Apple Account | Your own devices |
| **Developer ID Application** | Yes | Paid membership | Apps given out outside the App Store |
| Apple Distribution | Yes | Paid membership | The Mac App Store |

**Developer ID Application** is the certificate Selects would need. Only the team’s [Account Holder can create one](https://developer.apple.com/help/account/certificates/create-developer-id-certificates/). Apple’s older issuing certificate [expires on February 1, 2027](https://developer.apple.com/help/account/certificates/replace-developer-id-certificates/), so choose the **G2 Sub-CA** if asked.

**Is a paid membership required?** To give the app away, no. To sign with Developer ID or notarize, yes: [Tauri’s guide](https://v2.tauri.app/distribute/sign/macos/) says that a free account can’t notarize and the app will still show as not verified, and [Apple’s comparison](https://developer.apple.com/support/compare-memberships/) lists distribution under the paid program. The program [costs 99 USD per year](https://developer.apple.com/programs/enroll/), with waivers for some nonprofits, schools and governments.

**What an ad-hoc signature costs the people using Selects:**

1. **They have to approve the app** before it opens the first time.
2. **Permissions can be forgotten after an update.** macOS remembers a permission together with the identity of the app. An ad-hoc identity is different in every build, so a new version can look like a new app. Apple engineers describe this on the [developer forums](https://developer.apple.com/forums/thread/678816). We haven’t tested it from one release of Selects to the next, because there has only been one. Plan for people to allow screen recording again after each update.

The second one isn’t visible on the first day and will annoy people most.

## Notarization

**What it is.** You upload the signed app to Apple. An automated service scans it for malicious code and signing mistakes, usually within minutes, and issues a ticket. It is [not App Review](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution): nobody judges the app.

**Why it matters.** Gatekeeper, the part of macOS that checks downloaded apps on first launch, looks for that ticket. Since macOS 10.15, software signed with Developer ID [must be notarized](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution) to open normally.

**What Apple requires:** a Developer ID certificate (ad-hoc signatures are refused), the hardened runtime, a secure timestamp, and no `get-task-allow` entitlement. Selects already has the hardened runtime and no entitlements. Only the certificate is missing.

**The two tools**, both part of Xcode:

- `notarytool` uploads and reports the result.
- `stapler` attaches the ticket to the app or DMG, so Gatekeeper finds it [even without a network connection](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow).

**Can it be done without paying?** No. This is the one hard limit for a free project.

## Packaging

### Building

On a Mac, with the tools from [DEVELOPMENT.md](DEVELOPMENT.md#setting-up):

```bash
npm ci
```

```bash
npx tauri build
```

`beforeBuildCommand` builds the interface first. Results:

| File | For |
| --- | --- |
| `target/release/bundle/macos/Selects.app` | Running and checking |
| `target/release/bundle/dmg/*.dmg` | Giving to people |

This makes an app for the processor you’re on. For the other, add the target and build again; results are then under `target/<target>/release/`:

```bash
rustup target add x86_64-apple-darwin
```

```bash
npx tauri build --target x86_64-apple-darwin
```

Tauri can also build both in one with `--target universal-apple-darwin`. The project doesn’t do that, and it hasn’t been tried.

If the environment variable `CI` is `true`, Tauri skips arranging the DMG window. The workflow sets `CI: "false"` for that reason.

### The DMG

`bundle.macOS.dmg` in `tauri.conf.json` sets a 640 × 420 window, the background from `src-tauri/dmg/background.png`, and the places of the app and the **Applications shortcut**, which Tauri adds. The background has the instruction to drag, and a line saying that macOS will ask for confirmation. It’s drawn by `node brand/render.mjs`. **Remove that line if builds are ever notarized.**

### Checking the package

Run these on a Mac. The release workflow runs all but the last three.

| Question | Command | Expect |
| --- | --- | --- |
| Is the DMG intact? | `hdiutil verify Selects.dmg` | `is VALID` |
| Is the signature whole? | `codesign --verify --deep --strict Selects.app` | No output |
| Is it for the right processor? | `lipo -archs Selects.app/Contents/MacOS/selects` | `arm64` or `x86_64` |
| Is the shortcut there? | Mount it and run `ls -l /Volumes/Selects` | `Applications -> /Applications` |
| Who signed it, and how? | `codesign -dvv Selects.app` | Today: `Signature=adhoc`, `flags=0x10002(adhoc,runtime)` |
| What will Gatekeeper say? | `spctl -a -vv -t exec Selects.app` | Today: `rejected`. Notarized: `accepted`, `source=Notarized Developer ID` |
| Is the ticket attached? | `xcrun stapler validate Selects.app` | Today: an error. Notarized: `The validate action worked!` |

Then test like a stranger. Send the DMG through a browser, so macOS marks it as downloaded, and open it on a Mac that has never had Selects. An app you built yourself, or copied with `cp`, isn’t marked and shows no warning, which proves nothing.

`scripts/mac-smoke.sh Selects.app` launches a build on a temporary library and checks that it picks up, previews and reads a screenshot.

## Publishing a release

1. Set the version in `package.json`, which is the one the app uses. Run `npm install` to update the lock file. Set it in `Cargo.toml` too, and in `site/public/index.html` where it says `data-version`; the checks fail if the website differs.
2. Add a `## <version>` section to `CHANGELOG.md`. It becomes the release notes.
3. Push to `main` and wait for **Checks** to pass.
4. On GitHub: **Actions**, **Release**, **Run workflow**. This builds both DMGs on GitHub’s Macs, checks them, writes `SHA256SUMS.txt` and publishes release `v<version>`.
5. Download the DMG from the release and install it, as above.

Publishing the same version twice fails, on purpose. Changing `release.yml` on `main` builds and checks without publishing.

**Updates.** People download the new DMG, quit Selects and replace the app. The library is elsewhere and stays. Nothing tells them there is a new version, because the app never connects to the internet. An automatic updater would need network code and a change to the privacy promise; see [ROADMAP.md](ROADMAP.md).

**Checksums** let someone confirm that a download is the file from the release page. They don’t prove who made it, since anyone who could replace the DMG could replace the checksum beside it.

## Permissions and privacy

### How macOS permissions work

macOS keeps a database called TCC (Transparency, Consent and Control). When an app reaches for something protected, macOS pauses it, asks, and remembers. Only the person can change the answer, in System Settings, Privacy & Security. An app can ask; it can’t grant itself anything.

### What Selects uses

| Permission | Needed? | Why | When macOS asks | If refused |
| --- | --- | --- | --- | --- |
| **Screen & System Audio Recording** | For Selects’ own captures | macOS requires it for pictures of other apps’ windows. Selects records no audio; macOS has one switch for both. | The first capture | Captures with Selects fail and the library explains what to turn on. Apple’s shortcuts and everything else keep working. |
| **Desktop, Documents, Downloads folders** | If you watch one, or save captures there. The Desktop is the usual case. | To read and save screenshots | The first time Selects reads the folder | The folder is marked as blocked, with a button to the right settings page. Its screenshots stay in the library but can’t be opened. |
| **Removable volumes** | Only for a folder on an external disk | The same | The same | The same |
| **Accessibility** | Optional | So that Paste next can press ⌘V for you | Only if you click Allow in Settings, Shortcuts | The picture goes on the clipboard and the capture panel asks you to press ⌘V |

**Not used:** Full Disk Access, Input Monitoring, Automation, camera, microphone, contacts, location. Don’t suggest Full Disk Access as a fix; nothing in Selects needs it.

Opening at login needs no permission, but macOS tells people that a login item was added.

### In the configuration

`src-tauri/Info.plist` holds the sentences macOS shows for folders:

| Key | Why |
| --- | --- |
| `NSDesktopFolderUsageDescription` | The default place for screenshots |
| `NSDocumentsFolderUsageDescription`, `NSDownloadsFolderUsageDescription` | Folders people may choose |
| `NSRemovableVolumesUsageDescription` | External disks |

Screen recording and Accessibility have no such key. `NSNetworkVolumesUsageDescription` isn’t set, so the question about a folder on a network drive would come without a reason. That’s worth adding.

**Entitlements:** none, and we found nothing that needs one. The hardened runtime restricts things like loading foreign code and sending Apple events, and Selects does neither.

### When a permission is refused, removed or forgotten

- **macOS doesn’t ask twice.** After a refusal it has to be turned on in System Settings. Selects links to the right page.
- **Screen recording starts working after the app is reopened.**
- **Folder access** is noticed within a minute, as Selects rescans at least that often.
- **Removing Accessibility** takes effect at once: each paste checks it.
- **After an update**, the switch can look on while nothing works, because it belongs to the previous build. Select Selects in the list, remove it with the minus button, and allow it again.
- **macOS 15 and later** remind people [about once a month](https://www.macrumors.com/2024/08/15/macos-sequoia-screen-recording-app-permissions/) that an app can record the screen. We haven’t checked whether this happens with Selects.

To see a first run again while developing, this forgets every permission for Selects on your Mac:

```bash
tccutil reset All app.selects.mac
```

## What people go through when installing

This is the experience with 0.1.0. The version for users is [INSTALL.md](INSTALL.md).

1. **Download** the DMG for their processor.
2. **Open** it and **drag** Selects onto Applications.
3. **Launch** it from Applications. macOS says Apple could not verify that Selects is free of malware, and offers **Done** and **Move to Trash**.
4. Click **Done**, open **System Settings**, **Privacy & Security**, scroll down, and click **Open Anyway**. Confirm with a password or Touch ID. The button is there for [about an hour](https://support.apple.com/guide/mac-help/mh40616/mac) after the attempt.
5. **Welcome** asks where screenshots are. macOS asks for access to that folder.
6. **The first capture** asks for screen recording, and the app has to be reopened.

On macOS 13 and 14, Control-clicking the app and choosing Open also worked. Apple [removed that in macOS 15](https://developer.apple.com/news/?id=saqachfa).

**Be honest about step 4.** Apple calls overriding this check [the most common way a Mac gets infected](https://support.apple.com/guide/mac-help/mh40616/mac). The instructions should say plainly why the warning appears, let people decide, and offer them the source and checksums. Don’t tell people to turn off Gatekeeper or to remove the download mark in Terminal. Both work, and both teach a habit that will hurt them with some other app.

### Troubleshooting

| What they see | What to do |
| --- | --- |
| “Apple could not verify…” | Expected. Step 4. |
| No Open Anyway button | Open the app again, then look within the hour. On a managed Mac, an administrator may have turned it off. |
| “Selects is damaged and can’t be opened” | The download is incomplete or changed. Compare the checksum and download again. Don’t work around it. |
| “You can’t use this version” or nothing happens | Check macOS 13 or later, and the right DMG. The Apple silicon app can’t run on Intel. |
| Opens, but captures do nothing | Screen recording: remove, allow again, reopen |
| “Can’t read Desktop” in the sidebar | Privacy & Security, Files & Folders |
| A shortcut does nothing | Settings, Shortcuts shows which are taken by another app |
| ⇧⌘4 pictures arrive late | Turn on Instant ⇧⌘3 and ⇧⌘4 |

## Ways to distribute, compared

| | Ad-hoc DMG (today) | Developer ID, not notarized | Developer ID and notarized | Mac App Store |
| --- | --- | --- | --- | --- |
| **Cost** | Free | 99 USD a year | 99 USD a year | 99 USD a year |
| **First launch** | Blocked until approved in System Settings | The same | One ordinary “downloaded from the internet” question | No question |
| **Permissions after an update** | Likely forgotten | Kept | Kept | Kept |
| **What people can trust** | Source and checksums | A name | A name, and a malware scan by Apple. Apple can revoke it. | App Review and the sandbox |
| **Updates** | By hand | By hand, or an updater | By hand, or an updater | Automatic |
| **Work for Selects** | None | Certificate and secrets | The same, plus credentials for notarization | A different app in important ways |
| **Verdict** | Right for now | Pointless: pay, and keep the warning | **The one to aim for** | Not realistic |

**Why not the App Store.** It [requires the sandbox](https://developer.apple.com/documentation/security/app-sandbox) and [only public APIs](https://developer.apple.com/app-store/review/guidelines/). Selects uses `macOSPrivateApi` for its transparent window, runs `screencapture`, changes the settings of another program with `defaults`, and presses keys in other apps. Capture would have to be rebuilt on ScreenCaptureKit, folder access on security-scoped bookmarks, and some features dropped.

**Worth testing for free: a self-signed certificate.** Signing every build with the same certificate you made yourself gives the app a stable identity, so permissions might survive updates. It wouldn’t change the first-launch warning. This is a suggestion. It hasn’t been tried here, and the private key would need the same care as a real one.

## Moving to signed and notarized builds

Nobody has run these steps for Selects. They come from Tauri’s documentation and from the source of the Tauri version this project uses.

**1. Join** the Apple Developer Program, create a *Developer ID Application* certificate, and install it on your Mac. Find its exact name:

```bash
security find-identity -v -p codesigning
```

**2. Try it locally.** The variables below override the configuration, so no file changes. Use an [app-specific password](https://support.apple.com/102654), not your real one.

```bash
export APPLE_SIGNING_IDENTITY="Developer ID Application: Your Name (TEAMID)"
```

```bash
export APPLE_ID="you@example.com" APPLE_PASSWORD="app-specific-password" APPLE_TEAM_ID="TEAMID"
```

```bash
npx tauri build
```

Tauri signs the app, uploads it, waits, staples the ticket to the app, and then makes and signs the DMG. **If the credentials are missing it only prints a warning and carries on**, so always finish with the `spctl` and `stapler` checks above.

**3. Notarize the DMG as well** if you want the container to carry a ticket. Tauri notarizes the app inside, which is what matters at launch.

```bash
xcrun notarytool store-credentials "selects" --apple-id "you@example.com" --team-id "TEAMID"
```

```bash
xcrun notarytool submit Selects.dmg --keychain-profile "selects" --wait
```

```bash
xcrun stapler staple Selects.dmg
```

If it’s refused, `xcrun notarytool log <submission id> --keychain-profile "selects"` says why.

**4. Add it to the workflow.** Store these as repository secrets, and pass them to the Build step of `release.yml`:

| Secret | Holds |
| --- | --- |
| `APPLE_CERTIFICATE` | The certificate with its private key, exported as `.p12`, in base64 |
| `APPLE_CERTIFICATE_PASSWORD` | The password chosen when exporting |
| `APPLE_SIGNING_IDENTITY` | The full name from step 1. Required: otherwise Tauri compares the certificate with `-` from the configuration and stops. |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | As in step 2. An App Store Connect API key works too. |

Add the secrets before changing the workflow. A secret that doesn’t exist arrives as an empty value, which Tauri treats as a broken certificate. Never commit a certificate, key or password.

**5. Clean up.** Shorten `INSTALL.md`, take the line out of the DMG background, and add `spctl` and `stapler` to the workflow’s checks. People who have 0.1.0 will have to allow permissions once more, since the identity changes.

## Checklists

**Every release**

- [ ] Checks pass on `main`
- [ ] Version and changelog updated
- [ ] Release workflow finished
- [ ] Downloaded with a browser and installed on a Mac without Selects
- [ ] Installed over the previous version: library intact, capture works
- [ ] Each permission refused once, then allowed
- [ ] The Intel build opened on an Intel Mac

**Before recommending Selects to many people**

- [ ] The [blockers in the audit](IMPLEMENTATION_AUDIT.md#what-stands-in-the-way-of-distribution) are dealt with
- [ ] Someone who has never seen it has installed it from `INSTALL.md` alone
