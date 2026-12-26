# Install Qwerti Viewer

1. Download **Qwerti-Viewer-Mac.dmg** from the [official releases](https://github.com/hwsbula/qwerty-viewer-releases/releases/latest).
2. Open the disk image and drag **Qwerti Viewer** to **Applications**.
3. Eject the disk image, then open Qwerti Viewer from Applications.

A ZIP download is also available: unzip it and move Qwerti Viewer to Applications.

## First opening on macOS

This release is locally signed and has **no Apple Developer ID or notarization**. macOS may block its first launch.

After trying to open it, go to **System Settings → Privacy & Security → Open Anyway**, then confirm Open. Approve only a copy you trust from the official release page. A managed Mac may require its administrator's help. [Apple's instructions](https://support.apple.com/en-us/102445).

No Terminal commands or changes to Mac-wide security settings are needed.

## Cameras

Use **Cameras → Add Camera** (⌘N), and paste the direct RTSP or HTTP video address that already works in IINA. The first camera form opens automatically on a new installation. Menu controls handle layout, appearance, full screen, pause, and camera management.

Addresses and passwords stay in your Mac's Keychain. Video is silent and is not recorded. Updates preserve saved cameras and preferences; quit the old copy before replacing it in Applications.

## Compatibility

The app includes native Apple Silicon and Intel code and its video engine; no additional player is needed. Apple Silicon was tested here. Intel code was built and verified, but playback still needs testing on an Intel Mac. Camera compatibility depends on a working stream address; Blink account login and creation of a Blink stream are not included.

## Integrity and third-party software

SHA256SUMS.txt accompanies each release for optional download verification. FFmpeg source and third-party license notices are included inside the app. The release also includes FFmpeg's corresponding source archive as a separate download.
