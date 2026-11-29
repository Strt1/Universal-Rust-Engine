# Universal Rust Engine

Android app implemented in Rust with Slint. The APK currently targets `arm64-v8a`.

## Build

Install Rust, the Android SDK/NDK, and `cargo-apk2`, then run:

```sh
rustup target add aarch64-linux-android
cargo apk2 build --locked --release --target aarch64-linux-android --lib
```

Tag a commit with `v*` to build a signed APK and publish it as a GitHub Release asset.
The release workflow currently uses a temporary signing key, so installing a later
release over an existing installation will require uninstalling the previous app first.
