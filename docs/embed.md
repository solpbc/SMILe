# Embed SMILe

Build the [watch libraries](watches.md) from a single checkout. The two [standalone clients](../tools/consumer/) compile with only the resulting package or AAR. Run [the smoke test](../tools/smoke.py) after updating the player.

## watchOS

Copy `target/SMILe` into your project. Add it as a local Swift package in Xcode and link the SMILe product to your watch app. The directory includes the Swift adapter, a C module and an XCFramework for Apple silicon simulators and watches. The package manifest in the source directory alone lacks the compiled core.

Create a player once per playback session. Keep it in your model. The following functions take the SVG bytes, a monotonic document clock in milliseconds and a SwiftUI Canvas context.

```swift
import SwiftUI
import SMILe

func load(_ svg: Data) throws -> Player {
    try Player(svg)
}

func onTap(_ player: Player, at time: Int64) throws {
    try player.input(time, "hand", .rotate, 37)
    try player.input(time, "ping", .begin)
}

func paint(_ player: Player, in canvas: GraphicsContext,
           size: CGSize, at time: Int64) throws -> Int64 {
    try player.draw(canvas, time, size)
}
```

Handle `Player.Failure.reason` when loading or drawing. A Canvas callback cannot throw, so catch failures there. Swift releases the native player with its last reference. See [the demo](../apple/Demo.swift) for scheduling and app lifecycle.

## Wear OS

Copy `library/build/outputs/aar/library-release.aar` into your app's `libs` folder. Add `implementation files('libs/library-release.aar')` to its Gradle dependencies. The AAR contains the Java player, native libraries and a consumer rule for JNI.

```java
import android.graphics.Canvas;
import org.solpbc.smile.Player;

final class Gauge implements AutoCloseable {
    private final Player player;
    Gauge(byte[] svg) { player = new Player(svg); }

    void tap(long time) {
        player.input(time, "hand", Player.Property.ROTATE, 37);
        player.input(time, "ping", Player.Property.BEGIN, 0);
    }

    long paint(Canvas canvas, long time, float width, float height) {
        return player.draw(canvas, time, width, height);
    }

    public void close() { player.close(); }
}
```

Pass UTF-8 SVG bytes. Catch `IllegalArgumentException` for bad drawings or input. Close the player when the host releases the drawing. See [the demo](../wear/src/main/java/org/solpbc/smile/Demo.java) for a View with foreground scheduling.

## Import options

Every constructor defaults to strict mode and black ink for `currentColor`. Use strict mode in CI and when a missing detail could change the meaning of an icon. For a preview, choose loose mode and show the warnings alongside the result. Loose mode can leave static artwork or omit an entire masked group. A successful load alone tells you little about visual fidelity.

| Host | Load a preview with a theme color | Read import details |
| --- | --- | --- |
| Swift | `try Player(data, mode: .loose, color: 0x48CABC)` | `title`, `description` and `warnings` on Player |
| Java | `new Player(xml, Player.LoadMode.LOOSE, 0x48CABC)` | Same fields on Player |
| Rust | `Scene::parse_with(xml, Options { mode: LoadMode::Loose, color: 0x48CABC })?` | `title()`, `description()` and `warnings()` on Scene |
| C | `smile_open_with(xml, size, SMILE_LOOSE, 0x48CABC)` | `smile_info` with SMILE_TITLE, SMILE_DESCRIPTION or SMILE_WARNINGS |

Use a packed 24-bit RGB color. The closest explicit SVG color takes precedence. Rust returns a slice of warnings. The adapters join them with newlines. These fields remain available after a draw error. Treat metadata as plain text from the drawing. The C interface borrows UTF-8 bytes with an explicit length. Copy them before closing the handle.

## Fit a square

Center a [square drawing](../art/square.svg) inside the available display. Pass the largest of the four edge insets as a conservative margin. For a circular display, the helper divides the remaining diameter by the square root of two and rounds down. For rectangular displays it uses the shorter remaining side. Skip the draw if no space remains.

- Swift uses `Player.squareSide(size, inset: margin, round: false)` in points.
- Android uses `Player.squareSide(width, height, margin, true)` in pixels.

Translate by half the unused width and height and clip before drawing. A circular dial can use the full available diameter. Pass that diameter directly when the corners are disposable.

## Scheduling and errors

Both examples use IDs from [gauge.svg](../art/gauge.svg). One thread owns a player. Clip to your drawing area, apply any desired origin translation and call draw with its dimensions. Use the same clock for input and drawing. Invalidate after input. Only the next successful draw consumes a batch and advances the clock.

| Return from draw | Next action |
| --- | --- |
| −1 | Request another frame at your chosen rate. |
| 0 | Sleep until input, resize or resume. |
| Positive | Schedule the next draw at this **absolute** document time in milliseconds. |

Cancel pending callbacks while offscreen. Pause by holding document time constant, or supply the elapsed time on resume to catch up. After any input or draw error the queue is empty and the last good pose remains. Fix the batch and resend all its events. Call `reset()` and replay events for a backward seek. The app owns event history.

## Place a wave

[Two circles](../art/ripples.svg) share one gradient. At 100 ms the app places the first circle in viewBox coordinates and starts its radius animation. The fade listens for that start. At 450 ms the app starts the second circle elsewhere. Both are visible at 840 ms. Replay [the inputs](../art/ripples.txt) or try the first tap in Swift.

```swift
try player.input(100, "a", .x, 60)
try player.input(100, "a", .y, 81)
try player.input(100, "waveA", .begin)
```

Choose the next free circle for each tap. Starting a running track again restarts it by default. To place a whole group, send TranslateX and TranslateY together. A host can position [individual copies](../art/lanterns.svg) once at startup and update their opacity as a wave reaches them.

## Replace a label

To change a named text run, call `try player.setText("note", "here")` in Swift, `player.setText("note", "here")` in Java or JavaScript, `player.set_text("note", "here")` in Rust or `smile_set_text` in C. Supply literal text on one line, up to 128 Unicode scalar values. An empty string hides the label. Changes apply immediately, independently of the timed queue. Redraw after a change. Reset restores the original text. Use platform controls for accessible, resizable or multiline text.

## Rust and C

For Cargo, add `smile = { package = "smile-player", path = "../SMILe" }` under dependencies. Create a player for each independent clock. From the SMILe repository root you can use this drawing.

```rust
use smile::{Change, Input, Scene};
let svg = std::fs::read_to_string("art/gauge.svg").unwrap();
let scene = Scene::parse(&svg).unwrap();
let mut player = scene.player();
let wake = player.advance(1060, 200., 200., &[
    Input { at: 1000, id: "ping", change: Change::Begin },
    Input { at: 1020, id: "hand", change: Change::Rotate(37.) },
]).unwrap();
let frame = player.rows();
```

At 1060 ms the ring has a radius of 8 and the hand points 37° clockwise from noon. A second start at 1070 ms restarts the ring. The hand stays put.

For C, build with `cargo build --locked --release --lib` and link `target/release/libsmile.a` with [smile.h](../smile.h). The [frame contract](profile.md#native-frame) includes group boundaries and borrowed text, paths and pixels. Use matching source and header revisions. Distribute the [license](../LICENSE) and [dependency notices](../NOTICES.txt) with your app.
