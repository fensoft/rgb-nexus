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
