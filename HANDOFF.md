# AutoFish Native Handoff

Last updated: 2026-12-13

## Status Snapshot

- Repository: `D:\fork\fish-bot`
- Current branch: `release`
- Base commit: `36ca81a`
- Existing release tag: `v0.1.1`
- Release binary: `target\release\autofish-native.exe`
- Binary SHA-256: `4A35473BEDAC21556924D10509EBC7B9E91D4FB12A6309DB931700B1EA7CD6CB`
- Platform: 64-bit Windows 10/11

The project is a pure-Rust native Windows fishing assistant. It does not use JavaScript, Electron, Node, WebView, nut.js, or the original AutoFish installation.

## Current Features

- Material 3-inspired dark UI with dynamic 5-14 character application names.
- Embedded custom fish-hook icon in the EXE, title bar, and taskbar.
- Chinese/English language dropdown with persisted selection; `F2` toggles languages.
- Single-select game process dropdown with executable name, window title, and PID.
- Target window validation and foreground focus before input.
- Drag-to-select Fishing Zone.
- GDI `BitBlt` capture and strongest-red-pixel bobber detection.
- 1250 ms baseline, three-frame bite confirmation, one-second collection delay, and right-click collection.
- Per-profile maximum fish time, loot delay, and Vanilla Shift+right-click behavior.
- Continuous cast/find/detect/collect/recast loop with retry backoff and random rest breaks.
- Double-buffered rendering and Win32 `SendInput` absolute-coordinate input.
- Multi-window selection with independent per-window bot states and serialized foreground switching.
- Per-window Fishing Zone mapping cached across launches; process selection intentionally starts empty.

## Architecture

- `src/main.rs`: Win32 entry point, window creation, icon loading, and message loop.
- `src/app.rs`: UI, settings, localization, process selection, zone selection, and bot state machine.
- `src/capture.rs`: GDI capture, red-pixel selection, and frame difference.
- `src/input.rs`: keyboard and mouse `SendInput` events.
- `src/win32.rs`: minimal Win32/GDI bindings.
- `src/i18n.rs`: Chinese/English text resources.
- `assets/`: ICO, preview PNG, and compiled Windows resource object.
- `tools/generate_icon.ps1`: reproducible icon generator.

Settings are stored in `%APPDATA%\AutoFishNative\settings.ini`.

## Build and Verification

Use the GNU Windows Rust toolchain. Run from the repository root:

```powershell
cargo fmt --check
cargo test --locked
cargo clippy --all-targets -- -D warnings
cargo build --release --locked
```

The last verified build passed 5 tests, formatting, and Clippy. The application has not been exhaustively regression-tested against every supported game profile or DPI configuration.

## Release Automation

`.github/workflows/release.yml` runs whenever code is pushed to `release`.

It installs MinGW, tests and builds the Windows x64 binary, packages the executable with README/LICENSE/icon assets, uploads the artifact, and publishes a GitHub Release tagged `v0.1.<workflow-run-number>`. Release `v0.1.1` already exists.

Do not push unverified work directly to `release`. Use a feature branch, validate the build and in-game behavior, merge, then push the release branch.

## Known Limitations

- Multi-window input is serialized because Windows has one foreground window; bots advance in rapid rotation rather than executing input at the same instant.
- All selected windows share key bindings and game profile, but each window keeps its own normalized Fishing Zone.
- Background capture is still GDI desktop capture after focusing each target; hidden/minimized windows are not supported.
- Chat Zone, Detection Zone, whitelist OCR, Telegram notifications, auto-lure, auto-logout, and timer shutdown are not implemented.
- Exclusive fullscreen may prevent GDI capture; use Windowed or Borderless Windowed mode.
- Bite detection and loot handling still need long-running live-game validation across resolutions and game profiles.
- The current loop intentionally does not send an unconditional `Esc`; that behavior must remain profile-specific if added later.

## Recommended Next Steps

1. Run a long live regression covering repeated catches, missed bites, loot windows, and high-DPI displays.
2. Add a live multi-window regression covering three or more windows, mixed resolutions, and DPI scaling.
3. Add per-window input-backend support or `PrintWindow`/`Windows.Graphics.Capture` for minimized or background windows.
4. Port optional original features one at a time: confirmation clicks, lures, logout/timers, then OCR/whitelist.
5. Add integration tests or deterministic fixtures for multi-bot scheduling, bobber detection, state transitions, and localization.

## Repository Hygiene

- `AGENTS.md` documents contributor conventions.
- Commit `AGENTS.md` and this handoff before the next release.
- Keep `target/` out of commits.
- Never reintroduce JS/Electron/nut.js dependencies, screenshot uploads, telemetry, or Premium/Donate links.
