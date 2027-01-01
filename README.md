# zblink

A plain, quiet code editor for Windows: no AI, no account, no telemetry. Opening files quickly is the main goal of its development.

zblink is an independent fork of [Zed](https://github.com/zed-industries/zed) and regularly merges upstream changes.

## What is different

| Area | Change from upstream |
|---|---|
| AI | Turned off, and cannot be turned on from the settings |
| Account and collaboration | Sign-in, collaboration and call buttons are hidden by default |
| Telemetry | Usage data and crash reports are off by default |
| Updates | No update checks; new versions are built from source |
| Downloads | The HTML extension and Prettier are not installed automatically |
| Coexistence | Separate settings, data and app identity, so both editors can run side by side |
| Appearance | Own name, icons, welcome page and About window |

Everything else works as described in the [upstream documentation](https://zed.dev/docs).

On Windows, settings are in `%APPDATA%\zblink` and data is in `%LOCALAPPDATA%\zblink`.

## Installation

There are no prebuilt releases yet. Set up the build environment, then build from this repository:

- [Windows](./docs/src/development/windows.md) (the main platform)
- [Linux](./docs/src/development/linux.md) (used for development and tests)
- [macOS](./docs/src/development/macos.md) (not tested)

```sh
cargo run --release
```

## Issues

Please report problems in [this repository](https://github.com/xxjapp/zblink/issues), not upstream.

## License

Primarily GPL-3.0-or-later, with Apache-2.0 components where marked. See [LICENSE-GPL](./LICENSE-GPL) and [LICENSE-APACHE](./LICENSE-APACHE).

Based on Zed, Copyright 2022 - 2025 Zed Industries, Inc. Not affiliated with or endorsed by Zed Industries.
