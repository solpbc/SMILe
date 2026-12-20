# Build and test the watches

Run commands from the repository root. Use Python 3.10 or newer with assertions enabled, Rust 1.88 or later and the same revision on both build hosts. Use dedicated virtual watches. The test scripts install apps, restart them and take screenshots.

## Apple Watch

Use an Apple silicon Mac with Xcode, XcodeGen and a watchOS simulator runtime. Boot a watch and set `UDID` to its identifier. The project targets watchOS 10 and later. A pinned nightly compiles the standard library for arm64_32.

```sh
rustup target add aarch64-apple-watchos-sim aarch64-apple-watchos
rustup toolchain install nightly-2026-11-15 --profile minimal --component rust-src
bash apple/build.sh
xcrun simctl list devices booted
python3 tools/smoke.py apple "$UDID"
```

The build produces the Swift package in `target/SMILe`, a simulator app and an unsigned watch archive. The smoke test builds a separate app in a temporary directory and exercises input, restart, idle and reset.

## Wear OS

Use Linux x86-64 with JDK 17, Gradle 8.11.1, Android SDK 35, platform tools and the NDK. Set `ANDROID_HOME` to the SDK and `ANDROID_NDK_HOME` to the NDK directory. Boot a round x86-64 Wear OS emulator at API 30 or later. Set `SERIAL` to its identifier from `adb devices`.

```sh
rustup target add x86_64-linux-android aarch64-linux-android armv7-linux-androideabi
bash wear/build.sh
python3 tools/smoke.py wear "$SERIAL"
```

Find the AAR under `library/build/outputs/aar` and the demo APKs under `wear/build/outputs/apk`. The AAR includes x86-64, arm64-v8a and armeabi-v7a. The benchmark variant uses debug signing. For either platform, `SIM_ONLY=1` skips device builds. Run a full build before distributing a package.

## Paired suite

Run `make ci` first. Each command below builds, runs the standalone consumer, captures every pose and measures live playback. Run the Apple command on the Mac and the Wear command on Linux.

```sh
python3 tools/watch.py apple "$UDID"
python3 tools/watch.py wear "$SERIAL"
```

For a smaller run, append group or scene names from [the manifest](../tools/cases.json), such as `paint effects` or `voyage`. This skips the live benchmarks. To reuse an existing build, substitute `tools/capture.py` for `tools/watch.py`. Capture checks the binary, sources, packaged artwork and input traces. A fresh run of both sides is needed after source changes.

Merge the two `captures/` directories into `captures/` in one checkout. In a Python virtual environment run

```sh
python3 -m pip install playwright numpy pillow
python3 -m playwright install chromium
python3 tools/compare.py
```

To use a local browser, set `CHROME` to its executable path. Pass the same group or scene names to compare for a smaller run. Use only trusted test artwork. The comparison script opens the SVG in a browser, pauses its timeline and replays host events. The player itself runs no JavaScript.

Each `*-pair.png` shows the browser, Apple Watch and Wear OS from left to right. Each row represents a manifest time. The report in `captures/report.csv` contains a row per watch and pose.

- The mean absolute RGB error over the 360-pixel square must stay below 8 on a 0 to 255 scale. For vectors and images, the worst tile must stay below 20 after area reduction to 60 pixels and division into a 10 by 10 grid. Gauge, trail and harbour use a 44-pixel probe instead.
- The fonts group uses system typefaces. Along with whole-frame error, it checks the edges of the text within 15 pixels horizontally and 6 vertically, ink coverage within 72% to 140% of the reference and median bright ink color within 12 levels per channel.
- Controls substitute a blank drawing, a stale gauge pose, missing effects and omitted host input. Each substitution must fail its comparison.
- The square fixture and the light group use the inscribed area on the round emulator. The export fixture renders at its intrinsic size in Chrome before comparison. The dynamic checks substitute earlier frames for a changing dash, morph, clip and stencil.
- A pose run measures construction, first draw and 24 further draws at the same time. The repeated draw p95 must stay under 33.3 ms. The CSV also includes p99, maximum and p95 callback spacing. Short runs catch large regressions. Use longer live runs for pacing decisions.

## Live playback

Run `python3 tools/measure.py apple "$UDID" voyage eclipse linked morph cutout stencil runs dash-live gradient-spin` or `python3 tools/measure.py wear "$SERIAL" voyage eclipse linked morph cutout stencil runs dash-live gradient-spin` to repeat the live portion. The probe checks idle and restart after three simulated taps. The benchmark compares cached and rebuilt paths on harbour, then runs the extra scenes. Each run forces 180 draw callbacks 16 ms apart in document time. The script measures process CPU, callback intervals and time spent sampling and issuing draw commands. Apple reports peak resident bytes. Android reports proportional memory in KiB and managed bytes allocated during the run. Display presentation and battery use require separate measurements on hardware.

To return to live input, launch the installed demo without arguments. Tap the gauge to turn the hand and start the ring. Tap again while the ring is growing to restart it.

```sh
xcrun simctl launch --terminate-running-process "$UDID" org.solpbc.smile
adb -s "$SERIAL" shell am start -S -n org.solpbc.smile/.Demo
```

## Example run

[Smile](checks/smile-pair.png) shows the same drawing at 0, 900 and 3000 ms. Read each row from Chrome to the watchOS simulator to the Wear OS emulator. The wink comes from two path animations and a rotation. To repeat just this check, add `smile` to both watch commands and the comparison command.

The [profile 3 report](checks/profile3.csv) covers [the fixtures at b5ba123](https://github.com/solpbc/SMILe/blob/b5ba123f2a7f56442a15ea9bd33d33f28bd2e25e/tools/cases.json) on the watchOS 26.5 Series 11 simulator and Wear OS API 34 round emulator.

The [pose report](checks/report.csv) and [sailboat comparison](checks/voyage-pair.png) use the [profile 2 code](https://github.com/solpbc/SMILe/tree/d6a4de97da6999098c1da33ec06dbda00a4f0e8f) and its [fixture manifest](https://github.com/solpbc/SMILe/blob/d6a4de97da6999098c1da33ec06dbda00a4f0e8f/tools/cases.json). The columns in the image show Chrome, the watchOS 26.5 Series 11 simulator and the Wear OS API 34 round emulator. Run the paired suite above to reproduce the measurements. Each CSV row identifies the drawing, time and platform. The local error column also includes the font samples for inspection. Those samples use the separate font criteria above.

The watchOS sample uses a Release build. The Wear captures use a debug app with the release player AAR. The live Wear runs use a benchmark build. Simulator results depend on the host and its workload.
