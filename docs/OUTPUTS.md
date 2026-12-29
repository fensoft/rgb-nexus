# RGB Nexus Studio — lighting outputs

## macOS 12+ (Apple Silicon and Intel)

The macOS workflow builds a universal .pkg for /Applications. The app is ad-hoc signed, not notarized; the installer is unsigned. Gatekeeper may block it. For local builds on a Mac with Xcode command-line tools and Rust via rustup, run:

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
bash installer/mac/build.sh
```

Open RGB Nexus Studio, select an effect and check the matching USB output. If macOS asks for Input Monitoring, allow Studio in Privacy & Security and reopen it. The app uses shared HID access, not a keyboard driver. It does not control built-in MacBook backlights. The Mac app supports 38 output families. MSI, ASUS and Acer laptop controllers and Windows game inputs are unavailable on Mac. For audio effects, select a device under **Inputs / Games → Audio input**. Device support below is protocol-level; macOS may expose different HID interfaces.

## Windows

The integrated output engine uses the native Rust Windows backend of `hidapi` for USB discovery and reports. The optional .NET Chroma game service is separate and is not required for Studio effects. Output workers cache the grid mapping, brightness lookup and strip parameters and rebuild them when the output configuration changes.

Extract the entire Windows x64 portable ZIP, then start `RGB Nexus Studio.exe`. All outputs are enabled by default unless explicitly disabled. Use Show all to reveal missing or disabled outputs. USB × N counts open devices. TX indicates a successful send, not hardware confirmation. Closing to the tray keeps outputs active. Exit Studio to stop them. Close any older standalone Bridge before starting Studio: both require the same local port (54235). Preferences and downloaded effects use the same local app data as the installed app.

Studio does not need a separate Bridge process. The optional Chroma service still sends game frames through the local broker pipe. The external `rgb-hub` CLI can use the `hub` output while Studio is running: its v1 grid overrides Studio until the CLI disconnects, but games retain priority. The old Studio-only v2 frame pipe is no longer used.

No driver installation, vendor SDK, OpenRGB server or administrator access is required for keyboard output. The portable launcher skips game-input SDK setup. Close competing lighting software if Windows denies access. Some firmware retains the last frame until unplugged.

## Keyboard compatibility

- LampArray: original 87-LED ESP32-S2, or arrays with standard report IDs 1–6.
- SMK APAYADO K61 (258A:013B) with SMK LampArray firmware: 61 lamps, 60% ANSI layout with Fn on the right. Studio detects the layout automatically. The stock OEM firmware does not provide LampArray.
- Razer BlackWidow, Huntsman, Ornata, Cynosa and DeathStalker; Wooting One, Two, 60HE and 80HE; SteelSeries Apex 3 and TKL.
- Logitech G410, G512, G513, G810, G910 and Pro; G213 (five zones).
- Corsair RGB K65, K68, K70 and K95; K55 RGB (three zones).
- HyperX Alloy FPS RGB, XPG Summoner, Ducky Shine 7 and One 2 RGB including TKL.
- MSI three-zone SteelSeries laptops, Acer Nitro ENEC keyboard zones, selected ASUS ROG Strix / SCAR boards.
- VialRGB and QMK with the OpenRGB protocol (9/B/C/D/E) **already present in firmware**. Stock QMK or VIA alone is insufficient. RGB Nexus does not program QMK or Vial.

These are selected USB revisions, not whole product lines. See [interface matching](../src/bin/hub/outputs.rs) and [address tables](../src/bin/hub/topology.rs). Unknown interfaces are skipped. Packet tests are not physical certification.

### Firmware

Open **Output → Firmware**. **Sinowisp** is the first programmer in the [catalog](../studio/src/desktop/ui/firmware/catalog.rs). Type a model or USB ID, select a filter, or page with the arrows or wheel. Opening the catalog, selecting a model or downloading an image does not enter ISP mode.

The [Fensoft fork](https://github.com/fensoft/sinowisp/tree/lamparray) provides 57 programmer profiles. Studio lists 61 choices including the separate X77 ISO layout, ZUOYA X51, Zero X51 and APAYADO K61. A programmer profile is **not** a firmware image.

- **LampArray**: [2.1.0-lamparray-r4](https://github.com/fensoft/sinowisp/releases/tag/2.1.0-lamparray-r4) for ZUOYA X51 (Fn HID), CIY X77 ANSI, CIY X77 ISO, NuPhy Air60 v1, E-YOOSO Z11, Genesis Thor 300, Zero X51 and APAYADO K61. The last four are monochrome. **Download LampArray** retrieves only the selected HEX and verifies its normalized SHA-256 before caching it. Available local images use **Install LampArray** instead. The catalog tag identifies the available release, not the installed firmware. R1 and R2 files remain accepted. Five R2 images are identical to R4; only Genesis Thor 300 has a distinct R2 image.
- **Experimental boards**: Zero X51 (258A:001A REV 3061, 87 lamps) and APAYADO K61 (258A:013B REV 2001, 61 lamps). Check the stock revision and keep the original ISP backup. **Zero X51 is not ZUOYA X51** (258A:0016); their firmware is incompatible. Select Zero X51, not the shared RE-K70-BYK800 programmer profile.
- **OEM**: X51 and APAYADO K61 REV 2001. **Restore OEM firmware** needs a matching verified local application. The [original release](https://github.com/fensoft/sinowisp/releases/tag/original) contains a K61 28 KiB ISP application, but its X51 physical ICP image is **not** an ISP application. Use the original X51 ISP backup instead. Private images are not distributed with Studio.
- **Backup only**: the other 53 profiles have no Fensoft application. Studio does not offer a write for these profiles.

Connect only the intended USB device and check the exact model and layout against its label. Several boards share IDs, including X51 and X77. Close other lighting/configuration tools. Review the selected image, confirm the model, then explicitly start. Even **Back up firmware** interrupts input: Studio releases the matching USB output and Sinowisp sends the bootloader's enable command to permit reading. Do not disconnect power or close Studio during maintenance.

Studio compares two complete reads and stores the dump under **Open backups → backups** in the model's folder. Full dumps and bootloaders are not accepted as application files. A write requires a matching bootloader, application size and model-specific image fingerprint. Studio verifies the application before activation. Reconnect USB after success. If a write fails, **Restore verified backup** can attempt recovery on the original connection only. A disconnected device or damaged bootloader may need hardware recovery. Automated flash tests use a simulator, not physical hardware.

### Keyboard addressing and calibration

Studio passes a legacy image and independent color lists in memory for up to 32 attached keyboard interfaces, each with up to 512 addressable sites. The output engine advertises the hardware layout and revision via local status. Each frame must match the current attachment ID, revision and site count. A stale list is discarded; it is not truncated or redirected to another device. Game inputs, WLED DRGB and accessories retain their existing grid adapters.

| Output | Native addressing | Detection and limits |
|---|---|---|
| Logitech G810, G910, G512, G513 | 104 HID usages, including 17 keypad keys | G810 report tests distinguish top-row 1 from keypad 1. G410 and Pro use 87. Ambiguous control interfaces are skipped. |
| SMK X51, SMK Zero X51, ESP32-S2, other LampArray | Reported lamp indices | X51 (258A:0016, 360 × 120 mm) and SMK Zero X51 (258A:001A, 380 × 120 mm) each have 87 lamps. The Zero uses reports 8–13 and places Left GUI at lamp 86. It uses the TKL template without the separate Fn HID collection. Generic devices require manual template choice. The 512-lamp case was simulated. |
| Ducky, Corsair RGB except K55, HyperX Alloy FPS RGB, XPG Summoner | Driver-specific tables | Known sizes select a template. Extra, ISO and shared positions can need calibration. |
| Razer, Wooting, supported ASUS ROG | Matrix report positions | Report slots can include unused locations. Known Razer and Wooting IDs select templates; ASUS uses manual choice. |
| VialRGB, QMK OpenRGB | Firmware-reported addresses | Manual template; protocol-specific limits still apply. |
| Corsair K55, Logitech G213, SteelSeries Apex 3, MSI and Acer zones | Zones only | Per-key calibration is unavailable. The K55 three-zone report is tested in simulation. |

On the 87-lamp SMK X51, the bridge sends only changed addresses when that saves USB reports. A uniform color uses a single range report. After partial updates the bridge refreshes the whole keyboard about once a second, including one last refresh if the effect stops changing. An interrupted write triggers a full replay after reacquiring the keyboard.

**Output → Keyboards → ZUOYA X51 → ⚙** opens the connected device rather than the generic driver form. LampArray HID is still the protocol. If several arrays share the card, use the arrows to select one and **Identify** to blink it for two seconds while Studio is the active source. **Layout and calibration** targets the selected keyboard; **Canvas settings** selects its canvas item. The card's Enable/Disable switch and **LampArray HID settings** still apply to the entire family.

**Autonomous** returns just this device to its own lighting, including during games. **Studio** resumes host control. This setting follows the local USB binding, so changing ports may require selecting the mode again. This does not install firmware, enter ISP or save an effect to the keyboard.

With the SMK X51 host-mode firmware, Studio listens to the dedicated HID collection `258A:0016 / FF51:01`, including while hidden. **Fn / HID shortcuts** opens the shared Studio bindings. These shortcuts control Studio's active lighting across outputs, not the keyboard's EEPROM. In autonomous mode the firmware handles them locally.

| Fn + key | Default action in Studio |
|---|---|
| F9 | Next effect in the filtered library |
| PgUp / PgDn | Brightness +10 / −10 percentage points |
| − / = | Speed −0.10× / +0.10× |
| ↑ / ↓ | Shift the base hue by one eighth of a turn, or step through the solid palette |
| ← / → | Set native animation direction to left / right (scripts use their own clocks) |
| 1 / 2 / 3 / 4 | Radial rainbow / horizontal rainbow / vertical rainbow / solid color |
| 5 | Lights off; F9 or 1–4 restores the previous brightness |
| Delete (on firmware sending 0x0F) | Reset brightness, speed, hue, direction and solid color without changing the selected effect |

Use **Layout → Calibrate LEDs** with Studio as the active source. The LED number is the protocol address; the counter is its position in the address list. Cycle addresses and confirm only after checking the physical key. Assigning an occupied address offers a swap, or reassignment if the selected key had no previous address. Test flashes end after five seconds, on exit or on loss of the stream. Cancel does not undo previously confirmed assignments.

Mappings live in `calibration.json` beside the profile, outside portable backups. A unique serial fingerprint and topology revision enable automatic recall. With no serial or known duplicate serials, choose **Re-link** after reconnecting; cycle the numbered saved mappings and verify with **Test**. A topology revision change starts a separate mapping.

Physical checks still needed: compare the two 1 keys on a full-size board, exchange their assignments and reconnect; verify independent outputs on two identical keyboards and verify a three-zone keyboard. The Studio self-test uses simulated devices and cannot certify these cases.

## Shared canvas transport

An enabled scene can override individual addresses with paint. These overrides follow physical LED indices, including when a strip is reversed or its first LED changes. Erasing paint restores the running effect at that address. The scene's per-device brightness multiplies the profile level and output gain. Visibility is editor-only: hiding a device does not turn it off. Game and WLED takeover still use their original mapping.

The legacy grid remains available when the canvas is disabled, for game and WLED input, and as a fallback while a new output registers.

The local status response advertises `surfaces` separately from keyboard calibration. Each carries an attachment ID, revision, family, site count and a local binding fingerprint. The scene uses the existing v2 batch with reserved high-bit IDs. It supports up to 32 scene slots, 512 keyboard lamps and 4096 pixels per supported network/serial destination (490 for WLED DRGB). Physical device limits still apply. Stale IDs, unexpected lengths and mismatched revisions do not override the fallback.

Studio converts prior per-output regions, rotations and mirroring into initial placements. Full-frame mappings use device-specific defaults instead of stacking every item. Once enabled, the canvas applies placement and output brightness before transmission. The output engine does not apply the region or brightness a second time. Rate limits, driver-specific channel selection, channel order and packet framing remain in the output workers.

Bindings use the local HID path fingerprint and, when available, a serial fingerprint. An unambiguous serial can recover its position after a port change. A device without a serial may appear as a new item after moving to another port. Network outputs use one slot per protocol. The preview shows sampled RGB, not measured physical light or an acknowledgement from UDP devices.

## Protocol references and credits

- [OpenRGB contributors](https://github.com/CalcProgrammer1/OpenRGB/tree/e4ed1f9392cb081fa683917d9aa91d9baec9bc05/Controllers) — HID protocols, device IDs and LED address maps (GPL-2.0-or-later).
- [OpenRazer contributors](https://github.com/openrazer/openrazer/blob/master/driver/razerkbd_driver.c) — Razer reports.
- [g810-led contributors](https://github.com/MatMoul/g810-led/blob/master/src/classes/Keyboard.cpp) — Logitech key groups and reports.

## Accessories and room lighting

Open **Output → Accessories** for local hardware or **LAN / Serial** for external destinations. Select the gear beside any output to edit its settings, then save. LAN and serial outputs wait for a destination. Choose Disable to hide an output, or Show all > Enable to restore it. Settings are read roughly once per second; a malformed file leaves the last valid settings active. On Windows the file is in %LOCALAPPDATA%/RgbHub/outputs.json; on Mac it is in ~/Library/Application Support/RgbHub/outputs.json. Keep it private: tokens are stored in plaintext. Do not share it in bug reports. No automatic discovery, pairing, driver setup or cloud login is performed.

Each switch targets all matching HID devices, or one configured network/serial destination. Physical validation is still required for the following accessory protocols. Close competing lighting controllers. One channel is driven per hub; RGB Nexus never adjusts cooling.

| Settings key | Hardware / protocol | Configuration |
| --- | --- | --- |
| hid | Generic LampArray, including mice, game controllers and lighting accessories | Standard HID reports 1–6, up to 512 lamps |
| sense, ds4 | DualSense / Edge, DualShock 4 v1/v2 | USB or paired Bluetooth; light bar only |
| viper, g203 | Razer Viper Mini / Mouse Dock Chroma, Logitech G203 Lightsync | USB |
| g933, arctis | Logitech G933 and SteelSeries Arctis 5 | USB headset lighting |
| qck, mp750 | SteelSeries QcK Prism Cloth M/XL, Cooler Master MP750 M/L/XL | USB mouse mats |
| node | Corsair Lighting Node Pro/Core, Commander Pro | channel 0 or 1 as available, leds up to 120 |
| nzxt | NZXT Hue 2 / Ambient, Kraken X3 | channel 0–3 as available, leds up to 40 |
| aura | ASUS Aura USB motherboard | channel 0–3 for ARGB, 4 onboard, leds up to 120 |
| uni | Lian Li UNI HUB SL | channel 0–3, fans 1–4 |
| a1 | Cooler Master ARGB Gen 2 A1 / V2 / Mini | channel 0–2 as available, Gen 1 target, up to 60 LEDs |
| wled | WLED realtime | host IPv4, protocol ddp (4048) or drgb (21324), leds up to 4096 or 490 respectively |
| artnet, sacn | ArtDMX and E1.31 unicast | host IPv4, starting universe (0 or 1 respectively), leds up to 4096; 170 RGB pixels per universe |
| adalight | Serial Ada firmware | port COM4 or /dev/cu.usbmodem…, baud, leds; requires a system-supported serial port |
| hue | Philips Hue Bridge local API v1 | host IPv4, token = authorized username, light = numeric ID; not Hue Entertainment |
| nano | Nanoleaf external control v2 | host IPv4, token = paired key, panels = ordered list of numeric IDs, e.g. [12,35,9] |
| govee | Govee LAN colorwc | host IPv4, turn on LAN control |
| lifx | LIFX LAN SetColor | host IPv4, lamp powered on |
| yeelight | Yeelight LAN set_scene | host IPv4, enable LAN control |
| ha | Home Assistant WebSocket | host without URL scheme, port, tls, token = long-lived access token, entity = light ID. Prefer TLS with a trusted certificate. |

Use only on trusted networks. Hue v1, Nanoleaf and non-TLS WebSockets transmit credentials without encryption. Some lamps need to be on already. Smart lights are rate limited, not intended for frame-perfect gaming. Switching off stops output; devices can retain their last color.

### Canvas

The winning game or effect frame is shared by all enabled targets. Edit the global mapping or put a mapping object inside an output key to override individual values. Coordinates x/y and width/height are normalized to 0–1 in the file and shown as percentages in the Studio dialog. Rotation is 0, 90, 180 or 270 degrees. Mirror is horizontal. Brightness is 0–100; fps is an upper bound. Mode is canvas or average. For strips, columns defaults to the number of LEDs; set it to the matrix width and enable serpentine for alternating rows.

Example replacement for the wled section only:

```json
{"wled":{"host":"192.168.1.42","protocol":"ddp","leds":256,"columns":16,"serpentine":true,"mapping":{"rotation":90,"brightness":60,"fps":30}}}
```

References: [OpenRGB controller implementations](https://github.com/CalcProgrammer1/OpenRGB/tree/e4ed1f9392cb081fa683917d9aa91d9baec9bc05/Controllers), [WLED DDP](https://kno.wled.ge/interfaces/ddp/), [Home Assistant WebSocket](https://developers.home-assistant.io/docs/api/websocket/).

## ROCCAT Kone (experimental)

Output > Accessories > ROCCAT Kone follows the active lighting frame via native HID. XTD (1e7d:2e22) uses TalkFX ambient color and releases it on stop; the onboard profile must permit TalkFX. AIMO / Remastered, Pure Ultra, Pro, Pro Air (cable or USB receiver) and XP use their own lighting reports. Bluetooth and XP Air are not targeted. No DPI, button or onboard profile writes. Protocol references: [roccat-tools](https://github.com/tux-rampage/roccat-tools/tree/master/koneplus/libroccatkoneplus) and [Eruption](https://github.com/eruption-project/eruption/tree/master/eruption/src/hwdevices).

## MQTT / HA output

Under LAN / Serial, open the MQTT / HA gear. Enter a broker hostname or host:port, optional username and password, and the exact command topic of your Home Assistant MQTT JSON light (default: rgbhub/light/set). TLS uses public certificate authorities and defaults to port 8883; plain MQTT defaults to 1883 and sends credentials in clear text. Settings are stored locally in plaintext. Use a broker account limited to publishing on this topic.

RGB Nexus publishes the mapped average RGB color as a non-retained JSON light command, at most 10 times/second, skipping unchanged frames. Black sends OFF. TX means the MQTT broker acknowledged the publish, not that a device applied it. The device or an automation must subscribe to the topic. This does not register a new light via MQTT discovery or subscribe to commands. For direct control of an existing Home Assistant entity, use the separate WebSocket output.

### Windows broker source

The Windows build fetches the [OpenSynapse broker and protocol sources](https://github.com/A1mAssist/OpenSynapse/tree/055f4f0531cbfbb4c1c9cacd45c20d3e8444db07) (AGPL-3.0) at a pinned revision, checks SHA-256, applies the service adapter changes in `service/build.ps1`, and packages the upstream license. The first build requires HTTPS access to raw.githubusercontent.com. Third-party Lightscripts are installed separately via Marketplace.
