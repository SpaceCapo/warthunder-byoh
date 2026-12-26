# War Thunder BYOH cross-platform HUD review

Reviewed the committed product tree at `b9062e7` on 2026-12-26 UTC. This was a repository review, not a PR verdict. The reported symptoms were unreliable macOS and Linux behavior and a solid Windows experience. The exact desktop failures were not reproduced. The shared localhost telemetry, cached snapshots, and configurable indicators are worth keeping; the clearest problems are in native window behavior and package setup.

## Findings and status

| Priority | Finding | Status |
|---|---|---|
| P1 | **macOS fullscreen:** the HUD set both `FullScreenPrimary` and `FullScreenAuxiliary` in `crates/overlay/src/platform.rs`. AppKit marks these as mutually exclusive; the primary bit was mislabeled `Transient`. | Fixed in code on `feature/mac-fixes`: use named AppKit flags, including `FullScreenAuxiliary` only. Native Spaces behavior remains to be verified. |
| P1 | **macOS first launch and updates:** `Makefile` packages the FM snapshot in `Contents/MacOS/fm/`, but setup and data loading expect `~/Library/Application Support/warthunder-byoh/`. The old updater targeted the bundle while reload read the user directory. Fresh offline installs could get stuck at the required download. | Fixed in code: seed the default writable root before setup, and have the loader, version reader, update check, installer, and reload resolve the same active root. |
| P1 | **Linux Wayland:** winit prefers native Wayland when both backends are available. Ordinary Wayland toplevels cannot honor the HUD's requested always-on-top level or absolute positioning in `crates/overlay/src/main.rs`. | Open. Establish a composited X11 + borderless game baseline first. Offer a detached Wayland HUD separately; compositor-specific overlay support is a separate project. |
| P2 | **Linux input:** `crates/overlay/src/platform.rs` leaves click-through unimplemented. Drawing transparent pixels on hide doesn't disable input, so an invisible HUD can still intercept clicks. The Insert toggle is only handled by HUD windows. | Open. Use winit hit-testing, make hidden windows non-interactive, and expose positioning/unlock in Settings. |
| P2 | **Linux artifacts:** the glibc and musl alternates in `Makefile` run the CLI poller, not a graphical fallback. `README.md` advertises a `make linux` target that doesn't exist. | Open. Document one Linux GPU HUD install path and label the pollers explicitly. |

## macOS storage behavior

- The release bundle layout is unchanged. The first launch copies its two CSVs and `version`/`version_tag` into Application Support, preserving the `fm/` subdirectory. This copy needs no network or writes inside the signed app. It doesn't replace an existing database, alter existing configuration, or populate an explicit `--fm-dir`.
- Seeding reads all four source files before publishing anything. It publishes the data CSV last (setup's readiness marker). A later launch can finish a partial seed if the existing files match the bundled snapshot. A conflicting partial snapshot is left untouched rather than mixing versions.
- For users who already downloaded FM data into Application Support, that data remains in use. If a previous build wrote a newer snapshot only inside its app bundle, it is not merged over the user copy; install the update for the active root via Settings instead.
- No Windows renderer, Linux windowing code, or 16 ms poller change is part of this branch. Normal update **checks** still contact GitHub; only the bundled first-launch seed is offline.

## Verification and release check

- **Passed on Linux:** `cargo test --locked --offline` and `cargo test --locked --offline --workspace --features overlay/gpu` each ran 52 passing tests. New seed tests cover bundle discovery, offline seeding and CSV loading, existing config and newer data preservation, a missing bundle member, and a recoverable or conflicting partial seed. Linux tests do not execute AppKit.
- **Not run:** macOS cross-build (Docker integration unavailable), native macOS or Windows launch, live War Thunder, and desktop behavior on X11 or Wayland.
- **Before calling macOS fixed on release:** build `make mac-app`; use a fresh macOS user profile with networking disabled and verify the app can get past setup using the example configuration and bundled FM data. Repeat with existing config and a newer installed database, checking neither is overwritten. On a networked test run, try a Settings FM update and confirm the displayed tag and loaded values agree after reload. Verify HUD creation, placement, focus changes, and input in both borderless and native fullscreen modes, including leaving and re-entering the game's Space. Use Windows GPU/GDI launch smoke checks before release.
- The package format did not change and no user action is needed for a normal upgrade. To roll back, restore the previous app bundle; leave Application Support intact, since it holds the user's configuration and writable database. No deployment or data migration on a live installation was performed during this work.
