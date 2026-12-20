# The .smile scene file

[Try Sunrise](https://solpbc.github.io/SMILe/#garmin) · [Source SVG](art/sunrise.svg) · [Rust compiler and reader](src/compact.rs) · [Browser preview](web/compact.js)

A small watch can play a drawing without parsing XML. Compile the SVG on a phone, in a browser or on a development machine. Send the file once. The receiver can then animate it and respond to input on its own clock. **Version 1 is experimental.** Keep the source SVG and pin the reader and compiler versions together.

## Make your first file

1. Open the [Garmin demo](https://solpbc.github.io/SMILe/#garmin) or open [playground.html](playground.html) offline and choose **Garmin demo**. Sunrise uses 14 shapes and four tracks. The meter should read **258 / 2304 B**.
2. Tap twice in different spots on the Forerunner 970. Look for two expanding rings. Choose Instinct 2 and use **press select** for a centered ring. In the SVG, change the sun’s radius from 26 to 18. The compiler runs after each edit.
3. Choose **save .smile**. Open the file again or drop it onto the playground. The reader reconstructs editable SVG at the precision stored in the file. Keep your original for comments, formatting, shape IDs and unrounded values. Save host inputs separately.

Selecting a Garmin display compiles the current SVG. If a feature cannot fit the profile, the editor shows an error and disables export. Switch back to a general display to keep working with the [full player](docs/profile.md).

## Build the tools

Use Rust 1.88 or newer and run these commands from the repository root. The CLI creates new output files and refuses to overwrite existing ones.

```sh
cargo build --release --locked --bin scene
target/release/scene pack art/sunrise.svg target/dawn.smile 7
target/release/scene inspect target/dawn.smile
target/release/scene unpack target/dawn.smile target/dawn.svg
target/release/scene pack target/dawn.svg target/again.smile 7
cmp target/dawn.smile target/again.smile
```

The last command should exit successfully without printing anything. The final argument to `pack` is a sequence number from 1 to 65535. It defaults to 1. Reuse it for byte comparisons. For live updates, increase it each time within a session.

For the browser, install Python 3.10 or newer and Make. Run `rustup target add wasm32-unknown-unknown`, then `make playground`. Open `playground.html` or serve `target/web/` as described in the [web guide](docs/web.md). The compiler runs locally. No Garmin SDK is needed to build or use these tools.

## Choose a screen

[![Sunrise on five browser displays, from a round color screen to a one-bit display with an inset](docs/checks/displays.png)](https://solpbc.github.io/SMILe/#garmin)

| Browser preset | Pixels | Palette model | Input | Burst interval |
| --- | --- | --- | --- | --- |
| Forerunner 970 | 454 × 454 | RGB565 | Tap or select | 100 ms |
| Venu X1 | 448 × 486 | RGB565 | Tap or select | 100 ms |
| fēnix 8 Solar 47 | 260 × 260 | 64 colors | Tap or select | 200 ms |
| Forerunner 55 | 208 × 208 | 8 colors | Select | 500 ms |
| Instinct 2 | 176 × 176 | Black and white | Select | 500 ms |

The same file works across these previews. Only the display changes. The preview centers the drawing in a square, fills the margins with the background and approximates the palette, clipping and Instinct inset. Check thin lines, overlapping marks and colors that disappear against the background. A shape can still be hard to see when no warning appears.

While loops are active, the preview requests a frame each second. A manual start requests faster updates for up to 1.8 seconds while its track runs. A still scene sleeps. Scrub to inspect intermediate poses. The browser cannot measure a watch’s timing, battery use or available memory.

## Draw for the compact profile

Start with [Sunrise](art/sunrise.svg) or the [single-trigger example](art/host-begin.svg). The compiler checks the source against the strict SVG player first. It accepts up to 65,536 UTF-8 bytes. Use the SVG namespace, exactly `viewBox="0 0 200 200"` and direct children in paint order.

| Element | Accepted attributes |
| --- | --- |
| Optional first `rect` | `width="200" height="200"` and solid fill. The default background is black. |
| `circle` | Explicit cx, cy, r. Use a solid fill or fill="none" with stroke and stroke-width. An optional shape ID stays in the source. |
| `line` | Explicit x1, y1, x2, y2, stroke and stroke-width. Lines stay fixed. |
| One child `animate` per circle | Animate cx, cy or r with two or three semicolon-separated values and linear interpolation. The optional middle key falls halfway through. |

Use six-digit hex colors with a leading `#`, whole stroke widths from 1 to 12 and coordinates, radii and keys from 0 to 200. The compiler rounds to the nearest sixteenth. Give a positive duration in whole milliseconds or whole seconds, up to 65,535 ms.

- For a loop, set `repeatCount="indefinite"` and omit both begin and id.
- For a manual start, set `begin="indefinite"` and give the animation a unique one-letter ASCII ID. Omit repeatCount. The latest start for that ID wins. Use `fill="freeze"` to hold the last value. Otherwise the property returns to its base value.
- For groups, paths, transforms, gradients, opacity, text, images or other timing rules, use the full player or draw a simpler version explicitly. The compiler rejects unsupported features.

The browser cycles through manual tracks in paint order. A radius trigger can move the circle to the tap position, which remains its center after the animation ends. Select uses the center of the drawing. Compact trace rows store milliseconds, trigger letter, zero and `x * 3201 + y`, with x and y in sixteenths. A trace holds up to 64 presses. The compact and full players keep separate traces.

## Read and play a scene

In a Rust application, use the local `smile-player` package and import its library as `smile`. The reader borrows the bytes. Allocate one output row per shape and reuse that storage on each frame.

```rust
use smile::compact::{self, Scene};

fn main() -> Result<(), String> {
    let bytes = compact::compile(include_str!("../art/sunrise.svg"), 7)?;
    let scene = Scene::read(&bytes)?;
    let mut pose = vec![[0.0; 4]; usize::from(bytes[3])];
    let presses = [(100, b'a', Some([72.0, 108.0]))];
    let motion = scene.sample(900, &presses, &mut pose)?;
    assert_eq!(pose[12], [72.0, 108.0, 42.0, 0.0]);
    assert_eq!(motion, compact::Motion::Burst);
    Ok(())
}
```

Run the [example](examples/dawn.rs) with `cargo run --locked --example dawn`. Supply triggers in time order. A row holds the four geometry values described below, in document units. Read paint from the corresponding shape. The host chooses where to draw and when to supply the next time.

### Version 1 layout

All offsets are zero-based bytes. All 16-bit integers are unsigned little-endian. RGB uses three bytes in red, green, blue order. Reserved bytes must be zero. The file has exactly **14 + 14n + 12t** bytes, at most 2304. There are no pointers, executable instructions, embedded frames or device IDs.

| Record | Offsets within the record |
| --- | --- |
| Header, 12 bytes | 0–1 ASCII `SM`, 2 version 1, 3 shape count n (1–150), 4 track count t (0–32), 5 reserved, 6–7 nonzero sequence, 8–10 background RGB, 11 reserved |
| n shapes, 14 bytes each | 0 kind (1 disk, 2 ring, 3 line), 1 stroke width (zero for disk), 2–4 RGB, 5 reserved, 6–13 four 16-bit geometry values |
| t tracks, 12 bytes each | 0 shape index, 1 property (0 cx, 1 cy, 2 r), 2 trigger letter or zero for a loop, 3 flags, 4–5 duration in ms, 6–11 three 16-bit values |
| Trailer, 2 bytes | Rolling checksum of every preceding byte |

Geometry and track values are integers from 0 to 3200. Divide by 16 to obtain document units. A disk or ring stores cx, cy, r and zero. Skip circles of radius zero. A line stores x1, y1, x2 and y2. Track indices increase strictly and must point to circles. Flag bit 0 holds the end value on manual tracks only. Bit 1 enables the middle key. Store zero for an absent middle key. All higher bits must be zero.

Start the checksum at zero. For each byte, set `sum = (31 * sum + byte) mod 65536`. This is a check for accidental damage. It provides no authentication. The [wire test](src/compact.rs) gives the exact 40 bytes for host-begin.svg at sequence 1.

### Delivery belongs to the host

Send raw bytes over a binary transport or encode once as Base64 for a string channel. A 2304-byte file becomes 3072 ASCII characters before transport overhead. Check the transport’s own limits. Validate the entire file, including indices, flags, length and checksum, before replacing a live drawing. Keep the previous scene on failure. For ordered updates, accept only a higher sequence, acknowledge activation separately from transmission and start a new session before the sequence wraps.

This repository supplies the compiler, Rust reader and browser preview. Pairing, delivery and an installable Garmin app are outside this package.

## Verify a change

Run `make ci` for the compiler and reader tests, including malformed records, an exact-capacity file and comparison with the full player. Follow [browser setup](docs/web.md#verify) for `make web-test`. The tests switch displays, check palette limits, replay taps, compare exported bytes and reopen a file. Regenerate the display strip with `python3 tools/displays.py` after rebuilding the playground.
