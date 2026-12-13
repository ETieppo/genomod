<p align="center">
  <img src="assets/logo.png" alt="Geno Mod logo" width="160">
</p>

<h1 align="center">Geno Mod</h1>

<p align="center">A desktop mod manager for Steam games, with a built-in BepInEx config editor.</p>

## Features

- **Steam library**: finds your installed Steam games automatically.
- **Enable or disable mods**: turns plugin files on and off by renaming them with a configurable suffix (`.disabled` by default), never deleting anything. Mods that are folders are toggled as a whole.
- **Install mods**: drag and drop plugin files, folders or `.zip` archives onto the window, or use the file and folder pickers. The app refuses to overwrite a mod that is already installed.
- **Remove mods**: sends mods to the system trash after a confirmation.
- **Config editor**: edits BepInEx `.cfg` files with typed controls (toggles, bounded numbers, choices, flags), descriptions and reset-to-default. Saving rewrites only the lines you changed, keeps line endings, and refuses to overwrite a file that changed on disk.
- **Mod to config**: jumps from a mod to its config file, matched by the plugin GUID in the DLL or by file name.
- **Game log**: shows an "Open log" notification when the game starts a new run.
- **Run, rerun and stop**: starts the selected game through Steam (so its launch options, such as a BepInEx script, still apply), restarts it to reload mods, or closes it.
- **Per-game profiles**: the mods folder, config folder, log path, plugin extension and disabled suffix can be set per game. BepInEx defaults are used out of the box.

## Requirements

- [Rust](https://rustup.rs) 1.85 or newer (edition 2024).
- On Linux, file dialogs use the XDG desktop portal (`xdg-desktop-portal` with a backend such as `xdg-desktop-portal-gtk`). No other system development packages are needed to build.

## Build and run

```sh
cargo run --release
```

The binary is written to `target/release/genmod` (`genmod.exe` on Windows).

## On mac
```
bash xattr -dr com.apple.quarantine "/Applications/Geno Mod.app"
```

## Settings

Settings are stored in `genmod/settings.toml` inside the config directory:

| OS            | Path                                   |
| ------------- | -------------------------------------- |
| Linux, macOS  | `~/.config/genmod/settings.toml`  |
| Windows       | `%APPDATA%\genmod\settings.toml`  |

On Linux and macOS, `$XDG_CONFIG_HOME` is used instead of `~/.config` when it is set to an absolute path.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).
