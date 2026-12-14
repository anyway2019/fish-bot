# Repository Guidelines

## Project Structure & Module Organization

This repository is a pure-Rust Windows application.

- `src/main.rs`: Win32 entry point, window creation, and message loop.
- `src/app.rs`: Material 3 UI, localization state, process selection, and fishing loop.
- `src/capture.rs`: GDI screen capture, strongest-red-pixel search, and frame comparison.
- `src/input.rs`: Win32 `SendInput` keyboard and mouse events.
- `src/win32.rs`: Minimal Win32/GDI API bindings.
- `src/i18n.rs`: Chinese/English translations.
- `assets/`: application icon and compiled Windows resource object.
- `tools/mingw/lib/`: bundled Win32 import libraries used by the GNU linker.
- `.github/workflows/release.yml`: automated build and GitHub Release publishing.

## Build, Test, and Development Commands

Use the GNU Windows toolchain; the MSVC toolchain is not configured for this project.

```powershell
cargo test --locked
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo build --release --locked
cargo run --release
```

`build.rs` links the libraries in `tools/mingw/lib` and `assets/autofish_res.o`. Regenerate the icon with `powershell -ExecutionPolicy Bypass -File tools/generate_icon.ps1`; use `windres app.rc -O coff -o assets/autofish_res.o` when the ICO changes.

## Coding Style & Naming Conventions

Follow `rustfmt` with 4-space indentation. Use `snake_case` for functions and variables, `PascalCase` for types, and `SCREAMING_SNAKE_CASE` for constants. Keep `unsafe` blocks tightly scoped and document Win32 ABI or pointer assumptions. Route every visible UI string through `Text` and `tr()`. Preserve the dependency-free, pure-Rust architecture.

## Testing Guidelines

Tests use Rust's built-in test framework and live in module-level `#[cfg(test)]` blocks. Name tests as descriptive `snake_case` sentences, such as `most_red_pixel_is_selected_instead_of_centroid`. Add tests for parsing, detection, state transitions, and localization changes. Run `cargo test --locked`, formatting, and Clippy before submitting changes. Manually verify UI, capture, and input changes on Windows; automated tests do not exercise a live game window.

## Commit & Pull Request Guidelines

History currently contains an initial implementation commit, so use clear imperative prefixes such as `feat:`, `fix:`, `docs:`, and `ci:`. Pull requests should describe behavior changes, list verification commands, link related issues, and include before/after screenshots for UI changes. Note any game profile, DPI, or window-mode testing performed. Do not commit `target/`.

Pushes to the `release` branch automatically build a Windows x64 ZIP and publish a GitHub Release. Keep unfinished work on feature branches and merge only verified changes into `release`.

## Security & Configuration

Do not add telemetry, screenshot uploads, web content, Premium/Donate links, or external runtimes. Settings persist in `%APPDATA%\AutoFishNative\settings.ini`. Keep unsafe Win32 code limited to platform wrappers.
