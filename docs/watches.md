# Run the watch demos

Run commands from the repository root. Use the same revision on both hosts. The scripts build a standalone sample app on each platform. Start the app and tap the gauge to turn the hand and start the ring. Tap again while the ring is growing to restart it.

## Apple Watch

Use an Apple silicon Mac with Xcode, XcodeGen and Rust. Install a watchOS simulator runtime in Xcode and boot a watch. The project targets watchOS 10 and later. The build uses a pinned nightly to compile the standard library for the arm64_32 device slice.

```sh
rustup target add aarch64-apple-watchos-sim aarch64-apple-watchos
rustup toolchain install nightly-2026-11-15 --profile minimal --component rust-src
bash apple/build.sh
xcrun simctl list devices booted
python3 tools/capture.py apple "$UDID" gauge trail harbour
```

Set `UDID` to the booted watch identifier. The build produces an unsigned device archive and a simulator app. To return to live input, run `xcrun simctl launch --terminate-running-process "$UDID" org.solpbc.smile`.

## Wear OS

Use Linux x86-64 with JDK 17, Gradle 8.11.1, Android SDK 35, platform tools and the NDK. Set `ANDROID_HOME` to the SDK and `ANDROID_NDK_HOME` to the NDK directory. Boot a round x86-64 Wear OS emulator at API 30 or later and set `SERIAL` to its identifier from `adb devices`.

```sh
rustup target add x86_64-linux-android aarch64-linux-android armv7-linux-androideabi
bash wear/build.sh
python3 tools/capture.py wear "$SERIAL" gauge trail harbour
adb -s "$SERIAL" shell am start -S -n org.solpbc.smile/.Demo
```

The release APK includes x86-64, arm64-v8a and armeabi-v7a. The benchmark variant uses debug signing.

## Compare and measure

Use a dedicated test watch. Capture installs the sample, starts it for each pose and saves screenshots and input digests under `captures/`. Copy both sets into one directory named `captures` at the root of a checkout. Use Python 3 with Playwright, NumPy and Pillow.

```sh
python3 -m playwright install chromium
python3 tools/compare.py gauge trail harbour
```

Each sheet shows the browser, Apple Watch and Wear OS from left to right. Rows sample 0, 1060, 1090 and 1271 ms. The last sample falls 1 ms after the gauge and trail pulses end to avoid browser rounding. Rust tests check the gauge at 1270 ms. The comparison checks mean absolute RGB error on a 360-pixel square and near the pulse. It allows small differences in edge smoothing.

On each host run `python3 tools/measure.py apple "$UDID"` or `python3 tools/measure.py wear "$SERIAL"`. The script checks wakeups after simulated taps and alternates cached and rebuilt paths on the harbour scene. Each timing run covers 180 draw callbacks at document times 16 ms apart. The interval statistic measures actual time between callbacks. It reports process CPU and the cost of sampling and issuing drawing commands. Display presentation and battery use require separate measurements. Apple reports peak resident bytes. Android reports proportional memory in KiB and managed bytes allocated during the run.
