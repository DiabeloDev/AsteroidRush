# Asteroid Rush

A simple arcade game: steer your ship, dodge the falling asteroids and beat your best score.
Written in Rust with [Bevy](https://bevy.org). Runs on Android, Linux, Windows and in the browser.

Play online: https://diabelodev.github.io/AsteroidRush/

Controls: touch / hold the mouse to move, or use the arrow keys / `A` `D`.

This project was built with the help of AI, including the code and the textures. The textures were edited by hand.

## Build for desktop

Install [Rust](https://rustup.rs), then:

```sh
cargo run --release
```

The binary is `target/release/asteroid_rush` (`.exe` on Windows). All assets are embedded in it.

**Linux** (Debian/Ubuntu) – install the system libraries first:

```sh
sudo apt install pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev
```

**Windows** – install the Rust MSVC toolchain and
[Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
(workload "Desktop development with C++"). No other libraries are needed.

## Build for Android

Requirements: JDK 17+, Android SDK with platform 34 and NDK 26, Rust.

```sh
rustup target add aarch64-linux-android
cargo install cargo-apk

export ANDROID_HOME=/path/to/android-sdk
export ANDROID_NDK_ROOT=$ANDROID_HOME/ndk/26.3.11579264
```

Quick test on a connected phone (USB debugging on, a debug key is created automatically):

```sh
cargo apk run --lib --no-default-features --features android
```

Release APK – create a signing key once, then build:

```sh
keytool -genkeypair -keystore my.keystore -alias asteroid -keyalg RSA -keysize 2048 -validity 10000

export CARGO_APK_RELEASE_KEYSTORE=$PWD/my.keystore
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD=<your-keystore-password>

cargo apk build --release --lib --no-default-features --features android
```

The APK is written to `target/release/apk/AsteroidRush.apk` (Android 8.0+, arm64).
Install it with `adb install target/release/apk/AsteroidRush.apk`.

## Build for web

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130

cargo build --profile web --target wasm32-unknown-unknown --bin asteroid_rush --no-default-features --features web
wasm-bindgen --target web --no-typescript --out-dir dist target/wasm32-unknown-unknown/web/asteroid_rush.wasm
cp web/index.html dist/
python3 -m http.server -d dist
```

Open `http://localhost:8000`. The GitHub Pages workflow does the same on every push to `main`.
