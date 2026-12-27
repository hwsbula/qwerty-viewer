# Qwerti Viewer 0.3.4

## Updated app icon

Replaces the app icon with the newly supplied dark rounded-square design and colorful circular center. The same artwork is used in Finder, the Dock and the app switcher, with all standard Mac icon sizes generated from the original image.

## Download and install

Choose **Qwerti-Viewer-Mac.dmg**, open it, and drag **Qwerti Viewer** to **Applications**. Eject the disk image and launch the app from Applications. The ZIP is an alternative for people who prefer it.

**Important on first launch:** This release has no Apple Developer ID or notarization. If macOS blocks it, first attempt to open it, then use **System Settings → Privacy & Security → Open Anyway** and confirm Open if you trust this download. [Apple's guide](https://support.apple.com/en-us/102445). You do not need Terminal commands or changes to Mac-wide security settings.

## Included

- One app with native Apple Silicon and Intel code, plus the bundled video engine.
- A camera-only window and native Mac menu controls.
- Automatic or fixed-column layouts, full screen, and double-click enlargement.
- Light, Dark, and Automatic appearance.
- Saved connections in macOS Keychain, automatic reconnection, and pause controls.

Use **Cameras → Add Camera** (⌘N) with a direct stream address that already works in IINA. Updates preserve existing saved connections and preferences.

## Verification and limits

This is an app-icon update. The app and installers were rebuilt for both Mac architectures. The automated test suite was not rerun for this update. Intel code is included, but Intel playback has not been tested on physical Intel hardware. Blink account login and stream creation are not included; use your existing working stream or bridge address. Video is silent and is not recorded.

`SHA256SUMS.txt` covers the DMG, ZIP and FFmpeg source archive. The source archive is provided for third-party license compliance; it is not an installer. License notices and FFmpeg source are also included inside the app.
