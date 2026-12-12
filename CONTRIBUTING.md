# Contributing

## Setup

Install [Rust](https://rustup.rs) 1.85 or newer (edition 2024), then run the app with:

```sh
cargo run
```

## Checks

Run these before opening a pull request:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Continuous integration (`.github/workflows/ci.yml`) runs the same checks and a release build on Linux, macOS and Windows, and uploads each packaged binary as a workflow artifact. A pull request must pass on all three.

## Releases

Pushing a tag that starts with `v` (for example `v0.1.0`, matching the version in `Cargo.toml`) runs the same pipeline and then publishes a GitHub Release with `genmod-linux-x86_64.tar.gz`, `genmod-macos-arm64.dmg` (holding the `Geno Mod.app` bundle) and `genmod-windows-x86_64.zip` attached.

## Project layout

The code is organized in vertical slices:

- `src/core`: shared pieces (errors, settings, session, theme, widgets, filesystem helpers).
- `src/mods`: one self-contained folder per feature (`library`, `mod_list`, `upload`, `configurator`, `profile`, `game_log`, `splash`). A feature can be removed by deleting its folder and its `mod` declaration, so features never import each other; shared logic goes in `core`.

Inside a feature, files with the same name have the same job: `render.rs` draws the UI, `service.rs` holds the logic, `state.rs` holds UI state.

## Tests

Tests sit next to the code they cover as `<file>_tests.rs` and are declared with `#[cfg(test)]` in the module's `mod.rs`. Shared test helpers live in `src/core/test_support.rs`. Tests that touch the filesystem use a temporary directory from `tempfile`.

## Commit messages

Commits follow [Conventional Commits](https://www.conventionalcommits.org): `feat:`, `fix:`, `test:`, `ci:`, `docs:`, `refactor:`.
