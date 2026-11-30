# Universal Rust Engine

Android app implemented in Rust with Slint. The APK currently targets `arm64-v8a`.

## Build

Install Rust, the Android SDK/NDK, and `cargo-apk2`, then run:

```sh
rustup target add aarch64-linux-android
cargo apk2 build --release --target aarch64-linux-android --lib
```

Tag a commit with `v*` to build an APK and publish it as a GitHub Release asset.
The published APK is unsigned and must be signed before Android can install it.
