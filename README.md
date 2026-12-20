# SMILe

SMILe plays a [subset of SVG and SMIL](docs/profile.md) on small screens. Rust reads the drawing and calculates each pose. SwiftUI Canvas, Android Canvas and the browser’s Canvas 2D draw it. The app supplies time and can move a gauge needle while an animation pulses at its tip.

[Open the playground](https://solpbc.github.io/SMILe/) to edit a drawing and replay watch inputs. The browser runs the Rust player in WebAssembly. [Embed the web component or build an offline copy](docs/web.md).

[Embed the player](docs/embed.md) as a local Swift package, an Android AAR, a Rust crate or a C library. Build both watch packages from source. The player uses system fonts and embedded PNGs. It loads no external resources and runs no scripts.

[![A sailboat under a crescent moon](art/voyage.svg)](art/voyage.svg)

[Voyage](art/voyage.svg) combines a gradient sky, reusable stars, a masked moon and a boat following a curved path. [Dial](art/dial.svg) pairs a moving indicator with an animated stroke. Try a [path morph](art/morph.svg), a [moving stencil](art/stencil.svg) or a [linked clock](art/linked.svg). See [the test manifest](tools/cases.json) for small drawings that isolate each feature.

## Try a drawing

Install Rust 1.88 or later with Cargo, rustfmt and Clippy, plus Make and Python 3.10 or later. From the repository root, run

```sh
make install
cargo run --bin check -- art/*.svg
make ci
```

The checker reports each scene’s size. Strict mode stops at the first error. Try `cargo run --bin check -- --loose drawing.svg` to keep supported parts and see which details changed. Review those warnings before shipping a drawing. See [import options and theme colors](docs/embed.md#import-options). Open [the harbour](art/harbour.svg) in a browser to see its own clock run. The [gauge](art/gauge.svg) and [trail guide](art/trail.svg) wait for input. [Build and run the watch demos](docs/watches.md) to try a tap.

## Drive the gauge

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

See the [frame layout and timing rules](docs/profile.md), [contribution guide](CONTRIBUTING.md) and [security contact](SECURITY.md). SMILe uses the [MIT license](LICENSE). See [dependency licenses](NOTICES.txt) when distributing a build.
