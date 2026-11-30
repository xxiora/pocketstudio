# PocketStudio: what this fork is

PocketStudio is an Android-only fork of rustudio. Desktop targets are not
maintained here: the desktop code stays in the tree (the Android build
compiles the same library), but nothing is tested or fixed for it, and
`.github/workflows/ci.yml` runs only when started by hand.

## Licence

rustudio is MIT OR Apache-2.0. This fork keeps both licence files and the
original copyright line in `LICENSE-MIT`, adds its own beneath it, and keeps
`CREDITS.md` and the "not affiliated with Roblox" notice. Vendored crates in
`vendor/` keep their own licences. "Roblox" and "Roblox Studio" are
trademarks of Roblox Corporation; the app's name and package do not use them.

## What changed from rustudio-android

| Change | Where |
|---|---|
| App name PocketStudio, package `dev.pocketstudio.app` (installs beside the original) | `crates/rustudio-android/manifest.yaml` |
| Battery and heat saver: the frame limit steps down to 45 FPS when the phone runs warm and 30 FPS when it is hot or Android's battery saver is on. Performance > Battery and heat saver (Automatic / Off), `RUSTUDIO_PERF_POWER=off` | `src/android/power.rs`, `crates/rustudio-core/src/rustudio_settings.rs` (`power_ceiling`, tests), `src/app.rs` `pace_frame` |

The Java IME bridge keeps its class name `dev.rustudio.studio.ImeBridge`: it
is loaded from an in-memory dex by name (`src/android/ime.rs`), so it does
not have to match the app's package, and renaming it means rebuilding
`assets/android/ImeBridge.dex`.

## Status

Written without a Rust toolchain at hand: nothing here has been compiled yet.
Push to GitHub and let `.github/workflows/android.yml` build; read the first
failure before changing anything else.

## Roadmap (from docs/ANDROID.md "Later steps" and docs/ENGINE-GAPS.md)

Phone-first editor:
- `ScreenInsets.DeviceSafeInsets`, so the 3D view can run under the camera
  cut-out with only the GUIs inset.
- A portrait layout (the manifest is `sensorLandscape` today).
- Touch-sized Explorer and Properties rows, a bottom toolbar.
- GuiObject `TouchLongPress / Pan / Pinch / Rotate / Swipe` and
  `UserInputService.TouchDrag`.

Performance, battery, heat:
- Show the saver's state in the editor (a small indicator).
- Use the thermal headroom API (API 30+) to step down before the status
  changes.
- A "phone" quality preset tuned from device measurements.
