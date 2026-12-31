# Working on Selects

## Run it

On a Mac, with Node 22, Rust and the Xcode command line tools:

```bash
npm install
```

```bash
npx tauri dev
```

To work on the interface on any system, with sample screenshots and the real engine:

```bash
demo/run.sh start
```

Then open http://localhost:1420. `demo/run.sh stop` ends it.

## Check it

```bash
npm run typecheck
```

```bash
cargo test -p selects-core
```

```bash
npx playwright install chromium && npm run test:e2e
```

On a Mac, `cargo test -p selects` also tests the Trash, clipboard and text recognition, and `scripts/mac-smoke.sh` launches a built app on a temporary library.

## Before a pull request

- Selects makes no network requests. Please keep it that way.
- Don’t add a setting or a button that does nothing yet.
- Anything that touches files needs a test, and an undo if possible.
- Write interface text in plain sentences, in sentence case.

## Releasing

Set the version in `package.json` and the website, describe it in `CHANGELOG.md`, push, and run the Release workflow from the Actions tab. It builds both DMGs, checks them and publishes them with checksums.
