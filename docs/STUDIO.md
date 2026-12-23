# RGB Nexus Studio

[Studio](../studio/) is the default application in the [Cargo workspace](../Cargo.toml). The desktop UI, effect library and script renderer run on both macOS and Windows. The core library provides hardware output, and Windows uses a separate bridge process.

## Choose a package

- **macOS:** the universal Studio package installs RGB Nexus Studio.app in Applications. This build is ad-hoc signed, not notarized. macOS may require Input Monitoring for your keyboard and microphone permission for a chosen audio input.
- **Windows per-user installer or portable ZIP:** includes the bridge. Studio uses a running bridge or starts its adjacent copy. Neither package installs system services. Extract the entire ZIP, not just the executable.
- **Windows game setup:** installs the bridge, game broker and login tasks with administrator privileges. Only one installation can own the service and tasks. A per-user installation can reuse an existing broker.

On Windows the shared profile, marketplace cache and output settings are in `%LOCALAPPDATA%\RgbHub`. On macOS they are in `~/Library/Application Support/RgbHub`. Run one controller at a time.

## Controls

- **Lighting:** choose a card or star it, combine type, source and favorite filters, use the arrows or scroll to page, and press Space to pause. Hover previews native effects. Select Solid for the palette. Click the keyboard to send a tap to a script. Script controls load from the verified effect metadata.
- **Layout:** search models or keyboard legends by name or code. Drag keys; Control-click (also Command-click on Mac) changes the selection. Snap, align rows or columns, or reset the current model. Other models retain their offsets.
- **Inputs / Games:** the Windows bridge arbitrates game integrations ahead of WLED, then the desktop effect. WLED accepts DRGB on loopback UDP port 21324, 87 LEDs. With no signal the desktop resumes. The Windows SDKs and Acer, ASUS ROG and MSI laptop integrations are unavailable on Mac. Audio effects use Windows playback loopback; on Mac choose **Audio input** and select an explicitly routed virtual audio device or microphone. Off is the default. No microphone fallback. Before a selection is saved, the optional `RGB_NEXUS_LOOPBACK_DEVICE` environment variable selects a unique, exact device name.
- **Outputs:** select the group and Show all to see disabled or disconnected devices. The gear opens device settings, brightness, rate and canvas mapping. Region values are percentages. USB enablement requires detection. Device passwords and tokens stay in the local output configuration.
- **Marketplace:** search by title or repository, filter by source, audio or installed status, inspect the source, install or retry, then select the installed effect in Lighting. **Download all (N)** installs the N compatible, uninstalled matches across every page. Changing filters does not change a running batch. Cancel stops after the current effect; failures can be retried. Removing the active script returns to a native effect. Downloads are digest-checked and render-tested before installation.
- **Settings:** language, profile import/export, About and Quit. Studio profile backups work across both platforms. Import asks before replacement. Backups exclude device connections, audio source and plugin files; a missing selected script falls back to a native effect.
- Closing or pressing Escape keeps lighting active. Reopen, pause, advance or quit from the tray or menu bar. Launch with `--tray` or `--marketplace` for direct entry.

### Keyboard detection and calibration

**Layout** distinguishes the device model from the keyboard language. New profiles automatically follow a single recognized keyboard. Older profiles retain their saved model. Choose a template manually to override detection, or **Use detected model** to follow a recognized device again. If several keyboards are present, click the device name to cycle through them. The template is shared; LED assignments are per attachment. Search for **ISO 105** for the extra key beside left Shift.

With Studio controlling the lights, select **Calibrate LEDs**, click a key, then use the arrows to find the blinking LED. Confirm or swap, or press Escape to cancel the current test. See [addressing and recovery](OUTPUTS.md#keyboard-addressing-and-calibration) for device support, duplicate units and legacy mode.

![Calibration on a simulated ISO keyboard](screenshots/calibration.png)

### Live diagnostics

Open **Outputs → Diagnostics**. Select Diagnostics again to return to the device controls. Use the arrows to page through more than six interfaces.

![Diagnostics with simulated HID, UDP and disconnected outputs](screenshots/diagnostics.png)

- **Render** measures the Studio frame loop, or the actual script renderer when a script supplies the image. **Send** measures successful submissions to the Windows pipe or the in-process Mac output. The bridge card distinguishes status reachability, the submission channel and the winning source. A game can win while Studio keeps submitting frames.
- Each row is an output worker, not a keyboard model. Its session number distinguishes interfaces of the same family. **Channel open** on UDP/serial means the local transport is open, not that the remote light has confirmed receipt. A solid color can show zero write FPS and an old last write on a healthy device.
- FPS uses a trailing two-second window. p50 and p95 are the median and 95th percentile of up to 128 recent samples. Output delay starts when a changed frame wins at the bridge and ends when the driver write returns, not when the LED lights up. Repeated keepalives count as writes but do not add latency samples. A dash means no sample.
- **Replaced** counts changes superseded before that worker could read them, not identical frames or lower-priority sources. Errors count failed worker sessions including open failures. Reconnects count successful reopens, including settings changes, on the same interface path or network output. Up to 64 rows are retained; old offline rows are evicted first. Restarting the bridge clears history.

An older Windows bridge still accepts lighting frames but cannot report per-device timing. Restart both components from the same package to enable it. See [measurements and reproduction](DIAGNOSTICS.md).

## Build and verify

Run from the repository root with Rust installed:

```sh
cargo run --locked
cargo test --locked --workspace
cargo run --locked -- --self-test
cargo run --locked -- --smoke-window
```

The self-test uses Slint's software renderer, dispatches navigation clicks, renders all six tabs and an output form, exercises picker search, and probes the bundled script. Set `NEXUS_SCREENSHOTS` to an existing directory to save PNGs. The window smoke test briefly opens, hides, restores and exits without starting output workers. Quit Studio before running the window smoke test. For an opt-in online sample audit use `cargo test --locked online_workflows -- --ignored --nocapture`. The test uses a disposable cache.

- macOS with Xcode and both Rust targets: `bash installer/mac/build.sh` produces a universal package.
- Windows x64 with MSVC, Windows SDK and Inno Setup: `./installer/build.ps1`. Add `-GameIntegration` for the extra service installer (requires the .NET 10 SDK under `service/.tools`, as in CI). The [Windows CI workflow](../.github/workflows/installer.yml) checks package contents, install, self-test and uninstall on a clean worker.
- Cross-check on macOS with Zig, LLVM and the Rust GNU Windows target: `bash studio/tools/check-windows.sh --locked`. Set `STUDIO_WINDOWS_BUILD=1` and add `--release` to link a Windows executable. To build the Windows bridge separately, run `cargo build --locked --release -p rgb-hub --features windows-bridge --bin bridge` on Windows.

The [desktop layout and actions](../studio/src/desktop/ui.rs) feed the [Slint window](../studio/src/window.rs) through a retained scene model. Rendering updates only changed rows, reuses unchanged thumbnail handles, and drops the scene while hidden. The effect engine and hardware threads run separately from the UI; the script renderer and audio capture start on demand.
