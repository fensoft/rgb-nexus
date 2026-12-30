# RGB Nexus Studio

[Studio](../studio/) is the default application in the [Cargo workspace](../Cargo.toml). The desktop UI, effect library and script renderer run on both macOS and Windows. Both platforms run the Rust output engine inside Studio. Closing to the tray keeps the workers active; quitting Studio stops lighting output.

## Choose a package

- **macOS:** the universal Studio package installs RGB Nexus Studio.app in Applications. This build is ad-hoc signed, not notarized. macOS may require Input Monitoring for your keyboard and microphone permission for a chosen audio input.
- **Windows per-user installer or portable ZIP:** USB and network output run inside Studio. Close any old standalone Bridge before launching this build. Neither package installs system services. Extract the entire ZIP, not just the executable.
- **Windows game setup:** installs Studio, the Chroma broker service and one Studio login task with administrator privileges. An upgrade retires the verified legacy Bridge task. Only one installation can own the service and task. A per-user installation can reuse an existing broker.

On Windows the shared profile, marketplace cache and output settings are in `%LOCALAPPDATA%\RgbHub`. On macOS they are in `~/Library/Application Support/RgbHub`. Run one controller at a time.

## Controls

- **Effect:** choose a card or star it, combine type, source and favorite filters, use the arrows or scroll to page, and press Space to pause. Hover over a preset for an animated preview. Select **Classic → Solid color** for the palette. Click the preview keyboard to send a tap to a script. Script controls load from the verified effect metadata.
- **Layout:** search models or keyboard legends by name or code. Drag keys; Control-click (also Command-click on Mac) changes the selection. Snap, align rows or columns, or reset the current model. Other models retain their offsets.
- **Inputs / Games:** Studio on Windows arbitrates game integrations ahead of WLED, then the desktop effect. WLED accepts DRGB on loopback UDP port 21324, 87 LEDs. With no signal the desktop resumes. The Windows SDKs and Acer, ASUS ROG and MSI laptop integrations are unavailable on Mac. Audio effects use Windows playback loopback; on macOS 14.2+ choose **Audio input → System audio → Apply** to capture playback directly with CoreAudio. Allow system audio recording if prompted. Studio offers this choice the first time you pick an audio effect. A microphone or routed virtual device can also be selected on any supported Mac. Capture stays off until configured, with no microphone fallback. Before a selection is saved, the optional `RGB_NEXUS_LOOPBACK_DEVICE` environment variable selects a unique, exact device name.
- **Outputs:** select the group and Show all to see disabled or disconnected devices. The gear opens device settings, brightness, rate and canvas mapping. Region values are percentages. USB enablement requires detection. Device passwords and tokens stay in the local output configuration.
- **Marketplace:** search by title or repository, filter by source, audio or installed status, inspect the source, install or retry, then select the installed effect in Effect. **Unsupported** is unchecked by default. Check it to see incompatible effects and the reason each is unavailable. **Download all (N)** installs only compatible, uninstalled matches across every page. Changing filters does not change a running batch. Cancel stops after the current effect; failures can be retried. Removing the active script returns to a native effect. Downloads are digest-checked and render-tested before installation. See [WASM plugin discovery](#wasm-plugin-discovery) for drop-in effects and optional GitHub sources.
- **Settings:** language, profile import/export, About and Quit. Studio profile backups work across both platforms. Import asks before replacement. Backups exclude device connections, audio source and plugin files; a missing selected script falls back to a native effect.
- **Automation:** profiles, application rules, schedules, idle settings, startup and shortcuts. Also available from Settings.
- By default, closing or pressing Escape keeps lighting active. Reopen, pause, advance or quit from the tray or menu bar. Launch with `--tray` or `--marketplace` for direct entry.

### Automation

![Saved profiles with Daylight selected by the day schedule](screenshots/automation.png)

1. Choose your lighting in **Effect**, **Layers** or **Typing**, then open **Automation → Profiles**. Type a name and press Enter to save it. A profile stores the lighting, brightness, speed, script settings, layers and palettes, not the physical layout, device connections, output routing or capture permissions. Canvas output and zone definitions are shared. Save up to 32 profiles.
2. **Use** pins a profile. **Default** pins your normal lighting. Choose **Automatic** to follow rules again. Editing the lights while a rule is active also pins the result. Changes to a named profile are temporary until you choose **Replace** or save another copy. Switching or restarting does not overwrite your default lighting.
3. In **Applications**, enter an exact executable name such as `game.exe` on Windows or a bundle identifier on Mac. Alternatively, leave this panel open, switch to the other app briefly, return and choose **Last application**. Select a profile with the arrows and choose **Link**. Matching ignores case, not extensions. The last observed identifier stays in memory; only the 64 links you explicitly add can be saved.
4. **Day / night** uses local 24-hour time. Click a time and enter `HH:MM` or use the step buttons. For example, start Day at 08:00 and Night at 22:00. Each period can select a profile, restore Default or stay off. Rules re-evaluate after a clock change or wake. A foreground application takes precedence over the current period. Leaving it restores the current schedule or default.
5. In **Day / night → Idle**, set minutes to dim, percentage of normal brightness, and minutes to turn off. Both delays count from the last input, not from each other. Zero disables a delay. The Bridge checks elapsed inactivity only when configured; it does not need typing capture. Input restores the active source.

![Local day and night times with idle dimming and shutoff](screenshots/automation-schedule.png)

The status line in **Automation → Profiles** shows the selected profile and the reason. Use **Default** or **Automatic** there to change how Studio selects a profile. Sleep and idle shutoff take priority over all sources; idle dimming also applies to games. Otherwise the game SDK wins over incoming WLED, then Studio. The selected Studio profile is ready when the external signal ends. During sleep, USB devices are released to firmware and active network outputs are sent a best-effort blackout before suspension.

**Automation → Shortcuts** has three views. Bindings are shared across profiles.

- **Studio** contains window, playback and profile actions. Next/previous profile includes Default.
- **RGB · Any keyboard** lets you bind 16 lighting actions to global shortcuts. Choose an action, a modifier (Ctrl, Alt, Win or Cmd, optionally Shift) and a letter, digit, F1–F12, arrow, PgUp, PgDn, minus or equals key, then **Apply**. These shortcuts start empty. **Clear** unregisters a shortcut. A conflict leaves the previous combination intact. Brightness and Next effect share their shortcuts with Studio. **Previous effect** and **Next effect** wrap around the current filtered library. **Reverse direction** toggles the direction of native animations without changing their speed. It is also available for X51 Fn bindings.
- **Fn / HID · X51** edits the [SMK defaults](OUTPUTS.md#keyboard-compatibility). You can also reach this editor from **Output → Keyboards → ZUOYA X51 → ⚙ → Fn / HID shortcuts**. Select a command ID or press its Fn combination in Studio mode while editing to identify it without triggering the action. Pick an RGB action or **Disabled** to save immediately. **Reset this key** restores just that ID. Leave this view to use the shortcuts normally. Other keyboards can use the global bindings above; firmware-only Fn keys that send no report cannot be remapped by Studio.

For **Fn+1 through Fn+5**, select the key, then **Choose a preset**. Search by name and click a result, or press Enter for the first match. Choosing an effect changes the base effect when you press the shortcut; choosing a saved profile also recalls its brightness, speed and layers. Escape cancels the picker. Deleted profiles revert to the key's default action; uninstalled effects stay assigned but do nothing until reinstalled.

**Startup** controls launch at login for this user, starting hidden, hiding on close (on by default) and hiding on minimize. An existing Games login task or another installation remains in control of its own login entry. Turn off **Hide on close** to quit when closing. Studio keeps named profiles and rules in local `automation.json`, separate from portable profile backups. Manual selection lasts for the session; login registration is managed by the operating system.

### Effect, Layers and Typing

Open **Settings** and choose **Default layer** or **Custom layer**. The sidebar updates immediately. This choice belongs to the current profile, independently of the rules in **Automation**.

**Default layer** shows **Effect** and **Typing** and hides **Layers**. The current effect name appears below **Effect** in the sidebar and page header. Changing it keeps the typing reaction. Opening Typing resumes playback and enables canvas output. Select **None** to stop keyboard reactions without pausing the background. Selecting another reaction reuses your speed, intensity and palette.

![Layer selector in Settings](screenshots/settings.png)

**Custom layer** hides Effect and Typing. **Layers** becomes the full editor for up to 16 layers. The first switch copies your current setup. Subsequent switches restore the last settings of each mode, including brightness, effects, and layer controls. Both versions belong to the profile and its backup. Layout, zones, output routing and session permissions are shared.

Older custom stacks open in **Custom layer**. If you previously used Solo, the background still plays in **Default layer**, with the old stack available in **Custom layer**. Use **Layout → 2D canvas → Enable canvas** to send the mix to connected devices. Disabling the canvas leaves the original hardware route in place. A game, incoming WLED or sleep takes priority over desktop lighting.

![Animated background, white ZQSD keys and an independent rainbow on the number pad](screenshots/layers.png)

To reproduce the example on a full-size keyboard:

1. Select an animated effect in **Effect**, choose **Settings → Custom layer**, then open **Layers**. Keep the current effect at the bottom.
2. Click **Add**, select **Solid**, then choose white. Click Z in the preview and Ctrl-click Q, S and D (Command-click on Mac). Type **ZQSD** in the zone field, then press Enter or **Create & assign**. A zone can contain just one LED.
3. Add another layer, choose **Effect → Native → Rainbow**, then set its speed. Select the number pad in the preview and create **Numpad**. For a rectangle or lasso, use **Manage zones**, save the selection in Layout, then return to Layers and select it from the zone menu.
4. Overlapping zones combine from bottom to top. Use the eye to hide a layer, the arrows to reorder it, or **Duplicate** to reuse its settings. Normal crossfades toward the layer color, Add saturates at 255, and Multiply darkens the lower layers. At 0% opacity a layer contributes nothing. Global brightness applies once after blending, before device gain.

The stack holds up to 16 layers. Use **Base** to follow the current effect, **Solid** for a color, **Gradient** for a spatial ramp, or **Effect** for an independent animation. An opaque full-canvas layer can hide everything below it. A missing named zone affects **no** LEDs until you reassign it or restore a layout with that zone. Stacks and palettes belong to the profile backup; layout-only files contain the zone selections, not the effects.

With **Custom layer**, select a **Base** layer and click **Edit base** to change its source. Use **Back to layers** to return to the stack. A layer that completely covers the base still takes precedence.

**Global fade** runs from 0 (instant) to 5 seconds. Changing effects during a fade starts from the last displayed colors. A new duration applies to the next fade; setting it to zero ends the current fade immediately.

### Interactive lighting

Choose **Settings → Custom layer**, then open **Layers → Add → Effect**. The first four cards are **Typing**, **Ripple**, **Heatmap** and **Ambilight**. Add a layer above Base to keep the current background. To change only part of the setup, choose a saved zone in the inspector.

![Interactive sources in the effect picker](screenshots/interactive-effects.png)

With **Default layer**, **Typing** is between **Effect** and **Layout** in the sidebar. It opens the keyboard reaction and sends a test pulse when the layer is active. The first visit adds the reaction if needed. Subsequent visits reuse it. With **Custom layer**, select a reactive layer and open **Settings** instead.

In **Default layer**, a selected typing reaction with canvas output enabled uses keyboard activity automatically, including when a saved setup is reopened. **None** stops the keyboard reader. In **Custom layer**, keyboard access still requires **Enable** in the source settings for each session. Screen capture remains a separate opt-in. Pause suspends live sampling; a game takeover, incoming WLED signal or sleep also takes priority. Hiding or removing the last applicable layer stops its reader.

#### Keyboard reactions

Choose a card to try it. **Test** replays the reaction inside its assigned zone; clicking the preview triggers a pulse at that point. With an empty scene, **Test** flashes a key on the preview keyboard and you can also click individual keys. This preview does not change legacy output. Neither action enables keyboard access. Speed controls propagation and decay. Use **Palette** to remap the colors. Keyboard layers start with additive blending; switching reactions retains the layer's blend, zone, opacity and speed.

The **Typing** shortcut opens the family containing your selected effect. Use the six tabs or the left and right arrow keys to browse all 65 keyboard reactions. **None** is the first card in every family with **Default layer**. Browsing does not change the layer until you pick a card.

| Family | Reactions |
|---|---|
| Classic | Typing, Ripple, Heatmap, Echo rings, Cross beam, Comet, Rainfall, Nova, Frost bloom, Embers, Prism, Diamond wave, Orbit, Row sweep, Lightning |
| Waves | Halo, Sonar, Tidal wave, Shockwave, Hourglass, Spiral, Whirlpool, Portal, Radar pulse, Vortex |
| Shapes | Square, Hexagon, Triangle, Starburst, Pinwheel, Petals, Snowflake, Heart, Butterfly, Infinity |
| Trails | Twin jets, Boomerang, Corkscrew, Zigzag, Laser, Railgun, Slingshot, Ricochet, Zipper, Pendulum |
| Nature | Fireflies, Volcano, Fountain, Waterfall, Snowfall, Aurora, Blossom, Solar flare, Wind gust, Meteors |
| Digital | Pixels, Checkerboard, Barcode, Glitch, Digital rain, Binary, Circuit, Equalizer, Scanline, Synthwave |

![Ripple preview with simulated input and keyboard access off](screenshots/reactive.png)

![Nature reactions with simulated key presses](screenshots/typing-nature.png)

When enabled, activity from other applications also drives lighting, including when Studio is minimized. The reader samples current switch positions, not characters, and converts new presses to canvas points. Up to 64 pending positions are held in memory for at most 250 ms before rendering. No text or typing history is saved or sent to script code. Very short taps between samples can be missed. Windows reports both Enter switches as one; Studio lights the main Enter, or the keypad Enter on a standalone pad. On macOS, allow Input Monitoring if prompted.

#### Search Effect and Typing

Choose **Classic** for solid color and standalone animations, **Audio** for sound-driven effects, or **Reactive** for keyboard, mouse, sensor, screen, game and event inputs. An effect that responds to both audio and a tap appears under both **Audio** and **Reactive**. Hover over a catalog card to see its source.

Open **Filters** to narrow results by reactive input, source, engine or **New effects**. Select multiple sources or inputs to include either one. **Reset filters** clears the dropdown without changing your tab, search or favorites toggle.

Click **Search** or press **Ctrl+F** (**⌘F** on macOS). Type a name, or combine a name and a repository in Effect, for example `rainbow cuttlefish`. The current filters still apply. Search for `light rail` to find Light Rail.

Typing searches all six families, including **None**. The two views keep separate queries. Use **Page Up** and **Page Down** for more matches. Press **Esc** or click **×** to clear the current query. Searching alone does not change the playing effect.

![Search results in the effects browser](screenshots/new-effects.png)

#### Ambilight

Select **Main display** to follow the primary monitor or use the arrows to pin a specific display. **Refresh** updates the list. Adjust **Left**, **Top**, **Width** and **Height** as percentages of the screen. **Full area** maps each LED to a point inside that rectangle. **Edges** projects each point to the nearest side. Choose 1–60 FPS and adjust smoothing: 0% follows changes immediately, while higher values soften them. The Ambilight preset in Layout only arranges devices; this layer supplies the colors.

![Ambilight region, edges, frame rate and smoothing controls](screenshots/ambilight.png)

Screen sampling is local. The runtime keeps only the latest reduced 160 × 100 image per display/rate, then maps it to LED colors. It does not save images or pass them to scripts. A pinned monitor that disappears does not silently switch to another monitor. Missing displays or denied access leave that layer transparent. On macOS, grant Screen Recording access when prompted; stopping sharing requires enabling capture again.

Implementation references: Windows [switch state](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getasynckeystate) and [scaled screen copy](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-stretchblt); macOS [switch state](https://developer.apple.com/documentation/coregraphics/cgeventsource/keystate%28_%3Akey%3A%29), [ScreenCaptureKit from 12.3](https://developer.apple.com/videos/play/wwdc2023/10136/) and [user cancellation](https://developer.apple.com/documentation/screencapturekit/scstreamerror/userstopped). Studio uses a Core Graphics fallback on macOS 12.0–12.2.

### Using scripts as layers

The **Lightscript** filter includes several authors. Same-name effects with different output carry a source label (for example **Rainbow Wave · Cuttlefish** and **Rainbow Wave · Lightloom**). The two ORGB Spectrum Cycling versions use **×1** and **×10** for their different speed scales. Verified duplicates share one card without changing the saved effect IDs in profiles, layers or favorites. The Solid Color card defaults to the version with optional breathing; older profiles keep their original controls.

- **From Edit base (Custom layer):** click the **+** below a card’s star to add that effect without changing the base. **Add as layer** copies the current effect.
- **From Layers (Custom layer):** select a layer and choose **Effect**. Search by name, filter **Installed** or **Native**, then click a result. Install Marketplace effects first. Choosing a source keeps that layer’s zone, opacity and blend mode.
- **Independent copies:** select **Settings** on a script layer to change its own controls. Duplicate the layer to start with the same settings, then change its speed, colors or zone independently. Each script layer has its own animation state and clock; audio effects share a single input. Speed scales animation time and timers, not external audio or a script’s use of the system clock. By contrast, multiple **Base** layers deliberately reuse the current effect.

![Layer effect picker with installed and native effects](screenshots/layer-picker.png)

![A script layer with independent controls](screenshots/layer-settings.png)

**Local HTML.** Choose **Effect → Import HTML** to test a self-contained Lightscript (.html or .htm, up to 2,000,000 bytes). Import only scripts you trust. Studio runs inline JavaScript in its canvas compatibility runtime, not a browser; external files, network resources and arbitrary browser APIs are not supported. The library stores a local copy. Editing or removing the original does not change it. Import revised content to add a new version.

### Live Lightscript discovery

Opening **Marketplace → All** or **Lightscript** starts a background GitHub search, at most once an hour per session. **↻ GitHub** requests a fresh scan. The search box filters results locally; Studio sends only the [fixed repository queries](../studio/src/desktop/market/live.rs) to GitHub. They search names, descriptions, topics and READMEs for SignalRGB, Lightscript, HTML and audio terms. No topic or manifest is required from script authors.

Studio inspects HTML in public repository archives or individual files from larger repositories without executing the scripts. It skips unchanged repositories and caches metadata under `RgbHub/market/discovery/lightscripts.json`. **GitHub !** indicates incomplete results, for example when offline or rate limited. Cached results remain available. **Install** retrieves the exact commit, verifies the digest and tests rendering before saving an independent local copy. Only install scripts you trust.

The [local conversion index](../assets/catalogs/lightscripts.json) maps each converted Lightscript's original repository, path, mirrors and SHA-256 to a repository-relative Rust file in `converted`. The Marketplace excludes those sources even if a branch moves, and excludes byte-identical copies even if renamed. A shared title alone is not a match. **Unsupported** does not bring converted scripts back. When adding a port, set its `converted` path and run `cargo test -p nexus-studio lightscript_conversions` to verify the mapping.

### WASM plugin discovery

Put each plugin in its own folder under `%LOCALAPPDATA%\RgbHub\plugins` on Windows or `~/Library/Application Support/RgbHub/plugins` on macOS. Studio scans at startup and every five seconds while visible. For example, put `effect.wasm` and `plugin.toml` in `plugins/Glow/`. Look under **Marketplace → WASM** or select the installed effect in the library. **Disable** writes a local `.disabled` marker without deleting your files. Removing a folder removes the listing. Saved profiles identify exact revisions by the SHA-256 of the manifest bytes; keep old versions in separate folders to retain them.

To discover public WASM packages, add one `owner/repo` per line to `plugins/sources.txt`. WASM repositories are opt-in, separate from the automatic Lightscript search. Studio checks the default branch on startup while visible, on source changes and every 15 minutes. It looks for `plugin.toml` at the root and in subfolders (use letters, digits, dots, underscores or hyphens in folder names). Limit: 16 repositories, 64 manifests per repository. The last successful index is cached for offline browsing. Only **Install** or **Download all** fetches modules, from the indexed commit. Installed copies work offline even if you remove a source. Use trusted sources: a digest checks integrity, not authorship.

Example manifest (replace the digest with the lowercase SHA-256 of the compiled module):

```toml
name = "Glow"
author = "Example"
version = "1.0"
api = 1
sha256 = "replace-with-64-lowercase-hex-digits"
license = "MIT"
preview = [0x2535CC, 0x55BBFF, 0x2535CC]

[setting]
label = "Blue"
min = 0
max = 255
default = 180
```

API 1 is for visual effects. Export `pixel(x: i32, y: i32, time_ms: i32, value: i32) -> i32` returning `0xRRGGBB` for one LED in the 320 × 200 canvas. The optional integer setting supplies `value` (otherwise zero); preview colors are optional. No host imports, WASI, filesystem, network or external dependencies. A nonempty `dependencies` list or unknown API is unsupported. Each instance has up to 8 MiB of linear memory and a per-frame instruction budget. Maximum sizes: 16 KiB manifest and 2,000,000 bytes of WASM. Scanning does not run the module.

Profile backups include the script identifier and layer settings, not the script code or original file path. On a new computer, install the matching effect or import the same HTML. A missing or failed script is marked in the stack and contributes no color, leaving other layers visible. Hiding a layer or setting opacity to zero releases its script instance.

### Palette editor

![Editing a color ramp and saving it for another effect](screenshots/palette.png)

Open **Palette** on the selected layer. A gradient maps across the canvas from left to right. On Base, native and script effects, the brightest RGB channel selects a color from the ramp. Applying a palette to a solid layer converts it to a gradient.

Click the ramp to add a stop, drag a handle to move it, or select a swatch below the ramp to edit its RGB channels or six-digit hex value. Use 2–16 stops at positions from 0 to 100%. The colors extend to the edges. At coincident stops the last stop wins, creating a sharp boundary. **Save** stores an independent copy in the profile library (up to 32 palettes). **Apply** changes the layer; **Cancel** discards the draft, not previously saved library entries.

### Shared 2D canvas

Open **Layout → 2D canvas**. The first view is a preview: existing profiles keep their original output until you choose **Enable canvas**. The same switch restores the original rendering without deleting the scene. Select **Keyboard** above the preview to edit individual keys. The canvas shows the keycaps in the selected template; physical LEDs outside a compact template still receive their colors.

![Canvas preview with simulated SMK X51, Kone and 16-LED Aura](screenshots/canvas.png)

1. Enable devices in **Outputs**. Each connected output appears automatically. Use the arrows in the inspector to select overlapping or disconnected devices. Offline placements remain editable.
2. **Fit** (or **0**) frames all devices. The wheel zooms around the pointer; hold the middle mouse button to pan. **F11** opens the full-screen canvas. Escape closes a menu or field first, then exits full screen. Navigation does not change LED positions.
3. Drag an object to move it. **Snap** shows alignment guides near the grid and other devices. Arrow keys move by 0.1% of the scene without snapping. The green corner, size buttons and numeric width/height preserve the aspect ratio. Click a field, enter a percentage and press Enter; Escape cancels. Rotate by dragging the slider or entering degrees. The object scales down only if necessary to fit.
4. Ctrl-click (Command-click on Mac) selects additional devices. **Group** moves them as a unit. **Lock** protects placements. Right-click a device to identify, lock, group, mirror, rotate or reset it. **Identify** briefly alternates white and black on the selected output only, respecting brightness settings. It is unavailable during external control.
5. Cycle **Shape** to sample calibrated **Keys**, one **Point**, a **Line**, a **Grid**, or averaged **Zones**. For strips, choose **Curve** or **Corner**, then adjust the bend from −100% to +100%. Zero restores a straight line. **Mirror** reverses local horizontal order. Reset restores the default shape and placement.
6. Toggle **Glow** and **Backdrop** to change the preview, not hardware brightness. **Effect** automatically fits the entire setup. Hover a native card to preview it on the devices without changing output; click to select. Active scripts render on the scene; for sparse pixel scripts, preview-only locations use nearby rendered samples so the preview cannot change hardware pixel iteration order.
7. **Enable canvas** sends the spatial result to devices. Games and incoming WLED retain priority and their original grid mapping.

| Shortcut | Action |
| --- | --- |
| Ctrl+Z / Ctrl+Y or Ctrl+Shift+Z | Undo / redo the last scene edit (64 steps) |
| Ctrl+G / Ctrl+Shift+G | Group / ungroup |
| Ctrl+L | Lock / unlock |
| 0 / Ctrl+0 | Fit the scene |
| F11 / Escape | Enter or leave full screen |

![Lighting with a bent strip and animated background](screenshots/scene-lighting.png)

Positions use relative coordinates. The first save of an older profile preserves the original as `studio.pre-scene.json` in the settings folder. Version 2 backups contain layout geometry and accept version 1 imports. They exclude hardware bindings, USB serials, LED calibration and connection settings. On another computer, matching output families take the saved slots in order; check placements if several units are identical.

### Tools above the canvas

The right panel follows the selected tool. Use **Properties** for ordinary positioning and **Devices** to select a device hidden behind another one. Editing a layout does not turn on the canvas automatically.

| Tool | How to use it |
|---|---|
| Devices | Select a row, rename it and press Enter. The eye hides it from the preview, not from hardware. Use the slider to dim just that device. Offline devices retain their position until you confirm removal. |
| Strips | Choose a strip with the arrows. Start with a line, circle, rectangle, U, L or free path. Drag a white handle, Ctrl-click near an edge to insert a point, or use Add and Delete. Open or close the loop. The orange marker shows the first address. Change its offset or reverse direction without rearranging cables. |
| Zones | Drag a rectangle or lasso across one or more devices. Ctrl adds or removes LEDs. Try WASD, ZQSD or the arrows, then enter a zone name and choose Create. Recall a named selection to fill it or clear its paint. Brush, eraser and eyedropper work directly on the preview; enter a six-digit RGB hex color or choose a swatch. Named selections can overlap. Assign independent animations in **Layers**. |
| Desk | Enter millimetres for your desktop, display and selected device. The device keeps its proportions. Turn on the desk outline and monitor guide; drag the monitor in this tab. Choose **Strips → Surround screen** to match it. Calibrated sizes are estimates until measured; the SMK X51 shortcut uses its reported 360 × 120 mm light area. |
| Layouts | Save a named snapshot. Click a thumbnail to switch instantly, or Ctrl-click to select without loading. Duplicate, rename, replace or delete a selection. The four starting layouts are Gaming, Office, Ambilight and Sim Racing. They arrange existing devices and leave locked devices in place. Ambilight is a placement preset, not screen capture. |
| Alignment | Ctrl-click devices to align their edges or centers. Distribute three or more objects horizontally or vertically. Groups move as units; locked objects act as anchors. Rulers and edge distances use the Desk scale. Drag the overview to pan, or drag the circular handle on a selected device to rotate it. |
| Virtual devices | Choose **New** to start with one LED. Click inside the object to add addresses in order, drag to move a point, or use Delete to remove it. Move the last LED instead of deleting it. Use **Properties** to position the whole device and **Devices** to rename or remove it. Virtual devices preview effects without sending hardware frames. |
| LED check | Hover over a numbered LED or use the arrows and **Test**. Zoom in to separate dense labels. **Auto sweep** visits each address once, starting at 1, every 700 ms. Select it again to stop. Use **Missing**, **Misassigned** and **Next issue** to track observations during this check. |

![Alignment, rulers and overview](screenshots/align.png)

In **Properties** and **Alignment**, Ctrl+C and Ctrl+V copy rotation, mirror, brightness and compatible shape settings, not bindings, artwork or wiring. On macOS, Command works in place of Ctrl. Right-click a device to copy, paste or open **LED check**. Hover over the toolbar for shortcuts. Wider windows show all nine tools on one row.

![Numbered LEDs and address checks](screenshots/led-check.png)

**What the test can detect.** The address check compares reported counts, mappings, duplicate assignments and out-of-range references. A successful write cannot prove that a physical LED lit up. Check it visually. Physical blinking requires an enabled canvas and an active, compatible output under Studio control. It respects brightness and stops on loss of control. Unsupported, offline and virtual devices use preview only. A preview sweep never switches to physical output mid-run.

![Virtual LED placement](screenshots/virtual-device.png)

**Sharing virtual devices.** Import a PNG (up to 12 MiB) or plain SVG (up to 2 MiB) as an outline. External SVG images are not loaded. Studio stores a raster up to 512 pixels on the longest edge. **Export template** saves a standalone JSON file with its name, size, outline and 1–4,096 LED positions. The original artwork is not required on the receiving computer. The embedded outline also travels with layouts and settings backups; remove it before sharing if it is private.

![Free strip control points](screenshots/strip-path.png)

![Selecting and painting a named group of keys](screenshots/zones.png)

**Local data.** Import a PNG or JPEG up to 20 MiB in Desk. Studio keeps a resized copy locally, not the original path. It is a visual guide and does not change LED colors. Named layouts are saved in `layouts.json` beside the profile. A layout restores the keyboard geometry, device positions, strip paths and paint without switching effects or changing the canvas on/off state. **Export** writes the selected saved layout, or the current layout when nothing is selected. Layout-only JSON excludes connection details, hardware fingerprints and local background images; import adds a layout rather than overwriting one of the same name.

### Keyboard detection and calibration

The keyboard editor is separate from the 2D canvas tools. Select **Layout → Keyboard** to open it.

**Layout** distinguishes the device model from the keyboard language. New profiles automatically follow a single recognized keyboard. Older profiles retain their saved model. Choose a template manually to override detection, or **Use detected model** to follow a recognized device again. If several keyboards are present, click the device name to cycle through them. The template is shared; LED assignments are per attachment. Search for **ISO 105** for the extra key beside left Shift.

With Studio controlling the lights, select **Calibrate LEDs**, click a key, then use the arrows to find the blinking LED. Confirm or swap, or press Escape to cancel the current test. See [addressing and recovery](OUTPUTS.md#keyboard-addressing-and-calibration) for device support, duplicate units and legacy mode.

![Calibration on a simulated ISO keyboard](screenshots/calibration.png)

### Live diagnostics

Open **Outputs → Diagnostics**. Select Diagnostics again to return to the device controls. Use the arrows to page through more than six interfaces.

![Diagnostics with simulated HID, UDP and disconnected outputs](screenshots/diagnostics.png)

- **Render** measures the Studio frame loop, or the actual script renderer when a script supplies the image. **Send** measures successful submissions to the in-process output engine. The bridge card distinguishes status reachability, the submission channel and the winning source. A game can win while Studio keeps submitting frames.
- Each row is an output worker, not a keyboard model. Its session number distinguishes interfaces of the same family. **Channel open** on UDP/serial means the local transport is open, not that the remote light has confirmed receipt. A solid color can show zero write FPS and an old last write on a healthy device.
- FPS uses a trailing two-second window. p50 and p95 are the median and 95th percentile of up to 128 recent samples. Output delay starts when a changed frame wins at the bridge and ends when the driver write returns, not when the LED lights up. Repeated keepalives count as writes but do not add latency samples. A dash means no sample.
- **Replaced** counts changes superseded before that worker could read them, not identical frames or lower-priority sources. Errors count failed worker sessions including open failures. Reconnects count successful reopens, including settings changes, on the same interface path or network output. Up to 64 rows are retained; old offline rows are evicted first. Restarting Studio clears history.

The Windows status endpoint remains available at `http://127.0.0.1:54235/rgbhub/status` for external tools. Studio reads state directly from memory. See [measurements and reproduction](DIAGNOSTICS.md).

## Updating the RGB game catalog

Edit [games.csv](../assets/catalogs/games.csv) and save as comma-separated UTF-8. Use one unique game title per row. Keep the header names; column order is flexible. Quote titles containing commas, for example `"I, Zombie"`. In Excel, import the Game column as text to preserve numeric titles.

Use `YES` (documented), `HIST` (historical), `MOD` (mod required), `PLAN` (announced), `LISTED` (listed without RGB details) or `?` (unverified). These describe the game's integrations, not testing in Studio.

Rebuild Studio to apply edits. Cargo validates the catalog and compiles the rows into the executable. No catalog file needs to be distributed. Run `cargo test --locked -p nexus-studio --test game_catalog` to check the importer.

## Build and verify

To recheck same-name Lightscripts, run `cargo test --release --locked -p nexus-studio compare_homonyms -- --ignored --nocapture`. For `compare_pixel_fill`, set `RGB_COMPARE_DIR` to a directory containing both catalog revisions named `<sha256>.html`. The test verifies their hashes before rendering them. Screen Ambience is compared with a synthetic image in the regular test suite.

On Windows, Studio defaults to the software renderer to avoid retaining GPU driver memory in the tray. To compare OpenGL, set `$env:SLINT_BACKEND = 'winit-femtovg'` in PowerShell before starting Studio. Quit the previous instance first. A hidden start (`--tray`) does not create a render window. After three seconds in the tray, Studio releases the window and artwork caches unless a dialog has unsaved fields. Minimizing to the taskbar keeps the window. An unfocused animated preview updates at about 15 FPS without changing the lighting engine's rate.

To measure a running Windows build, run `./tools/measure-diagnostics.ps1 -Scenario hidden -Seconds 30` after the tray delay. Compare the same effect and window size across runs. Check `visibleSamples` and `focusedSamples` against `samples`: an unfocused window and a focused window have different preview rates. CPU is a percentage of one logical core. Working set includes shared pages; private bytes measure committed memory, not additional RAM.

Run from the repository root with Rust installed:

```sh
cargo run --locked
cargo test --locked --workspace
cargo run --locked -- --self-test
cargo run --locked -- --smoke-window
```

The self-test uses Slint's software renderer, dispatches navigation clicks, renders all nine sidebar views including the five Automation panels and an output form, exercises picker search, and probes the bundled script. Simulated automation does not register shortcuts or change login settings. Set `NEXUS_SCREENSHOTS` to an existing directory to save PNGs. The window smoke test briefly opens, hides, restores and exits without starting output workers. Quit Studio before running the window smoke test. For an opt-in online sample audit use `cargo test --locked online_workflows -- --ignored --nocapture`. The test uses a disposable cache.

- macOS with Xcode and both Rust targets: `bash installer/mac/build.sh` produces a universal package.
- Windows x64 with MSVC, Windows SDK and Inno Setup: `./installer/build.ps1`. Add `-GameIntegration` for the extra service installer (requires the .NET 10 SDK under `service/.tools`, as in CI). The [Windows CI workflow](../.github/workflows/installer.yml) checks package contents, install, self-test and uninstall on a clean worker.
- Cross-check on macOS with Zig, LLVM and the Rust GNU Windows target: `bash studio/tools/check-windows.sh --locked`. Set `STUDIO_WINDOWS_BUILD=1` and add `--release` to link a Windows executable.

The [desktop layout and actions](../studio/src/desktop/ui.rs) feed the [Slint window](../studio/src/window.rs) through a retained scene model. Rendering updates only changed rows, reuses unchanged thumbnail handles, and drops the scene while hidden. The effect engine and hardware threads run separately from the UI; the script renderer and audio capture start on demand.
