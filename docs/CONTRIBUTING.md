# Contributing to Selects

Thank you for helping. Selects is young, and reports from real Macs are as useful as code.

## Reporting a problem

Use the [issue form](https://github.com/mariamkhalid01/selects/issues/new/choose). Say what you did, what happened, and which version of Selects and macOS you have, on Apple silicon or Intel. Look at the [known defects](IMPLEMENTATION_AUDIT.md#defects-found) first. Please don’t attach private screenshots or your library file.

For security problems, see [how to report them](SECURITY_AND_PRIVACY.md#reporting-a-problem).

## Changing code

[DEVELOPMENT.md](DEVELOPMENT.md) covers setting up, running, testing and adding a feature. [ARCHITECTURE.md](ARCHITECTURE.md) explains how it fits together. For anything larger than a fix, open an issue first, so nobody builds something that [isn’t planned](ROADMAP.md#not-planned).

Before a pull request:

```bash
npm run typecheck
```

```bash
cargo test -p selects-core
```

```bash
npm run test:e2e
```

- Selects makes no network requests. Please keep it that way.
- Don’t add a setting or a button that does nothing yet.
- Anything that touches files needs a test, and an undo if possible.
- Write interface text in plain sentences, in sentence case.
- Update [FEATURES.md](FEATURES.md) when behavior changes.

## Releasing

See [Publishing a release](MACOS_DISTRIBUTION.md#publishing-a-release).
