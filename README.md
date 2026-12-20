# SMILe

**Play animated SVG on Apple Watch, Wear OS and the web.** One Rust engine reads the SVG and its SMIL animations. Each platform draws the result on its own canvas.

[![Two smiling faces wink together on a mint Apple Watch and an orange Wear OS watch.](docs/watches.svg)](https://solpbc.github.io/SMILe/#smile)

**[Open the playground](https://solpbc.github.io/SMILe/#smile)** · [Get the offline file](playground.html) · [Embed the player](#embed-the-player) · [SVG support](#what-plays)

## Try a drawing

Pause [the smile](https://solpbc.github.io/SMILe/#smile) at **0.900 s**. The head tilts, one eye closes and the grin widens. Change `-12` to `12` in both rotation keys. Press play to see the new tilt. [See the SVG](art/smile.svg) or [compare the watch captures](docs/checks/smile-pair.png).

For a drawing that responds to your app, open [the gauge](https://solpbc.github.io/SMILe/#gauge). Move the hand under **host inputs**, start the ring and replay your taps. Or take [the sailboat](https://solpbc.github.io/SMILe/#voyage) apart to see how a curved motion path and a little rotation make it rock.

Watch [two ripples overlap](https://solpbc.github.io/SMILe/#ripples) at **0.840 s**. Each tap starts a radius change and a fade together. [Move the next tap](docs/embed.md#place-a-wave).

Open `playground.html` from a clone to work offline. The editor runs locally. Drop in an SVG or paste its source.

## One sunrise on five screens

[![Sunrise in five Garmin previews from the Forerunner 970 to the one-bit Instinct 2](docs/checks/displays.png)](https://solpbc.github.io/SMILe/#garmin)

Open [Sunrise](https://solpbc.github.io/SMILe/#garmin). Tap the water twice and watch the rings cross. Switch to Instinct 2 and try **press select**. The same drawing fits in **258 bytes**. Choose **save .smile** to take it with you, then drop the file back into the editor.

The experimental [compact compiler](SMILE.md) runs in the playground and on the command line. It accepts solid circles, rings, lines and a small set of animations. The Garmin presets approximate the displays and controls. You supply the watch app and transport.

[Explore the widget roadmap](ROADMAP.md) for a proposal to let native controls drive a drawing, one glass of water or one blooming flower at a time.

## Embed the player

| Target | Build from source | Start here |
| --- | --- | --- |
| watchOS | `bash apple/build.sh` | [Swift package and SwiftUI Canvas](docs/embed.md#watchos) |
| Wear OS | `bash wear/build.sh` | [Android AAR and Canvas](docs/embed.md#wear-os) |
| Web | `make web` | [Web component](docs/web.md#web-component) or [Canvas 2D](docs/web.md#canvas-adapter) |
| Compact scenes | `cargo build --release --locked --bin scene` | [File format, tools and Rust reader](SMILE.md) |
| Rust and C | Local crate or static library | [Drive the gauge from Rust](docs/embed.md#rust-and-c) · [C header](smile.h) |

Your app supplies time in milliseconds. The player tells it [when to draw again](docs/embed.md#scheduling-and-errors), so a still drawing can sleep until the next input.

## What plays

This table covers the full SVG player. For the smaller .smile format, see the [compact profile](SMILE.md#draw-for-the-compact-profile).

| Area | Supported examples | Outside the watch profile |
| --- | --- | --- |
| Drawing | [Paths](art/curves.svg), shapes, symbols, local reuse, transforms | Nested SVG documents |
| Paint | [Live gradients](art/halo.svg), patterns, opacity, dashes, selected blend modes | Animated gradient transforms |
| Effects | [Clips](art/cutout.svg), masks, stencils, static blur, offset and color matrix | Arbitrary filter graphs |
| Motion | [Path morphs](art/morph.svg), rotation, scale, motion paths | Unmatched contours, additive tracks |
| Timing | [Linked starts](art/linked.svg), repeats, easing, manual start and stop | Arbitrary event graphs |
| Content | [Text runs](art/runs.svg), system fonts, inline styles, embedded PNGs | Stylesheets, web fonts, scripts, external resources |

**Strict** loading stops at the first unsupported feature. **Loose** loading can omit effects or entire groups. Read the [warnings](docs/embed.md#import-options) before using the result.

[Exact support and limits](docs/profile.md) · [SVG 1.1](https://www.w3.org/TR/SVG11/) · [SVG animation](https://www.w3.org/TR/SVG11/animate.html) · [SMIL timing](https://www.w3.org/TR/SMIL3/smil-timing.html)

## Check your SVG

With Rust 1.88 or newer, run this from the repository root.

```sh
cargo run --locked --bin check -- art/smile.svg
```

[Build and test](AGENTS.md) · [Watch setup](docs/watches.md) · [Contribute](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT license](LICENSE) · [Dependency notices](NOTICES.txt)
