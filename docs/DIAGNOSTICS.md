# Phase A — Windows performance baseline

23 December 2026 · Windows NT 10.0.26300 · Intel Core i7-13700KF, 24 logical processors. CPU is process CPU time divided by wall time × 100: 100% is **one logical processor**, not the entire PC. Memory is mean resident working set in MiB, not heap allocation. These are reference measurements, not optimization claims.

## Physical session, before upgrading

Studio and RGB Bridge were already running. A passive 600.04 s sample (120 observations, window hidden throughout) found Studio at **12.174% CPU / 64.32 MiB** and Bridge at **0.898% CPU / 9.25 MiB**. Peak sampled memory was 64.37 and 9.27 MiB, respectively. The selected profile used a Marketplace script, with a global output cap of 60 FPS. Both endpoint snapshots reported the Studio source and one each of Aura, LampArray HID and Kone. The Bridge reported **112.50 successful writes/s across all three outputs**, with no new errors. The pre-upgrade Bridge did not expose per-device FPS or Studio input counts. The machine was also used for compilation; do not compare this sample directly to isolated tests.

To sample the currently running Studio process without changing the lights or profile, choose the desired scenario in Studio first, then run:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/measure-diagnostics.ps1 -Scenario hidden -Seconds 600
```

The scenario label does not switch profiles. Use `-Studio nexus-studio` for the Cargo executable. Only specify `-Bridge` for historical two-process builds. The integrated engine supplies the mean received frame rate, per-interface write rates and counter deltas across the run, plus a final snapshot of recent latency. Run each physical scenario separately with the same devices, power settings and scene for before/after comparisons.

For a fixed color with no animated layers, or a paused effect, identical packets are suppressed. Expect roughly one Studio packet per second as a periodic refresh, not the animation rate. Changed packets are sent immediately on the next engine tick. Calibration, identification, fades and WLED input bypass this filter. A healthy fixed output can report zero hardware writes.

USB workers wait for a change after an unchanged sample, with a 250 ms housekeeping timeout. Devices with timed keepalives, active calibration probes and pending X51 full refreshes continue on their own clocks. To compare idle overhead, record thread context switches and CPU cycles as well as elapsed CPU time; short Windows samples may round CPU time to zero.

## Isolated test fixtures

Concurrent run, 600.08 s per pair. CPU columns use the one-processor convention above. Render and send are means of rolling FPS samples; write rate is successful simulated writes over the 600-second measurement interval.

| Scenario | Studio CPU % | Studio MiB | Bridge CPU % | Bridge MiB | Render FPS | Send FPS | Write FPS |
|---|---:|---:|---:|---:|---:|---:|---:|
| Solid | 9.780 | 46.63 | 0.112 | 5.44 | 12.36 | 12.36 | 0.00 |
| Animated | 96.888 | 46.64 | 0.185 | 5.47 | 59.75 | 59.75 | 58.83 |
| Audio script | 157.958 | 55.00 | 0.177 | 5.47 | 56.87 | 59.76 | 53.28 |
| Hidden | 0.508 | 15.81 | 0.167 | 5.47 | 59.75 | 59.75 | 58.83 |
| Output absent | 96.774 | 47.63 | 0.083 | 5.42 | 59.75 | 59.75 | 0.00 |

Studio can submit the last available script frame more than once. A higher send rate than render rate does not mean more unique images. The visible versus hidden difference makes preview drawing a candidate for profiling in phase I, not proof of equivalent savings on a physical desktop. Compilation and the existing desktop session also ran during parts of the test.

Run from the repository root in PowerShell, with the Windows Rust build tools available:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/benchmark-diagnostics.ps1 -Seconds 600 -Concurrent
```

Without `-Concurrent` the script runs each case separately to minimize scheduling interference. Use `-Scenarios animated` to select one. The historical reference above used two processes per scenario. The current benchmark uses one release-mode test process per scenario, including output CPU and memory in Studio totals. It exercises Studio’s render loop, the Slint software renderer at 1100 × 720, in-memory submission, arbitration and latest-frame sampling. No HID writes, user settings changes or production pipe connections. The audio case uses the bundled AudioSpectrum script with the normal playback input (silence fallback). The absent case has no simulated output worker. Hidden uses the default animation without drawing the preview.

