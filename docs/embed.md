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

## Scheduling and errors

Both examples use IDs from [gauge.svg](../art/gauge.svg). One thread owns a player. Clip to your drawing area, apply any desired origin translation and call draw with its dimensions. Use the same clock for input and drawing. Invalidate after input. Only the next successful draw consumes a batch and advances the clock.

| Return from draw | Next action |
| --- | --- |
| −1 | Request another frame at your chosen rate. |
| 0 | Sleep until input, resize or resume. |
| Positive | Schedule the next draw at this **absolute** document time in milliseconds. |

Cancel pending callbacks while offscreen. Pause by holding document time constant, or supply the elapsed time on resume to catch up. After any input or draw error the queue is empty and the last good pose remains. Fix the batch and resend all its events. Call `reset()` and replay events for a backward seek. The app owns event history.

## Rust and C

For Cargo, add `smile = { package = "smile-player", path = "../SMILe" }` under dependencies. [The Rust example](../README.md#drive-the-gauge) uses a shared scene with one mutable player. Keep the scene for as many independent clocks as you need.

For C, build with `cargo build --locked --release --lib` and link `target/release/libsmile.a` with [smile.h](../smile.h). The [frame contract](profile.md#native-frame) includes group boundaries and borrowed text, paths and pixels. Use matching source and header revisions. Distribute the [license](../LICENSE) and [dependency notices](../NOTICES.txt) with your app.
