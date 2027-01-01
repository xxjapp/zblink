# zblink

A plain, quiet code editor for Windows: no AI, no account, no telemetry. Opening files quickly is the main goal of its development.

zblink is an independent fork of [Zed](https://github.com/zed-industries/zed).

## What is different

| Area | Change from upstream |
|---|---|
| Closing the last window | On Windows, zblink keeps running in the background, so the next window opens much faster. It does not start with Windows. Run `zblink --quit` to exit, or set `"on_last_window_closed": "quit_app"` to turn this off |
| AI | Turned off, and cannot be turned on from the settings |
| Account and collaboration | Sign-in, collaboration and call buttons are hidden by default |
| Telemetry | Usage data and crash reports are off by default |
| Updates | No update checks; new versions are built from source |
| Extensions and formatting | The HTML extension is not installed automatically. Built-in Prettier formatting is off by default |
| Coexistence | Separate settings, data and app identity, so both editors can run side by side |
| Appearance | Own name, icons, welcome page and About window |

For everyday editing features, see the [upstream documentation](https://zed.dev/docs). Parts of it, such as installation, updates and the command-line tool, do not apply to zblink.

On Windows, settings are in `%APPDATA%\zblink` and data is in `%LOCALAPPDATA%\zblink`.

## Installation

There are no prebuilt releases yet. To build from source:

1. Clone this repository:

   ```sh
   git clone https://github.com/xxjapp/zblink.git
   cd zblink
   ```

2. Install the dependencies for your platform. Follow only the "Dependencies" section of these upstream guides, because their other steps are for Zed itself:
   - [Windows](./docs/src/development/windows.md#dependencies) (the main platform). Skip the PostgreSQL notes, which are not needed for the editor.
   - [Linux](./docs/src/development/linux.md#dependencies) (used for development and tests)
   - [macOS](./docs/src/development/macos.md#dependencies) (not tested)

3. Build and run:

   ```sh
   cargo run --release
   ```

## Issues

Please report problems in [this repository](https://github.com/xxjapp/zblink/issues), not upstream.

## License

Primarily GPL-3.0-or-later, with Apache-2.0 components where marked. See [LICENSE-GPL](./LICENSE-GPL) and [LICENSE-APACHE](./LICENSE-APACHE).
