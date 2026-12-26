# Phase A — Windows performance baseline

23 December 2026 · Windows NT 10.0.26300 · Intel Core i7-13700KF, 24 logical processors. CPU is process CPU time divided by wall time × 100: 100% is **one logical processor**, not the entire PC. Memory is mean resident working set in MiB, not heap allocation. These are reference measurements, not optimization claims.

## Physical session, before upgrading

Studio and RGB Bridge were already running. A passive 600.04 s sample (120 observations, window hidden throughout) found Studio at **12.174% CPU / 64.32 MiB** and Bridge at **0.898% CPU / 9.25 MiB**. Peak sampled memory was 64.37 and 9.27 MiB, respectively. The selected profile used a Marketplace script, with a global output cap of 60 FPS. Both endpoint snapshots reported the Studio source and one each of Aura, LampArray HID and Kone. The Bridge reported **112.50 successful writes/s across all three outputs**, with no new errors. The pre-upgrade Bridge did not expose per-device FPS or Studio input counts. The machine was also used for compilation; do not compare this sample directly to isolated tests.

To sample the currently running pair without changing the lights or profile, choose the desired scenario in Studio first, then run:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/measure-diagnostics.ps1 -Scenario hidden -Seconds 600
```

The scenario label does not switch profiles. Use `-Studio nexus-studio -Bridge bridge` for executables named by Cargo. The updated Bridge supplies the mean received frame rate, per-interface write rates and counter deltas across the run, plus a final snapshot of recent latency. Run each physical scenario separately with the same devices, power settings and scene for before/after comparisons.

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

Without `-Concurrent` the script runs each case separately to minimize scheduling interference. Use `-Scenarios animated` to select one. The concurrent reference uses five independent pairs of release-mode test processes, each with a private named pipe. It exercises Studio’s render loop, the Slint software renderer at 1100 × 720, the Bridge input path, arbitration and latest-frame sampling. No HID writes, user settings changes or production pipe connections. The audio case uses the bundled AudioSpectrum script with the normal playback input (silence fallback). The absent case has a working Bridge but no output worker. Hidden uses the default animation without drawing the preview.

The test output samples every 16 ms and suppresses duplicate frames. Write FPS excludes startup, so a fixed color sent once can legitimately read zero. The visible cases use headless software drawing and are **not** estimates of normal desktop CPU use. No real device latency, tray cost, hardware discovery, HTTP polling by Studio or driver overhead is modeled here. Match the concurrency mode when repeating measurements.

## QuickJS loop cache — 26 December 2026

Hover over the badge next to the active effect in the Effects panel or a layer row. The orange turtle means live rendering, not a measured slowdown. The yellow hourglass distinguishes recording and checking in its tooltip. A green lightning bolt means two complete matching passes; a blue one means an approximate seam. The tooltip shows capture length, simulated search time out of 600 seconds, measured precompute duration and throughput, period in effect time, retained memory, reason and the two rolling rates. Publication by the compositor and hardware write FPS are separate.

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

Local sample, 669 installed Marketplace revisions (not the bundled effect or personal imports):

| Decision | Count | Reason |
|---|---:|---|
| Eligible | 400 | Static analysis |
| Eligible | 124 | Exact reviewed revisions |
| Direct | 121 | Audio, including mixed audio effects |
| Direct | 10 | Interactions |
| Direct | 1 | Interactions and clock |
| Direct | 5 | Sensors |
| Direct | 8 | Calendar or time of day |

All 524 eligible revisions rendered in the smoke test. All 145 direct revisions have a specific input reason. An eligible effect may still need an approximate seam.
