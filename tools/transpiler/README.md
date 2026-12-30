# Native effect generator

This developer tool translates the **RGB Hub adaptations** in [packs.json](../../assets/catalogs/packs.json) and selected, verified [Pixelblaze](#pixelblaze-local-generation-and-promotion) and [Lightscript](#lightscripts-native-canvas-modules) revisions, not arbitrary Marketplace downloads. A standard Studio build reads the versioned Rust files and generates only a registry under Cargo's output directory. Neither Rust nor the transpiler is required on a user's machine.

## Sources and layout

All converted modules live directly under [effects](../../effects), grouped by source project for packs and by verified Git author for individual scripts. No folder name is used as an effect ID. Headers record the source project or verified Git author, repository URL, full commit and the SHA-256 of the installed HTML. Git author names are display names, **not necessarily the repository owner**.

- **Lightscripts:** [catalog](../../assets/catalogs/lightscripts.json) fields `gitAuthor` and `gitCommit` pin the commit that supplied the matching file content. Verify the file path and exact installed bytes against the repository history before filling these fields. A branch name alone is not a revision. Example: [Clock](../../effects/Gabriele%20Russo/clock.rs).
- **RGB Nexus adaptations:** the Git source is the recipe in [packs.json](../../assets/catalogs/packs.json), not the external project's own implementation. Each project has its own directory: [OpenRGB](../../effects/openrgb), [WLED](../../effects/wled), [LedFx](../../effects/ledfx) and [FastLED](../../effects/fastled). The project name prefixes the internal module ID, not the filename. The header identifies the upstream repository separately from the local recipe commit; the catalog maintainer is not credited as the plugin author.
- **Pixelblaze:** every header links to its ElectroMage page. When a matching Git version is known, record `gitAuthor`, `gitRepo`, `gitCommit` and `gitPath` in the [catalog](../../assets/catalogs/pixelblaze.json). The [ZRanger1](../../effects/ZRanger1) matches were compared after removing the same export keywords as the importer, normalizing line endings and trimming outer whitespace. For [patterns without a verified Git version](../../effects/Pixelblaze), the Git fields are explicitly **catalog only** and do not claim authorship of the pattern. Explicit pattern credits are separate.
- **Handwritten ports:** `nativePort` marks the sixteen pack renderers with their own control schemas, not generated recipes. The header pins the upstream implementation; the catalog digest remains the saved ID. Source notices are in the corresponding project folders. Do not overwrite these files when regenerating recipes.
- **Studio inputs:** [screen](../../studio/src/desktop/screen_effects.rs), [local media](../../studio/src/desktop/media_effects.rs) and [Windows telemetry](../../studio/src/desktop/iracing.rs) have dedicated native cards, not simulated JS inputs. They register by exact revision in [Studio](../../studio/src/desktop/builtin.rs) and do not need offline JavaScript metadata.
- **Manual presets:** [native](../../effects/native) is not generator-owned.

The two manifests [pixelblaze.sha256](../../effects/pixelblaze.sha256) and [lightscripts.sha256](../../effects/lightscripts.sha256) contain the SHA-256 of the generated Rust bytes and a relative `author/module.rs` path. They select different renderers even when authors share a folder. Neither generator removes unrelated modules. Keep LF line endings and rebuild after updating generated files. The [attribution emitter](src/origin.rs) works offline; when importing new recipes or pattern pins, update their catalog reference to the matching Git revision.

### One implementation, separate catalog entries

Every revision keeps its own ID, origin, control schema and state. A generated Lightscript module holds the revision-specific data and references reviewed Rust fragments under [effects/kernels](../../effects/kernels) with `light_kernel!`. Edit the fragment, not a copy in the transpiler or an individual generated wrapper. For example, both generations of OmniSpectrum Pro and SpectraPulse Studio use [one equalizer implementation](../../effects/kernels/eq/omni.rs) with a per-version mode constant. The kernel directory does not add entries to the library.

The wrapper header pins each referenced fragment's SHA-256. The generator and Studio build check the same pins, including for staged candidates. Editing a shared fragment invalidates the affected wrappers until they are regenerated and validated. Do not update the manifest by hand.

The Pixelblaze compiler emits literal arguments directly while evaluating non-literal arguments once, in order. Patterns with the exact same 95-character initialization sequence share [one glyph table](../../src/effects/compiled/ascii.rs). Any changed glyph keeps the custom sequence. Only patterns that use the shared table pin its checksum.

## Offline library cards


The app joins the compiled registries to [native.json](../../assets/catalogs/native.json) by the original SHA-256, not the title, project, installation marker or the adapted Pixelblaze hash. Only matching revisions are built-ins. Gallery entries contain an 87-LED thumbnail and, for Canvas effects, control descriptors; they do not contain executable script bodies. The old `market:<digest>` IDs still resolve in both the base worker and layers. Uncompiled variants and user imports retain their Marketplace behavior. Settings unsupported by a native renderer still require the original verified source for a QuickJS fallback.

After generating new modules, rebuild the cards with the verified original Lightscript and Pixelblaze sources present in the developer cache. This is a developer export only; ordinary users never need those files to run compatible native settings.

```sh
RGB_EXPORT_LIBRARY=1 cargo test --locked --release -p nexus-studio export_native_library -- --ignored --nocapture
cargo test --locked -p nexus-studio gallery_tracks_compiled_revisions
```

## Workflow



Run at repository root with Rust and rustfmt installed:

```sh
cargo run --locked -p transpiler -- audit
cargo run --locked -p transpiler -- generate
cargo run --locked -p transpiler -- validate
RGB_PACK_FRAMES=1000 cargo run --locked -p transpiler -- validate
cargo run --locked -p transpiler -- benchmark
```

- **audit** rebuilds the canonical HTML in memory, checks its SHA-256, lowers supported recipes, formats in a temporary directory, and compares against the checked-in modules. It reports obsolete files without modifying them.
- **generate** writes changed modules and removes obsolete files bearing the generated header, only inside the four managed project directories. Edit the recipes or generator, not the output. Add your own code outside the managed output, e.g. [native/rainbow.rs](../../effects/native/rainbow.rs).
- **validate** compares the generated Rust against QuickJS + canvas in a release test. It exercises every alias, two parameter sets, varying spectrum input, a deterministic wall clock, and five sites per cell (center and corners). It reports exact differences and fails if any color channel differs by more than one. The default is 12 frames per configuration. Set RGB_PACK_FRAMES to 1000 for 2,000 frames per revision. Do not ship a new kernel if validation fails.
- **benchmark** measures per-frame costs on representative visual, clock and audio effects after warm-up, without opening audio devices or writing LEDs.

## How a revision becomes native

1. [The canonical adapter](../../studio/src/desktop/store/adapt.rs) is used by both the installer and the generator. Each version must match its catalog digest. The generator accepts only known families with the RGB Hub adaptation license.
2. [The lowering pass](src/lower.rs) parses JavaScript with Tree-sitter. Supported forms include numeric and boolean arithmetic, comparisons, conditional expressions, bounded loops, palette and history reads, and explicitly recognized math calls. Point-independent pure calls move to the frame update. Unsupported syntax is reported, not copied into Rust.
3. [The emitter](src/emit.rs) produces a file per source revision directly in its project folder. Example: [Gravimeter](../../effects/wled/gravimeter.rs). Equivalent recipe and audio flag pairs reuse a kernel but retain their own metadata and SHA, e.g. [Magnitude](../../effects/ledfx/magnitude.rs). Multiple identical catalog rows with the same digest are one revision.
4. [The build script](../../build.rs) scans the Rust files and assembles the registry deterministically. Each module exports an INFO descriptor conforming to [the shared interface](../../src/effects/compiled.rs). The existing native preset indices are unchanged.
5. Studio resolves built-ins without accessing downloaded HTML. For a registered digest and compatible parameters, the base effect and each layer get separate Rust instances. configure prepares controls, update advances time and live inputs, and render computes one color per distinct sampled grid cell. During a paused remap the worker resamples the current state without advancing it. The original 22 × 6 overlapping canvas rectangles are mapped directly to LED sites without allocating a canvas. Clock and audio inputs remain live.
6. Unknown or modified scripts keep the normal QuickJS path and its existing eligibility checks. No code is compiled from downloaded or imported files at runtime. Pixelblaze and Lightscripts have separate local pipelines below.

## Pixelblaze: local generation and promotion

The catalog identifies a pattern revision but does not embed the third-party program. To regenerate modules, use a developer cache containing the original patterns, then run the following from the repository root. Generation uses no downloads. The catalog label “Pixelblaze JS” alone does not establish redistribution terms. Check the original licenses before distributing a binary that contains these patterns.

```sh
cargo run --locked -p transpiler -- pixelblaze generate
cargo build --locked --release -p nexus-studio
cargo run --locked -p transpiler -- pixelblaze audit
cargo run --locked -p transpiler -- pixelblaze validate
cargo run --locked -p transpiler -- pixelblaze benchmark
```

- **generate** verifies each installed HTML against its catalog digest and the adapter template. It compiles the JavaScript pattern body, not the canvas wrapper, with static numeric bindings, alias-preserving typed arrays, bounded loops, finite function dispatch, and per-instance Rust state. Unsupported constructs keep QuickJS.
- The generator formats candidates with rustfmt and stages them under `target/pixel-candidates/pixelblaze/`. **prepare** stops here; it does not activate anything. The validator uses a separate Cargo build with the candidate registry. It compares default and altered sliders, clamped frame deltas, fixed calendar values, seeded pseudo-random streams, and synthetic audio. Generation requires at least 1,000 frames per configuration. Only completed comparisons within one unit per RGB channel are promoted. Missing or inconsistent test results abort promotion.
- The build checks the Rust files against `effects/pixelblaze.sha256`. Unlisted or altered files are skipped. When loading external HTML the runtime also checks its SHA-256 after applying compatibility helpers. A manifest is a consistency check, **not** a code signature. Keep the source tree trusted.
- **audit** checks the generated modules against the current compiler and installed patterns. **validate** rechecks the active kernels (48 frames per configuration by default, configurable via `RGB_PIXEL_FRAMES`). **benchmark** compares render costs on 132 output points without the UI, hardware writes or real audio capture. The detailed local reports are `target/pixelblaze-audit.tsv` and `target/pixelblaze-validation.log`.
- Regenerate and rebuild after installing new revisions or updating the compiler or math runtime. A checkout without the optional local modules continues to run Pixelblaze via QuickJS.

### Rechecking adapted revisions

For an isolated import, put original Pixelblaze API responses in `$RGB_PIXEL_INPUT/originals/<pattern-id>.json`. Keep this directory outside the user library. The audit reconstructs the original wrapper and checks the catalog SHA-256 **before** applying the [compatibility rules](../../studio/src/desktop/store/checked_source.rs). The short smoke report is not sufficient for promotion.

```sh
export RGB_PIXEL_INPUT="$PWD/target/pb-port"
cargo test --locked -p nexus-studio audit_pixel_inputs -- --ignored --nocapture
export RGB_EFFECT_FIXTURES="$RGB_PIXEL_INPUT/verified"
cargo run --locked -p transpiler -- pixelblaze generate
RGB_EXPORT_LIBRARY=missing cargo test --locked -p nexus-studio export_native_library -- --ignored --nocapture
cargo run --locked -p transpiler -- pixelblaze audit
```

Only `pixelCompat` revisions use the extra syntax normalization, hardware adaptations and corrected controls. Entries still marked `unsupported` have no usable fallback. The incremental card export keeps existing previews and refuses to drop a card; use `RGB_EXPORT_LIBRARY=fixtures` to refresh cards with verified HTML in the fixture directory, or `1` for a full export. The fixtures override is limited to developer tools and tests.

### Runtime differences from RGB Hub packs

The [Pixelblaze runtime](../../src/effects/compiled/pixel.rs) implements the original adapter's time, HSV, transforms, palette, and noise conventions. [Patterns](../../src/effects/compiled/patterns.rs) run setup and slider callbacks once, then update and draw **all 132 cells in order** before sampling. This is necessary because some draw functions change simulation state. Only the current grid is retained, not an animation loop. Fractional row boundaries and overlapping columns use [the canvas-equivalent blend](../../src/effects/compiled/pixel_raster.rs). Tempo is applied to the clamped frame delta. System time and audio remain live.

The compiler targets the catalog's numeric subset, not arbitrary JavaScript. Arrays are bounded to 65,536 indexed elements and 65,536 additional numeric property keys per buffer. The generated code has a loop budget and a depth guard for recursive subdivision. The comparison is empirical: it cannot guarantee equivalence for every possible control, random seed, audio stream or session length.

## Lightscripts: native Canvas modules

The generator covers translated modules only. Studio also has [handwritten LED adaptations](../../docs/DIAGNOSTICS.md#native-led-adaptations) for exact revisions where the browser host was missing features or a direct LED implementation is more appropriate. They are registered separately from the generated manifest. A missing lowering in the generator's audit does not imply a QuickJS fallback at runtime.

From the repository root with locally installed Marketplace sources:

```sh
cargo run --locked -p transpiler -- lightscripts generate
cargo build --locked --release -p nexus-studio
cargo run --locked -p transpiler -- lightscripts audit
cargo run --locked -p transpiler -- lightscripts validate
```

The [Lightscript compiler](src/lights/mod.rs) is a hybrid, not a general JS compiler. It verifies the complete catalog SHA-256, parses JavaScript with Tree-sitter and uses reviewed, revision-specific Rust implementations. Some lowerings additionally extract typed data from the AST, such as the timing table for Custom Color Cycle, palettes, ribbon geometry, phase increments and static rectangles. A short digest is only a unique dispatch key within the verified catalog. Unknown revisions or unsupported syntax never generate a native implementation by similarity.

The [local promotion pipeline](src/local.rs) is shared with Pixelblaze. **prepare** formats and stages candidates in `target/light-candidates/lightscripts/` without activating them. **generate** runs the [differential tests](../../studio/src/desktop/lights/tests.rs) in a test-only registry, then promotes only passing modules directly into the author folders using `effects/lightscripts.sha256`. Review the original licenses before redistribution. The manifest checks consistency, not authorship. Regenerate and rebuild after updates. No compiler, JS evaluation or precomputation is needed to play an active native effect.

The test compares every RGB channel at 276 sampled sites per frame, including corners and duplicates. It runs at least 64 timestamps per configuration, with defaults, alternate settings and additional pack/scene selections. It controls the date, random seed, audio and taps. Set `RGB_LIGHT_FRAMES` to increase coverage. **benchmark** repeats the comparison with per-renderer timings. The comparison targets Studio's compatibility host, not a browser or another implementation of the effects. It is not a proof for arbitrary inputs or playback durations. See `target/lightscripts-validation.log` and `target/lightscripts-audit.tsv` for the local results and remaining fallbacks.

[Studio's Canvas backend](../../studio/src/desktop/lights.rs) shares the QuickJS rasterizer for paths, text, gradients and compositing. Sparse kernels compute only unique LED sites; a paused remap uses a copy of the pre-draw simulation state for new sites, without advancing the live instance. This is not a loop recording. Animation time follows layer speed and pause; calendar displays read local time. Each effect owns its own controls and state. A source change causes a new digest check. Unsupported controls use QuickJS. An audio-capable kernel subscribes to system audio only after reading its signal; taps go to registered handlers. The current compatibility host exposes no real hardware sensor values. Sensor-specific modules reproduce that host behavior, not a new sensor integration.

### Additional Canvas families and limits

- [Grid and strip effects](src/lights/grid.rs) share state machines for compatible revisions. The two Solar System variants have distinct source hashes. Gamer effects extract their numeric permutation table from the verified script.
- [Audio effects](src/lights/eq.rs) share one implementation for the four OmniSpectrum Pro / SpectraPulse Studio revisions. Legacy and current versions select different branches. [Organic effects](src/lights/organic.rs) include the Music Studio scene renderer and the pigment simulations.
- [Special cases](src/lights/specials.rs) include the local calendar, saved accent and flag renderers. For Flags of the World, a [restricted AST evaluator](src/lights/specials/rectangles.rs) folds constant arithmetic and preserves the order of rectangle draws. Stars, borders and the audio-dependent wave use Rust. The 13 image-backed selections, including Custom, reject native admission and keep the original JS path. No network loader was added.
- The reference is **Studio**, not a generic browser: the JS host invokes readiness handlers but does not automatically invoke every parameter change callback during initialization. In particular, Clock keeps its original startup styles and Flags of our Users uses the initial flag matrix. Matching the reference does not fix those existing limitations. A black screen or an error swatch by itself is not a successful port.

For a short development check of selected staged modules (not a promotion), run:

```sh
cargo run --locked -p transpiler -- lightscripts prepare
RGB_LIGHT_CANDIDATES=1 RGB_LIGHT_ONLY=12ec5bde,c10ef760 RGB_LIGHT_FRAMES=8 \
  cargo test --locked --release -p nexus-studio compare_light_subset -- --ignored --nocapture
```

The full promotion run ignores this selection. The per-revision report distinguishes missing implementations from failed comparisons. The additional tests check every supported flag selection, audio inputs, and admission of edited controls. Stale list options and fractional values on integer-only sliders fall back instead of silently choosing a different mode or truncating an array length.
