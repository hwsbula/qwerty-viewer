# Qwerti Viewer

A minimal camera viewer for Apple Silicon and Intel Macs. Your cameras fill the window; everything else lives in the Mac menu bar.

## Download for Mac

### [Download Qwerti Viewer for Mac (.dmg)](https://github.com/hwsbula/qwerty-viewer-releases/releases/latest/download/Qwerti-Viewer-Mac.dmg)

[ZIP alternative](https://github.com/hwsbula/qwerty-viewer-releases/releases/latest/download/Qwerti-Viewer-Mac.zip) · [All releases](https://github.com/hwsbula/qwerty-viewer-releases/releases) · [Installation guide](INSTALL.md)

Open the DMG, drag **Qwerti Viewer** to **Applications**, eject the DMG, and open the app from Applications.

**First launch:** This release has no Apple Developer ID or Apple notarization. After trying to open it, use **System Settings → Privacy & Security → Open Anyway**, then confirm Open if you trust this download. [Apple's instructions](https://support.apple.com/en-us/102445). No Terminal commands or Mac-wide security changes are needed.

## Features

- Multiple RTSP or HTTP camera streams in an automatically fitted grid.
- Native Mac menus, full-screen viewing, and double-click enlargement.
- Light, Dark, and Automatic appearance.
- Camera addresses and passwords stored locally in macOS Keychain.
- Video engine included; no separate player, subscription or viewer account required.

Use **Cameras → Add Camera** (⌘N) and paste the direct stream address that already works in IINA. Video is silent and is not recorded. Blink account login and creation of Blink streams are not included.

## Compatibility and updates

One download contains native Apple Silicon and Intel code. Apple Silicon was tested; Intel playback still needs hardware testing. Camera compatibility depends on the actual stream address. Quit the app before replacing it in Applications; saved camera connections and preferences are preserved.

This repository hosts public installers and installation instructions. Application source is maintained privately. FFmpeg source and third-party notices are supplied inside each app, and the corresponding FFmpeg source archive is also a release download. SHA256SUMS.txt lists optional download checksums.

Report installation problems using [Issues](https://github.com/hwsbula/qwerty-viewer-releases/issues). Include your Mac chip type and macOS version; never post camera passwords or private stream addresses.
