# Universal Rust Engine

Android app implemented in Rust with Slint. The APK currently targets `arm64-v8a`.

The Slint UI is compiled into `lib/arm64-v8a/libuniversal_rust_engine.so`; the APK
does not contain a separate `ui/` folder. This is expected for this native app.
The APK also bundles the Android NDK's `libc++_shared.so`, which the native
library needs for C++ runtime symbols on devices such as the Poco X3 Pro.

## File access on Android

The app accepts a manual file path. On Android 11 and newer, opening files in
shared storage requires granting **All files access** to Universal Rust Engine
in Android Settings (Settings > Apps > Special app access > All files access).
Return to the app and retry after granting access. Android still prevents apps
from opening another app's private files.

## Build

Install Rust, the Android SDK, NDK `30.0.16248370`, and `cargo-apk2`, then run:

```sh
rustup target add aarch64-linux-android
cargo apk2 build --release --target aarch64-linux-android --lib
```

Tag a commit with `v*` to build an APK and publish it as a GitHub Release asset.
The published APK is unsigned and must be signed before Android can install it.
