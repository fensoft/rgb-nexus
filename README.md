# RGB Nexus Studio

Control RGB keyboards, accessories and room lights from one desktop app on **macOS and Windows**. Preview an effect on the virtual keyboard, adjust it, then send it to the devices you choose.

[Quick start](#quick-start) · [Lighting](#lighting) · [Marketplace](#marketplace) · [Layout](#layout) · [Output](#output) · [Inputs and games](#inputs-and-games) · [Settings and backups](#settings-and-backups) · [Troubleshooting](#troubleshooting)

![RGB Nexus Studio speeds up Aurora, switches to Plasma, then shows Layout, Inputs / Games, Output, and Marketplace](docs/screenshots/lighting.gif)

## Quick start

Choose the [Studio download](https://github.com/fensoft/rgb-nexus/releases/latest) for your system. Run one lighting controller at a time.

| Package | How to start |
| --- | --- |
| macOS universal (Apple silicon or Intel) | Open the Studio `.pkg`, then launch **RGB Nexus Studio** from Applications. The local build is not notarized. |
| Windows x64, per-user | Run the Studio installer and open **RGB Nexus Studio** from Start. No system service is installed. |
| Windows x64, portable | Extract the **entire ZIP**. Run `RGB Nexus Studio.exe` with its assets beside it. Lighting runs inside Studio. |
| Windows x64, game integration | Use the **game setup** installer as an administrator to install the game broker and login tasks. If the broker is already installed, the per-user app can use it. |

1. Connect your device. In **Output**, select **Keyboards**, **Accessories** or **LAN / Serial**. Click **Show all** if the device is missing.
2. Click **Enable** if available. If the button says **Disable**, that output is already enabled. For a network or serial device, open its gear first and enter the connection details.
3. Open **Effect**, choose an effect and adjust **Brightness**. The keyboard preview works without hardware. **No active output** means Studio is not currently driving a device.

**Need English?** If the interface opens in French, choose **Réglages → Changer**, type `en`, then select **English**. This changes the interface, not the keyboard layout.

## Lighting

**Settings → Default layer** shows **Effect** for the background and **Typing** for an optional keyboard reaction. Choose **Settings → Custom layer** to replace both shortcuts with the **Layers** editor. [Switching modes](docs/STUDIO.md#effect-layers-and-typing) keeps both setups for each profile.

Click an effect card to apply it. The selected card has a green outline. Browse **All**, **Classic**, **Audio** or **Reactive**. The second line shows what the effect responds to. Hover for the catalog source or an animated preset preview. **Filters → Native** finds bundled effects that work offline without a Marketplace installation.

| To… | Use… |
| --- | --- |
| Adjust an animation | **Brightness** changes the light level. **Speed** adjusts built-in animations from 0.1× to 3×. Installed effects can have their own controls. |
| Keep a favorite | Click the star on its card. The **★** above the cards toggles the favorites filter. Click it again to see other effects. |
| Find an effect | Filter by type or source. Use **‹** / **›**, the mouse wheel or the left and right arrow keys to change pages. |
| Freeze the desktop animation | In **Effect**, press **Space** outside the search field to pause or resume. You can also use the tray menu. |
| Set one color | Choose **Classic**, click **Solid color**, then choose a swatch on the right. |

<details>
<summary>See the solid color palette</summary>

![Solid color selected with a green swatch and its hexadecimal value displayed](docs/screenshots/solid.png)

</details>

## Marketplace

Studio keeps bundled Rust effects in **Effect** and the **Native** layer picker. They are excluded from Marketplace results, counts, downloads and uninstall actions. Existing favorites, profiles and layers retain their IDs. Your downloaded scripts and personal imports are not deleted.

Search by effect name or repository. The top row filters by **All**, **Audio**, **Visual**, **Interaction/sensor** or **Installed**. The second row filters by source. Use **Source** to inspect an effect's origin or **Install** to add just one.

### Download all matching effects

1. Open **Marketplace**, then select a source or enter a search term.
2. **Download all (N)** counts compatible, uninstalled matches across every page, not just the visible rows.
3. Start the download. You can change pages or filters while it runs. The batch keeps the selection you started with.

Studio checks and tests each effect before installation. **Cancel** stops the batch after the current effect finishes. Completed installs stay in your library. If one fails, the rest continue. Use **Retry** on the failed row.

### Play an effect

Return to **Effect** and select the source, then the effect card. For example, choose **WLED → Rainbow**. Adjust **Tempo**, **Hue**, **Gain**, **Scale** or **Reverse** in the right panel. Controls vary by effect. Some scripts also respond to clicks on the keyboard preview.

A **purple rocket** beside an active effect means Studio is rendering its exact revision in native Rust. This works for the supplied WLED, LedFx, OpenRGB and FastLED pack adaptations, including audio effects. It skips QuickJS and loop precomputation. Locally validated Pixelblaze and Lightscript modules also bypass QuickJS. Audio, clicks and clock inputs stay live where supported. Existing installations, favorites, parameters and layer IDs still work. See the [native pack generator](tools/transpiler/README.md) for the developer workflow.

Some built-in effects have a live input or need a file:

- **Screen Ambience**, **Better SignalRGB Screen Capture** and **OpenRGB Ambient** use the primary display. Select the effect and explicitly enable screen capture in the sidebar for this session. A profile cannot grant access. Thumbnails use a color chart, not your screen.
- **WLED Image**, **OpenRGB GifPlayer**, **LedFx Gifplayer** and **ImageSpin** have an image picker. Choose a local PNG, JPEG or GIF (up to 8 MiB). Studio keeps a private copy; a profile stores only its content ID. Reselect the file on another computer. ImageSpin takes the first frame and uses audio unless Album art is enabled.
- **Bouncing Balls 2D** uses the author's automatic rebound mode. For **Example – Button w/ debounce** and **Lightbulb – Crank Hue to Complete**, click the keyboard preview instead of connecting a switch.
- **iRacing Shift Lights** reads live iRacing telemetry on Windows. The simulator must be running; no companion server is needed.

![Rainbow selected in the WLED library, with its script controls on the right](docs/screenshots/rainbow.png)

To remove a downloaded effect, open **Marketplace → Installed** and click **Uninstall**. Removing the active script switches back to a built-in effect.

> **WLED has three different uses.** In Effect it is an effect collection. In [Output](#send-lighting-to-a-wled-controller) it is a device you send colors to. In [Inputs / Games](#receive-wled-data) it lets another program send colors to Studio. You do not need a WLED device to use the effects.

## Layout

**Layout** controls where each key samples color from the effect. It does not remap what you type or select which physical device receives the lighting.

1. Click the model name below the keyboard on the left. Search for a model or choose a size such as **TKL**. Use the selector on the right to change key labels, such as **QWERTY · US**.
2. Drag a key to move its lighting point. To move several together, select the first and **Ctrl-click** the others (**Command-click** also works on Mac). Drag a selected key to move the group.
3. Toggle **5 px grid** for snapping. **Align row** or **Align column** uses the first selected key as the reference. Click empty space on the keyboard to clear the selection.

![Layout showing W, A, S and D selected as a group, with snapping and alignment controls](docs/screenshots/layout.png)

Positions save automatically for each model. **Reset** clears the current model's offsets, including keys outside the selection. Switching models preserves the other layouts.

<details>
<summary>Find a keyboard preset by name</summary>

![Searching for Keychron in the model picker, with results grouped by keyboard size](docs/screenshots/models.png)

A matching preset describes the shape of the keyboard. It does not guarantee hardware compatibility.

</details>

## Output

Each output takes the active lighting pattern and sends it to a device. Choose a group at the bottom, then use **Show all** to reveal disabled or disconnected devices. **Active only** returns to the shorter list.

![Output showing keyboard families, configuration gears and the three device groups](docs/screenshots/outputs.png)

A gray USB switch means Studio hasn't detected a compatible device. **× N** counts open devices. **TX** means Studio sent data, not that the lights confirmed it. **Setup**, **Net error** or **Port error** means you should check the row's message and open its gear.

### Adjust brightness and mapping

Click the **gear** beside the output. Use **Brightness (%)** to dim just that output and **Frame rate (FPS)** to limit how often Studio sends frames. Click **Save** to apply changes or **Cancel** to discard them.

![LampArray output settings with a sample preview, mapping controls and canvas region](docs/screenshots/mapping.png)

- **canvas** preserves the spatial pattern. **average** gives the lights a single blended color.
- **Rotation** and **Mirror** correct the direction of a strip or display.
- **Canvas region** selects the area sampled by an output. To use only the right half, set **Left** to 50%, **Top** to 0%, **Width** to 50% and **Height** to 100%.

### Send lighting to a WLED controller

Open **Output → LAN / Serial** and click the gear beside **WLED**. Enter the controller's IPv4 address under **Host / IP**. Do not enter the local input address `127.0.0.1` for a separate controller.

![WLED device settings with Host / IP, Protocol, LED count, Columns and Serpentine](docs/screenshots/wled.png)

For a straight 60-LED strip, choose **ddp**, set **LED count** and **Columns** to **60**, and leave **Serpentine** set to **false**. For a matrix, set **Columns** to the width of one row and enable **Serpentine** if alternate rows run in opposite directions. Save, enable the output and check the lights.

DDP supports up to 4,096 LEDs here. DRGB supports up to 490. See the [device and protocol reference](docs/OUTPUTS.md#accessories-and-room-lighting) for Art-Net, sACN, Adalight, Hue, MQTT and other destinations.

## Inputs and games

**Inputs / Games** shows which external sources can take over the desktop effect. On Windows the priority is **active game → WLED UDP → selected desktop effect**. On macOS, WLED UDP takes priority over the desktop effect.

### Windows games

Open **Inputs / Games → RGB catalog** to browse 492 games offline. Search by title, vendor or API (for example, `Diablo IV Corsair`). Select a result to see the documented integrations. The catalog reflects documentation checked on 16 December 2026, not tests with Studio. **Unverified** does not mean incompatible.

Start a supported game with lighting integration enabled. Check its row for the active game name or **Live**. **Waiting** means Studio has no active signal from that integration. Exit the game to return control to the next source.

![Windows Inputs / Games screen showing the game integrations and WLED UDP control](docs/screenshots/inputs-windows.png)

### Receive WLED data

Click **+ WLED UDP**. Configure the sending application **on the same computer** to send DRGB data for **87 LEDs** to `127.0.0.1:21324`. Look for **Live**. When the signal expires, your desktop effect resumes. Click the WLED button again to turn off the listener.

### Audio effects on macOS and Windows

Choose **Effect → Audio** and select an audio effect. On **Windows**, Studio listens to playback through the default output device. On **macOS 14.2 or newer**, choose **System audio → Apply** when first selecting an audio effect, then allow system audio recording if prompted. To change the source, click **Audio input…** above the preview or under **Inputs / Games**. You can also select a microphone or routed virtual input, including on earlier macOS versions. **Off** stops capture.

![macOS Inputs / Games with the Audio input button and Windows-only game integrations](docs/screenshots/inputs-macos.png)

The Windows game integrations and Acer Nitro, ASUS ROG and MSI laptop lighting controls are unavailable on macOS. Studio does not control a MacBook's built-in keyboard backlight.

## Settings and backups

Open **Settings → Change** to search for a language by name or code. The picker indicates whether the interface is fully or partially translated.

![Settings with the language picker, profile backup and layer mode switch](docs/screenshots/settings.png)

<details>
<summary>See how to choose English</summary>

![Language picker showing English and regional variants after searching for english](docs/screenshots/languages.png)

</details>

- **Export** saves a JSON backup of effects, favorites, layouts, effect parameters and output choices. Save it separately from the active settings files.
- **Import** opens a backup and asks before replacing your profile. Studio backups work across Windows and macOS.
- **Moving computers?** Install your Marketplace effects on the destination first. The backup does not include plugin files, audio input selection or device connection details. If the selected effect is missing, Studio falls back to a built-in effect.

Open [**Automation**](docs/STUDIO.md#automation) to save lighting profiles, link them to games or applications, set day and night schedules, dim or turn off idle lights and assign global shortcuts. Rules, shortcuts and login launch are opt-in.

By default, closing the window keeps lighting running. **Automation → Startup** controls launch at login, starting hidden, closing and minimizing. Use the **macOS menu bar** or **Windows notification area** to reopen Studio, pause, step through effects or profiles, return to automatic mode or quit.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| The preview works but my device is dark. | Open **Output → Show all**, check the device group and enable the output. Check both brightness settings and close other RGB controllers. On Mac, grant Input Monitoring if requested and reopen Studio. |
| My keyboard is listed in Layout but not detected. | Layout presets only control the preview. Check the [supported hardware and firmware](docs/OUTPUTS.md#keyboard-compatibility). |
| An effect is installed but I can't find it. | Return to **Effect**, turn off the favorites filter, choose **All** and clear any active source filter. |
| Changing the effect has no visible impact. | Check the tray menu for paused playback and look for a game or live WLED stream in **Inputs / Games**. |
| WLED shows **Port unavailable**. | Stop the other program listening on UDP port 21324, then toggle WLED off and on. |
| Audio effects do not respond. | Play audio through the Windows default output. On Mac, check **Audio input…** and the recording permission under **Privacy & Security → Screen & System Audio Recording** for system playback. |
| I closed Studio but the lights are still on. | Quit from the tray or menu bar. Some devices retain the last frame even after Studio exits. |

Keep `outputs.json` private: it may contain plaintext connection tokens or passwords. It lives in `%LOCALAPPDATA%\RgbHub` on Windows and `~/Library/Application Support/RgbHub` on macOS.

---

**For developers:** [Build and verify Studio](docs/STUDIO.md#build-and-verify) · [Output protocols and credits](docs/OUTPUTS.md#protocol-references-and-credits)
