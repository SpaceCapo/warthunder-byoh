# War Thunder BYOH cross-platform HUD review

Reviewed the committed product tree at `b9062e7` on 2026-12-26 UTC. This was a repository review, not a PR verdict. The reported symptoms were unreliable macOS and Linux behavior and a solid Windows experience. The exact desktop failures were not reproduced. The shared localhost telemetry, cached snapshots, and configurable indicators are worth keeping; the clearest problems are in native window behavior and package setup.

## Findings and status

| Priority | Finding | Status |
|---|---|---|
| P1 | **macOS fullscreen:** the HUD set both `FullScreenPrimary` and `FullScreenAuxiliary` in `crates/overlay/src/platform.rs`. AppKit marks these as mutually exclusive; the primary bit was mislabeled `Transient`. | Fixed in code on `feature/mac-fixes`: use named AppKit flags, including `FullScreenAuxiliary` only. Native Spaces behavior remains to be verified. |
| P1 | **macOS first launch and updates:** `Makefile` packages the FM snapshot in `Contents/MacOS/fm/`, but setup and data loading expect `~/Library/Application Support/warthunder-byoh/`. The old updater targeted the bundle while reload read the user directory. Fresh offline installs could get stuck at the required download. | Fixed in code: seed the default writable root before setup, and have the loader, version reader, update check, installer, and reload resolve the same active root. |
| P1 | **Linux Wayland:** winit prefers native Wayland when both backends are available. Ordinary Wayland toplevels cannot honor the HUD's requested always-on-top level or absolute positioning in `crates/overlay/src/main.rs`. | Addressed on `feature/fix-linux`: use movable detached panels on native Wayland, and expose `--x11` for Xorg/XWayland overlays. Automatic native Wayland game overlays remain out of scope. |
| P2 | **Linux input:** `crates/overlay/src/platform.rs` left click-through unimplemented. Drawing transparent pixels on hide didn't disable input, and the Insert toggle was only handled by HUD windows. | Fixed in code on `feature/fix-linux`: set winit hit-testing, disable pointer input on hidden HUD content, and keep a reversible control in Settings. |
| P2 | **Linux artifacts:** the glibc and musl alternates in `Makefile` run the CLI poller, not a graphical fallback. `README.md` advertises a `make linux` target that doesn't exist. | Open. Document one Linux GPU HUD install path and label the pollers explicitly. |

## macOS storage behavior

- The release bundle layout is unchanged. The first launch copies its two CSVs and `version`/`version_tag` into Application Support, preserving the `fm/` subdirectory. This copy needs no network or writes inside the signed app. It doesn't replace an existing database, alter existing configuration, or populate an explicit `--fm-dir`.
- Seeding reads all four source files before publishing anything. It publishes the data CSV last (setup's readiness marker). A later launch can finish a partial seed if the existing files match the bundled snapshot. A conflicting partial snapshot is left untouched rather than mixing versions.
- For users who already downloaded FM data into Application Support, that data remains in use. If a previous build wrote a newer snapshot only inside its app bundle, it is not merged over the user copy; install the update for the active root via Settings instead.
- The macOS fixes didn't touch the Windows renderer, Linux windowing code, or 16 ms poller. Normal update **checks** still contact GitHub; only the bundled first-launch seed is offline.

## Verification and release check

- **Passed on Linux:** `cargo test --locked --offline` and `cargo test --locked --offline --workspace --features overlay/gpu` each ran 52 passing tests. New seed tests cover bundle discovery, offline seeding and CSV loading, existing config and newer data preservation, a missing bundle member, and a recoverable or conflicting partial seed. Linux tests do not execute AppKit.
- **Not run:** macOS cross-build (Docker integration unavailable), native macOS or Windows launch, live War Thunder, and desktop behavior on X11 or Wayland.
- **Before calling macOS fixed on release:** build `make mac-app`; use a fresh macOS user profile with networking disabled and verify the app can get past setup using the example configuration and bundled FM data. Repeat with existing config and a newer installed database, checking neither is overwritten. On a networked test run, try a Settings FM update and confirm the displayed tag and loaded values agree after reload. Verify HUD creation, placement, focus changes, and input in both borderless and native fullscreen modes, including leaving and re-entering the game's Space. Use Windows GPU/GDI launch smoke checks before release.
- The package format did not change and no user action is needed for a normal upgrade. To roll back, restore the previous app bundle; leave Application Support intact, since it holds the user's configuration and writable database. No deployment or data migration on a live installation was performed during this work.

## Linux follow-up verification

- Default Linux workspace suite: 52 passed. GPU workspace suite: 53 passed, including the detached-mode focus and mission visibility test.
- WSLg XWayland smoke with software Vulkan: launched the actual GPU binary with `--x11`; queried the HUD's X11 input shape and observed zero rectangles when hidden, one when visible and unlocked.
- WSLg native Wayland smoke: observed the detached toplevel and an empty input region requested for hidden HUD content. A short software Vulkan launch completed, but repeated launches were not reliable: WSLg logged Weston terminating with signal 11 in failed runs. This does not establish native Wayland stability; use `--x11` as the workaround on that WSLg setup.
- Still to verify on a native Linux desktop with War Thunder: borderless stacking, focus changes and repositioning with the HUD unlocked, and lock/unlock through Settings. Verify on both an X11 session and a Wayland compositor. The 16 ms poller interval did not change.

## macOS release build failure

[GitHub Actions job 160482852917](https://github.com/SpaceCapo/warthunder-byoh/actions/runs/51906847595/job/160482852917) failed at `8b7c8ec`: `ring` could not invoke `x86_64-apple-darwin25.1-clang`. The exact osxcross image in the job uses SDK 26.5 and Darwin 25.5 tool names; the old Dockerfile still specified SDK 26.1 and Darwin 25.1. Separately, a trailing `|| true` hid the compiler failure from Make and let packaging proceed without a binary.

The builder now pins the inspected image, uses its matching Ubuntu base, and configures version-independent compiler aliases plus SDK and archiver paths derived from the pinned image. The Docker image build tests compiling, linking and archiving for both CPU architectures and checks its universal probe with `lipo`. `make mac-app` now stops if compilation, universal-binary validation, or an asset copy fails.

Verified the exact image's tool and SDK paths by inspecting its registry layer, and injected a compiler failure into the Make recipe with a stale binary present: packaging did not run. Both Linux test suites passed again (52 default, 53 GPU). The actual revised Docker cross-build and native Mac testing remain pending; Docker integration was unavailable locally.
