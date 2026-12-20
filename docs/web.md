# SMILe on the web

[Open the playground](https://solpbc.github.io/SMILe/). Open [the gauge](https://solpbc.github.io/SMILe/#gauge) and select **host inputs**. Replay the trace, pause and drag the playhead from just before one second to 1.2 seconds. The ring starts, the hand turns and the ring restarts. Each new input takes its place in the trace at the current time. Save the trace and SVG separately before changing drawings.

Drop a UTF-8 SVG file or paste its source. The playground reads it in the browser. Strict is the default. Loose can omit effects and whole groups. Check the warnings. Save SVG writes the source in the editor, including unsupported markup. Treat a drawing from someone else as untrusted even after previewing it.

Compare shows how the browser plays a bundled example at the same time, without host events. The browser may sample linked animations differently on a seek. Only unedited examples can enter that view. The general displays use the [shared Rust player](profile.md).

The presets show clipping and pixel dimensions. Fit corners inscribes a square in the round display after the inset. At 1∶1 the viewer requests one display pixel per canvas pixel at the current device pixel ratio. Fonts, antialiasing, frame delivery and power use vary by device. Run [both watch checks](watches.md) before shipping artwork.

## Compact displays

Open the [Garmin demo](https://solpbc.github.io/SMILe/#garmin) or choose a Garmin display to compile the current drawing into a .smile file in the page. The preview samples those bytes with the Rust reader. Switch displays to check the same drawing with fewer colors or with buttons alone. The meter counts the raw file size. An incompatible drawing disables export until you fix it. See [SMILE.md](../SMILE.md) for the five display models, supported SVG, trace format and command-line tools.

## Build

Use the [project prerequisites](../AGENTS.md#start-here) and a modern browser. From the repository root run

```sh
rustup target add wasm32-unknown-unknown
make web
```

Open `target/web/index.html` directly or choose **save playground** in the hosted version. The single HTML file includes the engine, examples and licenses. It opens offline with the original examples. It does not save edits. A fresh clone includes [playground.html](../playground.html) for use without a build. Append a drawing name to the URL, as in [#voyage](https://solpbc.github.io/SMILe/#voyage), to start with a different example. To host the library, serve the whole `target/web` directory over HTTPS or localhost, including LICENSE and NOTICES.txt. Serve JavaScript as a module and Wasm as `application/wasm`.

## Web component

Copy [gauge.svg](../art/gauge.svg) beside the files. Add this markup to your page.

```html
<script type="module" src="./smile.js"></script>
<smile-player src="./gauge.svg" shape="round" size="360"
              mode="strict" color="#62ebc4" autoplay></smile-player>
<script type="module">
  const gauge = document.querySelector("smile-player")
  gauge.addEventListener("smile-error", e => console.error(e.detail))
  gauge.addEventListener("smile-ready", e => {
    console.log(e.detail.warnings)
    gauge.clock.replace([[1000, "ping", "begin"], [1020, "hand", "rotate", 37]])
  })
  gauge.addEventListener("click", () => {
    if (!gauge.clock) return
    gauge.clock.input("ping", "begin")
    gauge.play()
  })
</script>
```

Set src to an app-controlled HTTP, HTTPS or blob URL. The component fetches that file and the adjacent smile.wasm. Artwork cannot fetch dependencies. Supply an opaque six-digit hex color for currentColor. Size is the square backing resolution from 1 to 2048. Use CSS to set display width. Round clips the corners. Changing src, mode, color, size or shape reloads the player and clears its trace. Removing the element stops playback and releases the player. Call play() or pause() to override autoplay. Autoplay respects reduced motion.

After connecting the element with a source, await its ready promise or listen for smile-ready. The promise resolves to the transport. The event carries title, description and warnings as plain text. A failed load rejects the promise and sends smile-error with the error message.

## Canvas adapter

```js
import { compile, Transport } from "./smile.js"

const create = await compile()
const player = create(svgText, { mode: "strict", color: 0x62ebc4 })
const canvas = document.querySelector("canvas")
const clock = new Transport(player, canvas)
clock.replace([[1000, "ping", 0, 0], [1020, "hand", 1, 37]])
clock.seek(1060)
clock.play()
// On teardown call clock.close()
```

Compile once and call create for each independent player. Pass a string or Uint8Array. Give each transport its own canvas and player. The transport owns that player. Call seek(0) for a first draw if you have no trace. Set rate for speed and fps for the frame limit. The transport pauses its clock offscreen and wakes for scheduled inputs even when the engine is idle. A backward seek resets the player and replays the inputs.

A trace holds at most 64 inputs in time order. Ties run in file order. Use rows of integer milliseconds, ASCII ID, property and value. The JavaScript API accepts names from the exported properties array or numbers from [smile.h](../smile.h). Downloaded traces use four space-separated fields like [input.txt](../art/input.txt). Read clock.events for a copy. Call clock.replace([]) to clear the trace.

For a clock you control, use player.draw(canvas, ms, events) directly. It clears the canvas, centers a square and returns the [wake value](embed.md#scheduling-and-errors). Send only events since the last draw. Call player.reset() before seeking backwards and player.close() when finished.

## Verify

Install Playwright, NumPy and Pillow in a Python environment. Run `python3 -m playwright install chromium firefox webkit` and `make web-test`. To override executable paths set CHROMIUM, FIREFOX and WEBKIT. The integration checks exercise component lifecycle, editing, trace playback and import errors. The [visual checks](../tools/web.py) compare all manifest poses with paused Chromium SVG, using the same tolerances as the watch suite. Inspect `target/web-test/report.csv` for errors by scene, time and browser.
