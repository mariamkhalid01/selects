# Privacy

Selects makes no network requests: no accounts, analytics, crash reports or automatic update checks. Links you click open in your browser.

- **It reads** images in the folders you choose to watch.
- **It stores** file names, dates, sizes, tags, collections and recognized text in a database in `~/Library/Application Support/app.selects.mac`, and small previews in `~/Library/Caches/app.selects.mac`. Selects doesn’t encrypt these.
- **Text recognition** runs on your Mac, using Apple’s Vision framework. You can turn it off, which also removes the text already found.
- **The clipboard** gets each new screenshot, so other apps can read it, and Universal Clipboard may share it with your other Apple devices. You can turn this off.
- **After you delete a screenshot**, its preview and text are removed from the library. Its name and tags stay for 30 days in case the file comes back, and a backup of the library can hold the text until the next one is made. In version 0.1.0 the text stayed for those 30 days, and the preview until you pressed Rebuild in Settings, General.

The [full version](SECURITY_AND_PRIVACY.md) explains how we know, and what else to consider.
