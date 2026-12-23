# RGB Nexus Studio

Studio is the Slint edition for macOS and Windows. It has a separate [Cargo manifest](../studio/Cargo.toml) and lockfile. The root Cargo project still builds the original Win32 app and bridge, and the original AppKit package still uses the Rust static library.

## Choose a package

- **macOS:** the universal Studio package installs RGB Nexus Studio.app in Applications. Close the original RGB Nexus first. This build is ad-hoc signed, not notarized. macOS may require Input Monitoring for your keyboard and microphone permission for a chosen audio input.
- **Windows per-user installer or portable ZIP:** includes the bridge. Studio uses a running bridge or starts its adjacent copy. Neither package installs system services. Extract the entire ZIP, not just the executable.
- **Windows game setup:** installs the bridge, game broker and login tasks with administrator privileges. Only one machine-wide edition can own the service and tasks. If the original is already installed, you can instead use per-user Studio with the original broker. Quit the original tray app first, including after login; closing its window is not the same as quitting.

On Windows the shared profile, marketplace cache and output settings are in `%LOCALAPPDATA%\RgbHub`. On macOS they are in `~/Library/Application Support/RgbHub`. If Studio has no profile, it reads the original Mac app’s saved effect, brightness, speed and output choices without writing back to AppKit preferences. Both Mac editions use the same device settings. Run one controller at a time.

## Controls

- **Lighting:** choose a card or star it, combine type, source and favorite filters, use the arrows or scroll to page, and press Space to pause. Hover previews native effects. Select Solid for the palette. Click the keyboard to send a tap to a script. Script controls load from the verified effect metadata.
- **Layout:** search models or keyboard legends by name or code. Drag keys; Control-click (also Command-click on Mac) changes the selection. Snap, align rows or columns, or reset the current model. Other models retain their offsets.
- **Inputs / Games:** the Windows bridge arbitrates game integrations ahead of WLED, then the desktop effect. WLED accepts DRGB on loopback UDP port 21324, 87 LEDs. With no signal the desktop resumes. The Windows SDKs and Acer, ASUS ROG and MSI laptop integrations are unavailable on Mac. Audio effects use Windows playback loopback; on Mac choose **Audio input** and select an explicitly routed virtual audio device or microphone. Off is the default. No microphone fallback. Before a selection is saved, the optional `RGB_NEXUS_LOOPBACK_DEVICE` environment variable selects a unique, exact device name.
- **Outputs:** select the group and Show all to see disabled or disconnected devices. The gear opens device settings, brightness, rate and canvas mapping. Region values are percentages. USB enablement requires detection. Device passwords and tokens stay in the local output configuration.
- **Marketplace:** search by title or repository, filter by source, audio or installed status, inspect the source, install or retry, then select the installed effect in Lighting. **Download all (N)** installs the N compatible, uninstalled matches across every page. Changing filters does not change a running batch. Cancel stops after the current effect; failures can be retried. Removing the active script returns to a native effect. Downloads are digest-checked and render-tested before installation.
- **Settings:** language, profile import/export, About and Quit. Studio exports Windows v1 profile backups and accepts both Windows and original macOS v1 backups. Mac speeds above 3× are capped at the Windows maximum. Import asks before replacement. Backups exclude device connections, audio source and plugin files; a missing selected script falls back to a native effect.
- Closing or pressing Escape keeps lighting active. Reopen, pause, advance or quit from the tray or menu bar. Launch with `--tray` or `--marketplace` for direct entry.

## Build and verify

Run from the repository root with Rust installed:

```sh
cargo run --locked --manifest-path studio/Cargo.toml
cargo test --locked --manifest-path studio/Cargo.toml
cargo run --locked --manifest-path studio/Cargo.toml -- --self-test
cargo run --locked --manifest-path studio/Cargo.toml -- --smoke-window
```

The self-test uses Slint's software renderer, dispatches navigation clicks, renders all six tabs and an output form, exercises picker search, and probes the bundled script. Set `NEXUS_SCREENSHOTS` to an existing directory to save PNGs. The window smoke test briefly opens, hides, restores and exits without starting output workers. Run it with both editions closed. For an opt-in online sample audit use `cargo test --locked --manifest-path studio/Cargo.toml online_workflows -- --ignored --nocapture`. The test uses a disposable cache.

- macOS with Xcode and both Rust targets: `bash installer/mac/build.sh --studio`; omit the flag for AppKit.
- Windows x64 with MSVC, Windows SDK and Inno Setup: `./installer/build.ps1 -Studio`. Add `-GameIntegration` for the extra service installer (requires the .NET 10 SDK under `service/.tools`, as in CI). Omit both flags for Win32. The [Windows CI workflow](../.github/workflows/installer.yml) checks package contents, install, self-test and uninstall on a clean worker.
- Cross-check on macOS with Zig, LLVM and the Rust GNU Windows target: `bash studio/tools/check-windows.sh --locked`. Set `STUDIO_WINDOWS_BUILD=1` and add `--release` to link a Windows executable. This does not substitute for a native SDK, device, game or upgrade test.

The [Windows layout and actions](../src/bin/desktop/ui.rs) are shared with [Slint](../studio/src/window.rs) through a retained scene model. Rendering updates only changed rows, reuses unchanged thumbnail handles, and drops the scene while hidden. The effect engine and hardware threads run separately from the UI; the script renderer and audio capture start on demand.
