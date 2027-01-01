# Installing Selects

You need macOS 13 or later.

1. Download the DMG for your Mac from the [latest release](https://github.com/mariamkhalid01/selects/releases/latest). Apple M1 or later: `Selects-Apple-silicon.dmg`. Intel processor: `Selects-Intel.dmg`. Apple menu, then About This Mac, tells you which you have.
2. Open it and drag Selects onto Applications.
3. Open Selects from Applications.

## The warning on first launch

macOS will say that Apple could not verify Selects. That is expected. Verification needs a paid Apple Developer account, which this project doesn’t have. The warning means that Apple hasn’t checked the app, not that something was found.

If you decide to trust it:

1. Click **Done** in the warning.
2. Open **System Settings**, then **Privacy & Security**, and scroll down to the message about Selects.
3. Click **Open Anyway** and confirm with your password or Touch ID. The button is shown for about an hour after you tried to open the app.

You do this once per version. You don’t need Terminal, and don’t turn off Gatekeeper.

## Checking your download

Each release lists SHA-256 checksums. To compare, run this and look for the same value on the release page:

```bash
shasum -a 256 ~/Downloads/Selects-Apple-silicon.dmg
```

You can also [build Selects yourself](DEVELOPMENT.md#building).

## Permissions

- **Screen recording** is needed for capturing with Selects’ own shortcuts. macOS asks the first time. Apple’s ⇧⌘3 and ⇧⌘4 work without it.
- **Accessibility** is optional. It lets “Paste next” press ⌘V for you.
- **Desktop, Documents or Downloads**: macOS asks when Selects first reads a folder there.

Because Selects isn’t signed with a developer certificate, macOS can treat a new version as a different app and forget these permissions. If capturing stops working after an update, the switch can look on and still not count. To fix it:

1. Choose **Quit Selects** from its menu bar icon. Closing the window isn’t enough.
2. Open Terminal and run the line below. It only forgets this one permission.
3. Open Selects, press ⌥⌘4, and allow it when macOS asks.
4. Quit and open Selects once more.

```bash
tccutil reset ScreenCapture app.selects.mac
```

After 0.1.2, **Reset and restart** in Settings, Privacy does the first two steps for you.

## Updating

Selects doesn’t check for updates by itself. “Check for updates” opens the releases page. Quit Selects and replace the app; your library is kept.

## Removing

1. In Settings, General, turn off **Open at login** if you turned it on. Otherwise a small file stays behind in `~/Library/LaunchAgents`, called `Selects.plist`.
2. If you turned on **Instant ⇧⌘3 and ⇧⌘4**, turn it off to get Apple’s corner preview back. That’s a setting of macOS and doesn’t go away with the app.
3. Quit Selects and move it to the Trash.
4. To remove its library too, delete `~/Library/Application Support/app.selects.mac` and `~/Library/Caches/app.selects.mac`. This includes the text and previews it kept. There may also be a small `app.selects.mac` folder in `~/Library/WebKit`.

Your screenshots aren’t touched.