The test output samples every 16 ms and suppresses duplicate frames. Write FPS excludes startup, so a fixed color sent once can legitimately read zero. The visible cases use headless software drawing and are **not** estimates of normal desktop CPU use. No real device latency, tray cost, hardware discovery, HTTP polling by Studio or driver overhead is modeled here. Match the concurrency mode when repeating measurements.

### Compare individual effects on Windows

From a PowerShell session in the repository root, pass an array of native preset IDs from [effects.rs](../src/effects.rs), or `solid` and `audio` for the fixed-color control and AudioSpectrum:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "& ./tools/benchmark-diagnostics.ps1 -Seconds 15 -Effects solid,rainbow,breath,aurora,fire,plasma,matrix,nebula,light-rail,kaleido-bloom,audio"
```

Each effect runs in a fresh process with the preview hidden and simulated output. Leave off `-Concurrent` for sequential comparisons. After a four-second startup allowance, the runner samples once per second, including both endpoints. `cycles` is the change in Windows `QueryProcessCycleTime` across all threads; `cyclesPerSecond` divides by the measured interval. These are whole-process counts, not instructions or isolated pixel costs. `studioMiB` and `peakSampleMiB` are the mean and maximum sampled resident working set, including shared pages, not lifetime peak or heap allocations. Check `sentFPS` and `writeFPS` alongside cycles: identical output can suppress writes, especially with silent audio.

### Bundled AudioSpectrum

Studio samples the verified [AudioSpectrum](../assets/AudioSpectrum.html) revision directly at LED coordinates in Rust. It keeps reading the spectrum but skips repainting unchanged sites after the bars decay to silence. A different source revision or unsupported controls fall back to QuickJS.

To compare the two renderers independently of the playback device, run:

```sh
cargo test --locked --release -p nexus-studio --bin nexus-studio benchmark_bundled_spectrum -- --ignored --nocapture
```

Both renderers receive the same changing 200-bin input and keyboard coordinates for 10 warm-up and 300 timed frames. This reports microseconds per frame, excluding audio capture, FFT and device output. For whole-process cycles and RAM use `-Effects audio` above, keeping playback conditions the same between runs. A silent run measures idle cost, not active playback.

### Native LED adaptations

The [handwritten registry](../studio/src/desktop/lights.rs) supplements the generated Lightscript modules. Its ten Marketplace revisions use their existing SHA-256 IDs and ship with controls and LED previews in [native.json](../assets/catalogs/native.json). No download or QuickJS runtime is needed to play their default configurations. These are LED adaptations, not pixel-identical replacements for browser scenes:

| Effect | Native behavior |
|---|---|
| Shader Waves | Evaluates the WebGL fragment equations at LED centers instead of showing the canvas host's error color. |
| Pixel Fill (both revisions) | Initializes the selected fill order without a browser change callback. Supports random, snake and both spirals. |
| Palette Knife | Evaluates the seeded paintings at mapped sites, scaling the 80 × 50 artwork across the whole layout. |
| Nature Studio and SynthWave Studio | Procedural light fields approximate the scenes, with palette, audio and tap controls. |
| Console Wars | Geometric buttons and palette halos instead of embedded logo artwork. |
| Random Pack | Eight scenes with transitions, tap responses and a local sleep schedule. The default 01:00–11:00 interval is intentionally dark. |
| PandaFlow Weather BETA | Local particles and presets; no remote splash or picture loading. Audio uses the selected Studio input. |
| Sound 3 colour reactor | Three audio-reactive geometric objects. Browser editor widgets, hardware sensor overlays and some gradient modes aren't native. |

QuickJS remains available for imports and unsupported saved configurations when the original source is installed. Butterchurn SRGB requires an external module missing from its catalog file; Complementary Colors requires SignalRGB Vision. Pac-Man remains a script. Pixelblaze entries marked unsupported still require their missing inputs or sequencing APIs.

The offline tests use the embedded cards. To regenerate previews, set `RGB_EFFECT_FIXTURES` to a directory of original `<sha256>.html` files, set `RGB_EXPORT_LIBRARY=fixtures`, and run `cargo test --locked -p nexus-studio --bin nexus-studio export_native_library -- --ignored --nocapture`. Studio verifies source bytes before extracting the controls and uses the native renderer with a fixed seed, noon clock and synthetic audio for these previews.

## Native Rust pack rendering

The purple rocket reports Rust render FPS, with no QuickJS VM, precomputation or loop recording for the active instance. Built-ins resolve offline by catalog ID. External HTML must match the verified revision. The **category** is separate from the renderer: a native Audio effect still reacts to the live spectrum. See the [transpiler guide](../tools/transpiler/README.md).

The recipe-based subset of the pack catalog has 349 rows (PS Attractor appears twice), 348 unique SHA-256 revisions and 243 distinct kernels. The remaining 105 modules alias equivalent kernels. Studio shows only the primary name and source in filters, search and badges, while saved alias IDs remain valid for profiles, favorites and layers. The recipe registry includes 212 WLED, 53 LedFx, 52 OpenRGB and 31 FastLED pack revisions. Built-ins are playable without a Marketplace installation.

### Previously incompatible revisions

Of 98 distinct unavailable revisions, 84 have native adaptations on macOS and one more on Windows. The 105 compatibility aliases are not counted as separate effects. See the [catalog test](../studio/src/desktop/market.rs) for the application-side count.

| Source | New playable revisions | Scope |
|---|---:|---|
| Pixelblaze | 60 | 22 × 6 adapter, including keyboard-preview switches and the author's automatic rebound mode for Bouncing Balls 2D |
| WLED, LedFx, FastLED, OpenRGB | 16 | Handwritten renderers, not recipe aliases. Selected modes only, e.g. six Animartrix visualizers, ten single-pass OpenRGB shaders, clock mode for Number, demo mode for LuminescentGrand |
| Screen | 4 | OpenRGB Ambient and three Lightscripts; explicit session consent, primary display, 160 × 100 BGRA input |
| Media | 4 | Local PNG, JPEG and GIF. Content ID checked on load; 8 MiB input, 4096 per side, 12 MP per frame, 48 MP per animation, 1024 frames. Only one decode at a time; playback keeps small LED matrices or a thumbnail. |
| iRacing | 1 on Windows | Read-only telemetry, with synthetic records in the automated tests |

The remaining entries are four accelerometer patterns, three Pixelblaze sequencers with unsupported dynamic dispatch, a performance test without LED output, WLED Copy Segment (no source segment buffer), WLED Akemi (sprite not bundled), LedFx Demand (audio helper), Butterchurn SRGB (external renderer) and Complementary Colors (SignalRGB Vision). They are not mapped to lookalike effects. The iRacing adapter is unavailable on macOS.

The 60 new Pixelblaze adaptations ran at 1,000 timestamps with each of two configurations: **79,200,000 RGB comparisons, no differences** against the verified, adapted QuickJS programs. This tests the Studio adapter, not physical Pixelblaze hardware. A comparison must also see a nonblack sample; two equally dark backends are insufficient. The other native ports have separate tests and are not included in this pixel-equivalence total.

This check also caught three previously registered effects, **fireblobs**, **scrolls** and **slowflies**, writing fractional array properties rather than integer LED indices. Their regenerated modules and previews are fixes, not additions. The final cross-check covered all 298 Pixelblaze revisions at 64 timestamps per configuration: 38,144 frames and 25,175,040 exact RGB matches.

### Native equivalence and timings (macOS, release)

`RGB_PACK_FRAMES=1000 cargo run --locked -p transpiler -- validate` compared both parameter sets on all 348 digests. The 696,000 frames covered 459,360,000 RGB samples, with **zero differences**. This includes the 132 centers and 528 corners in the adapter grid, deterministic time, changing spectrum data, history shifts, and reverse mapping. It is not a proof for every possible parameter value.

`cargo run --locked -p transpiler -- benchmark`: medians of three independent runs after 8 warm-up frames, 120 timed frames each. Same 132 sites, synthetic audio, ordinary QuickJS canvas rendering (not loop playback) versus Rust. The ratio column is the median of the individual run ratios.

| Effect | QuickJS µs/frame | Rust µs/frame | Speedup |
|---|---:|---:|---:|
| WLED / Fire 2012 | 1112.26 | 6.68 | 168.6× |
| WLED / PS Attractor | 592.18 | 2.19 | 270.4× |
| LedFx / Scroll | 574.15 | 1.83 | 314.4× |
| OpenRGB / Clock | 626.69 | 1.69 | 364.4× |
| FastLED / Audio | 587.03 | 2.29 | 253.3× |

These are rendering costs only, not whole-app CPU reductions. No preview drawing, device writes or system audio capture were timed. In particular these numbers do not estimate the cost of replaying an already built loop.

### Local Pixelblaze modules

The original benchmark of the [local Pixelblaze pipeline](../tools/transpiler/README.md#pixelblaze-local-generation-and-promotion) checked all 238 installed revisions against their source digests and generated Rust files. That run preceded the additional adaptations above. Each candidate ran at 1,000 timestamps with each of two parameter sets, for 476,000 frames. **All 314,160,000 RGB samples matched exactly** on this Mac, including overlapping columns and fractional row edges. The standard acceptance threshold is at most one unit per channel.

Release renderer benchmark on this Mac, 238 patterns, 132 output points, 8 warm-up and 120 timed frames per backend per pattern: **881.35 µs/frame in direct QuickJS vs 7.47 µs/frame in Rust** (ratio of means: 118×). This excludes hardware, UI and real audio capture; it is not a comparison with replay of a cached loop.

The harness fixes the initial random seed, controls the clock, supplies repeatable spectrum data, and exercises delta clamping, history, sliders and resolution of callback tables. Identical samples do not imply identical random runs on separate launches or exhaustive coverage of every slider combination. The normal worker test checks KITT with a paused remap and duplicate positions. Native patterns run independently of both the QuickJS loop cache and the live JavaScript renderer.

### Local Lightscript modules

The [Canvas pipeline](../tools/transpiler/README.md#lightscripts-native-canvas-modules) produced 178 native candidates out of 188 installed source revisions: 122 visual, 42 audio and 14 interaction/sensor revisions. Eight further catalog revisions were not installed. These figures are for default settings. A revision can still fall back on individual unsupported choices: for example, Flags of the World renders 23 geometric flags natively and leaves its 13 image-backed options to QuickJS.

All 178 passed: **9,043,968 matching RGB samples** from 32,768 frames. The sum of measured render times on this Mac was **190.184 s for QuickJS vs 48.959 s for Rust (3.88×)**. This measures the same frame and input sequence in both backends, not application CPU usage, startup cost, hardware throughput or cached playback. The ratio is heavily influenced by Flags of the World (61.25 s vs 0.023 s); Music Studio, which still rasterizes many of the same paths, took 8.65 s vs 7.67 s. A separate four-frame check with independent audio subscriptions passed for every revision (565,248 samples).

The release comparison uses 276 LED sites (including edges and duplicates), 64 frames per configuration, seeded randomness, simulated time, synthetic spectra and repeated taps. It varies controls and also exercises the separate modes of Key Pack, Static Pack, Audio Pack and the supported multi-scene effects. Each RGB sample must match exactly. The reference is Studio's QuickJS host: neither backend supplies hardware sensors that this host does not expose.

Custom Color Cycle is intentionally stepped at default settings. Speed 12 selects 1,000 ms and the original transition test is strictly greater than that duration. With interpolation enabled, red to orange reaches RGB (255, 64, 0) halfway through. The native worker uses scaled layer time, so pausing or changing playback speed does not require the JS loop recorder.

## QuickJS loop cache — 26 December 2026

Hover over the badge next to the active effect in the Effects panel or a layer row. The purple rocket means native rendering. The orange turtle means live rendering, not a measured slowdown. The yellow hourglass distinguishes recording and checking in its tooltip. A green lightning bolt means two complete matching passes; a blue one means an approximate seam. The tooltip shows capture length, simulated search time out of 600 seconds, measured precompute duration and throughput, period in effect time, retained memory, reason and the two rolling rates. Publication by the compositor and hardware write FPS are separate.

- The worker analyzes the script bodies with Tree-sitter before caching. Local numeric indices, static object fields, class constructors and direct Date.now() calls are eligible. Wall time sets the initial animation phase; replay repeats recorded frames rather than resynchronizing with wall time. No recording survives a restart. Unverified keys and global access, dynamic evaluation, reactions, audio, sensors and calendar reads stay live. Diagnostics prefer identifiable live inputs over ambiguous index operations. The host also notices indirect reads of the audio property. An unused local clock fraction inserted by some generators is allowed only if its binding is never referenced. Randomness alone does not disqualify an animation.
- Each worker stores RGB samples in output order, including duplicates, and timestamps, not the canvas or preview-only pixels. The 16 MiB per-instance ceiling covers reserved sample records and RGB payload, not allocator overhead, the VM or temporary rendering buffers. Storage stops at 9,000 samples, 300 simulated seconds or capacity. Verification can continue for another 300 simulated seconds. The wall-clock safety limits remain in force. Pause freezes layer time and suspends the precomputation, releasing its slot, but does not extend the wall deadline. If too few frames exist for a seam, the worker stays live.
- The verifier uses hashes only to reject unequal frames. Every ordered pair must match exactly on every RGB channel for at least 24 frames per pass spanning at least 750 ms of effect time, with some variation. The boundary gap must match the initial interval within 50% + 2 ms. Corresponding intervals tolerate 35% + 2 ms and cumulative drift 75% of a frame + 2 ms. This is empirical, not a guarantee against later divergence.
- The fallback scores first-to-current seams immediately and scans other pairs incrementally (650 µs budget per tick). Of the pairs examined it favors spans of at least 10 seconds, then the lowest integer mean squared channel error, lower combined endpoint brightness and longer duration. Minimum: 24 samples and one second. A seam can remain visible. Replay follows scaled timestamps, reconstructs preview-only sites by nearest LED and uses the configured mapping rate capped at 30 FPS.

### Accelerated precomputation (macOS, release)

The first live frame is published **before** queuing the simulation. While the normal worker continues to render, one private QuickJS context per active job computes frame n at n × 1000/30 ms without a frame-rate sleep. The limit is two simultaneous simulations for Studio, separate from the live display workers. Timers, animation callbacks and performance.now use simulated time. Date.now starts at the activation epoch and advances in whole simulated milliseconds. Only eligible simulations receive this override. Randomized effects may differ between the live and simulated contexts.

A generation change cancels obsolete calculations, including via the QuickJS interrupt handler. Preview-only changes do not discard a timeline with unchanged LED outputs. The worker takes ownership of the completed LED cache without copying its buffers. A verified loop is aligned to the scaled playback clock, not the end of the fast-forward run. An approximate loop starts at its chosen seam. Simulation errors leave the foreground renderer live.

The seam search precomputes RGB channel totals and uses a lower bound on squared error to skip candidates that cannot win. Every possible winner still receives an exact spatial RGB comparison. These totals count toward the 16 MiB ceiling.

Run the worker measurement with Custom Color Cycle installed, then the separate four-worker concurrency test:

```sh
cargo test --locked --release -p nexus-studio accelerated_hidden_precompute -- --ignored --nocapture
cargo test --locked --release -p nexus-studio multiple_layers_share -- --ignored --nocapture
```

Median of three isolated runs, 87 output points, no preview or Bridge. First frame and first cached publication are observed by polling at 4 ms intervals. Compute time measures the simulation, not CPU time. These results depend on the script and machine.

| Effect | First frame | Simulated | Compute time | First cached publication | Result |
|---|---:|---:|---:|---:|---|
| Custom Color Cycle, defaults | 5.0 ms | 14.43 s | 17.8 ms | 38.3 ms | Verified, 7.23 s period |
| Random RGB fixture | 4.8 ms | 600 s | 1.59 s | 1.61 s | Approximate, 18,000 ticks |

The four-worker test checks that all four publish live, only two compute ahead, pausing releases the slots, and parameter changes cancel old work.

### Historical baseline before acceleration (macOS, release)


The following baseline predates the separate simulation context. The same command now includes an additional 120 simulated ticks in the capture phase, so its capture cost is not directly comparable. Run three times, alone, from the repository root:

```sh
cargo test --locked --release -p nexus-studio hidden_loop_benchmark -- --ignored --nocapture
```

Per-column medians for 120 publications per phase, 87 keyboard points, no preview, no Bridge or physical writes. A periodic QuickJS fixture paints 64 stripes per tick, with a deterministic 30 Hz effect clock and real sleeps. The baseline uses the same worker frame and publication functions, disabling recording after initialization; it is not an older Studio binary. Capture includes setup, two 60-frame passes, validation and compaction. Replay reuses the resulting loop (18,540 bytes). Counters cover the test process via macOS proc_pid_rusage and getrusage; RSS is sampled at phase end.

| Phase | Wall s | Cycles | Instructions | CPU ms | RSS MiB | FPS |
|---|---:|---:|---:|---:|---:|---:|
| Direct | 4.374 | 103,660,498 | 297,688,340 | 46.487 | 15.89 | 27.44 |
| Capture + validation | 4.354 | 101,169,772 | 307,881,981 | 46.509 | 16.16 | 27.56 |
| Verified replay | 4.346 | 6,642,366 | 2,581,122 | 3.477 | 16.16 | 27.61 |

On this fixture replay used 92.5% less process CPU time per 120 frames. Recording took 3.4% more instructions than direct; the 0.022 ms CPU difference is below run-to-run variation. This short periodic case does not estimate ten minutes of unsuccessful searching, whole-application savings, or output-device power. Actual FPS includes OS scheduling delays.

### Effect categories and eligibility

The library, Marketplace and layer picker distinguish **Audio**, **Interaction/sensor** and visual scripts. Audio takes priority when an effect also handles taps. Imported scripts use the syntax analysis; catalog metadata is checked against installed source revisions by the optional test below. A visual label is not a promise of cache eligibility.

For Pixelblaze only the exact bundled compatibility wrapper, with or without the bundled helpers, is exempt from analysis. The pattern body is still checked. Reading clockHour, clockMinute, clockSecond or clockWeekday keeps the pattern live; merely defining them in the wrapper does not. Audio hooks change the wrapper signature and trigger full analysis.

### Revision-specific decisions

The [review table](../assets/catalogs/loop-reviews.tsv) records the exact SHA-256 of loaded HTML **after** helper expansion. Its 124 exceptions cover local buffers, nested matrices, function tables, parameter lookups, local object code and one unused listener. The reason is visible in the badge tooltip. Neither a title nor a raw installation ID grants an exception. An edit returns the new revision to the normal analyzer. Do not copy a previous approval to a new digest. Unknown scripts stay live if the analyzer cannot establish independence.

Audio, sensors, calendar reads and parse failures take precedence over a table entry. Static Pack declares a mouse helper but never installs the listener. Random Pack uses both interactions and a wall-clock schedule. Two legacy Pixelblaze downloads (twinkle and cube fire 3D) include an unused generated audio hook: the former mentions the spectrum only in a comment; the latter declares two unused variables. Studio preserves the original download and checks its digest before removing only that generated hook in memory. The exact source used by the renderer is what the analyzer sees.

With a local Marketplace library, run:

```sh
cargo test --locked --release -p nexus-studio -- --ignored --nocapture --test-threads=1 installed_loop_decisions installed_marketplace_categories smoke_test_installed_loop_candidates
```

The first test writes [the per-effect audit](../target/quickjs-cache-audit.tsv) locally, including the catalog and loaded-source digests. It rejects unresolved decisions and tests that appending whitespace removes each manual override. The second verifies category metadata against the installed scripts. The third renders the admitted revisions at default settings in isolated QuickJS using the simulated clock at 0, 34, 68, 1050, 15000 and 301000 ms, without opening system audio or sending RGB. It checks the sample count, audio-read signal and global tap callback. This is a smoke test, not a ten-minute run or a guarantee of periodicity.

Historical sample before adding the new ports: 669 installed Marketplace revisions, not including the bundled effect or personal imports. The [author folders and manifests](../tools/transpiler/README.md#sources-and-layout) determine which optional renderers are compiled. The table compares registry configurations; the current tree includes both generated families.

| Decision | Packs only | With Pixelblaze | With Pixelblaze and Lightscripts |
|---|---:|---:|---:|
| Native Rust | 243 | 481 | 659 |
| Cache eligible: static analysis | 224 | 88 | 1 |
| Cache eligible: reviewed exception | 123 | 36 | 3 |
| Direct: audio | 56 | 46 | 4 |
| Direct: interaction | 10 | 10 | 1 |
| Direct: interaction and clock | 1 | 1 | 1 |
| Direct: sensors | 5 | 5 | 0 |
| Direct: time of day | 7 | 2 | 0 |

With both local families, four effects can start a QuickJS capture and six keep direct QuickJS rendering. Cache eligibility does not guarantee a verified periodic loop. The installation audit lists each decision and its exact source revision.
