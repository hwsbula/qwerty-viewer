# Qwerti Viewer

A minimal camera wall for Macs. The window contains only camera video. Controls live in the native Mac menu bar.

## Install

Copy Qwerti Viewer.app to Applications and open it. Qwerti-Viewer-Mac.zip contains the same app for copying to another Mac. This is a Universal release: both Qwerti Viewer and the included video engine contain Apple Silicon (arm64) and Intel (x86_64) code, with only macOS system-library dependencies. No separate player or Homebrew installation is required. The deployment target is macOS 11 or later; the request targets Macs running the latest OS.

The package has a local ad-hoc signature, not an Apple Developer ID signature or Apple notarization. No developer signing identity is available in this environment. A copied or downloaded app may require approval in macOS Privacy & Security before opening. The Apple Silicon package was launched and checked here. Intel code compiled and its architecture and linkage were checked; this host has neither Intel hardware nor Rosetta, so Intel runtime remains unverified.

## Use

On first launch the Add Camera form opens. Paste the complete direct RTSP, RTSPS, HTTP or HTTPS video address that already works in IINA. Addresses and embedded passwords are stored in macOS Keychain; camera names, layout and appearance are stored in `~/Library/Application Support/Luma/cameras.json`. The legacy settings folder and Keychain identifiers are intentionally retained so the rename preserves saved camera connections and preferences.

- **Cameras → Add Camera** (⌘N): save another connection.
- **Cameras → Manage Cameras** (⌘,): edit, reconnect or remove a saved camera.
- **Cameras → Pause All / Resume All** (⌘P), or **Reconnect All** (⌘R).
- **View → Layout**: automatic fitting or one, two or three columns. All cameras fit in the window without scrolling.
- **View → Appearance**: Automatic (System), Light or Dark, remembered between launches.
- **View → Enter Full Screen** (⌃⌘F or F11): use the whole screen.
- **View → Show All Cameras** (⌘0): return from an enlarged camera. Double-click also toggles enlargement; Escape returns to the grid, then leaves full screen.
- **Help → Connection Help**: connection notes and official manufacturer guides.
- **Help → Show Sample Cameras**: optional illustrations labeled SAMPLE. Normal operation never substitutes sample scenes for live feeds.

Hover over a camera to see its name. Live video has no badges, headings, toolbars or footers. A paused or disconnected feed shows only its status. The first camera form can be canceled to leave an empty window; add a camera later from the menu.

Video is silent and is not recorded. Camera support depends on the actual stream address and codec. H.264, HEVC, MJPEG, MPEG-4, MPEG-2, VP8 and VP9 decoding are included. Display is up to 960×540 at 12 fps per camera. Blink account login and creation of a Blink stream are not included; use a working stream from the existing IINA or bridge setup. One TP-Link H.264 RTSP feed was verified in earlier work. Other models and Blink feeds remain untested.

## Build

Source is tracked at [hwsbula/qwerty-viewer](https://github.com/hwsbula/qwerty-viewer).

On a Mac with Rust and Xcode Command Line Tools installed, `cargo build --locked` builds the native development executable. This workspace can also use its ignored dependency cache with `CARGO_HOME="$PWD/.cargo-home" cargo build --offline`.

For the Universal package, install both standard-library targets with `rustup target add aarch64-apple-darwin x86_64-apple-darwin`, then run `python3 build-universal.py`. The script works on Apple Silicon or Intel, builds optimized executables for both architectures, combines both video engines, and creates Qwerti Viewer.app and Qwerti-Viewer-Mac.zip. This workspace has an ignored local Intel sysroot that the script uses when available; a fresh clone uses the installed Rust targets instead.

`build-engine.sh arm64` and `build-engine.sh x86_64` reproduce the engines from the tracked, official FFmpeg source archive. `bundle.py` verifies both architectures, includes licenses and FFmpeg source, signs locally, and archives the app. Generated apps, archives, caches, toolchains, screenshots, logs, decoded test output and personal settings are excluded from Git; the source archive and original sample test video are included.

## Verification

`cargo test` checks system/manual appearance switching, settings migration, camera-address validation, automatic grid fitting, the minimal window and menu command behavior. Playback tests use two temporary localhost HTTP video feeds and verify RTSP connections and decoder cleanup; they need localhost network access. The opt-in `supplied_camera_plays_in_grid` test reads an authorized stream address on standard input and never stores it or saves camera imagery.

`./target/debug/qwerti-viewer --screenshot shots/minimal.png` opens without focus, draws 120 frames, saves a PNG and exits. Screenshots use labeled sample scenes and never load personal cameras or Keychain entries. Options: `--compact`, `--appearance light|dark|automatic`, `--capture-view add|help|cameras|single|nine|paused|fullscreen|fullscreen-single|empty`. `--capture-menu add|manage|light|dark|pause` invokes the real AppKit target/action callback before capture to verify native menu wiring. These capture commands do not save preferences. The optional empty capture is intentionally blank; the default capture is a visible sample grid.

There is no original app for visual comparison. See THIRD_PARTY.md for the video engine and Rust dependency notices.
