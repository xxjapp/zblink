# zblink

zblink is a fork of [Zed](https://github.com/zed-industries/zed) for people who want a plain, quiet code editor on Windows: no AI, no account, no telemetry. Opening files quickly is the main goal of its development.

It is an independent project, not affiliated with or endorsed by Zed Industries.

## Differences from Zed

| Area | zblink |
|---|---|
| AI | Turned off, and cannot be turned on from the settings |
| Account and collaboration | Sign-in, collaboration and call buttons are hidden by default |
| Telemetry | Usage data and crash reports are off by default |
| Updates | Never checks Zed's update server; new versions are built from source |
| Downloads | Does not install the HTML extension or Prettier on its own |
| Coexistence | Uses its own settings, data and app identity, so it runs side by side with Zed |
| Appearance | Own name, icons, welcome page and About window |

Everything else follows Zed, and upstream changes are merged regularly. [Zed's documentation](https://zed.dev/docs) applies apart from the points above.

On Windows, settings are in `%APPDATA%\zblink` and data is in `%LOCALAPPDATA%\zblink`.

## Installation

There are no prebuilt releases yet. Follow the upstream guide to set up the build environment, then build from this repository:

- [Windows](./docs/src/development/windows.md) (the main platform)
- [Linux](./docs/src/development/linux.md) (used for development and tests)
- [macOS](./docs/src/development/macos.md) (not tested)

```sh
cargo run --release
```

## Issues

Please report problems with zblink in [this repository](https://github.com/xxjapp/zblink/issues), not to Zed. If a problem also occurs in Zed itself, report it [upstream](https://github.com/zed-industries/zed/issues).

## License

Same as Zed: primarily GPL-3.0-or-later, with Apache-2.0 components where marked. See [LICENSE-GPL](./LICENSE-GPL) and [LICENSE-APACHE](./LICENSE-APACHE).

zblink is based on Zed, Copyright 2022 - 2025 Zed Industries, Inc.
