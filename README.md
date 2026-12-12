<p align="center">
  <img src="assets/logo.png" alt="Mod Toggler logo" width="160">
</p>

<h1 align="center">Mod Toggler</h1>

<p align="center">A desktop mod manager for Steam games, with a built-in BepInEx config editor.</p>

## Features

- **Steam library**: finds your installed Steam games automatically.
- **Enable or disable mods**: turns plugin files on and off by renaming them with a configurable suffix (`.disabled` by default), never deleting anything. Mods that are folders are toggled as a whole.
- **Install mods**: drag and drop plugin files, folders or `.zip` archives onto the window, or use the file and folder pickers. The app refuses to overwrite a mod that is already installed.
- **Remove mods**: sends mods to the system trash after a confirmation.
- **Config editor**: edits BepInEx `.cfg` files with typed controls (toggles, bounded numbers, choices, flags), descriptions and reset-to-default. Saving rewrites only the lines you changed, keeps line endings, and refuses to overwrite a file that changed on disk.
- **Mod to config**: jumps from a mod to its config file, matched by the plugin GUID in the DLL or by file name.
- **Game log**: shows an "Open log" notification when the game starts a new run.
- **Per-game profiles**: the mods folder, config folder, log path, plugin extension and disabled suffix can be set per game. BepInEx defaults are used out of the box.

## Requirements

- [Rust](https://rustup.rs) 1.85 or newer (edition 2024).
- On Linux, file dialogs use the XDG desktop portal (`xdg-desktop-portal` with a backend such as `xdg-desktop-portal-gtk`). No other system development packages are needed to build.

## Build and run

```sh
cargo run --release
```

The binary is written to `target/release/mod_toggler` (`mod_toggler.exe` on Windows).

## Settings

Settings are stored in `mod_toggler/settings.toml` inside the OS config directory:

| OS      | Path                                                        |
| ------- | ----------------------------------------------------------- |
| Linux   | `~/.config/mod_toggler/settings.toml`                       |
| macOS   | `~/Library/Application Support/mod_toggler/settings.toml`   |
| Windows | `%APPDATA%\mod_toggler\settings.toml`                       |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).
