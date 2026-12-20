# Working on SMILe

Keep one definition of a pose. Rust owns SVG import, timing and geometry. Swift, Java and JavaScript draw the same frame. Apps choose what a tap means and when to advance the clock.

## Start here

Use Rust 1.88 or newer with Cargo, rustfmt and Clippy, Python 3.10 or newer and Make. Run commands from the repository root.

```sh
make install
make ci
cargo run --locked --bin check -- art/smile.svg
```

For a quick tour, follow [the gauge](art/gauge.svg) and [its input trace](art/input.txt). At 1060 ms the ring has radius 8. At 1090 ms the restart has brought it back to 4. Those two frames catch a renderer that moves the hand but forgets its child.

## Find the change

| Task | Read first |
| --- | --- |
| Accept new SVG syntax or change a limit | [Profile](docs/profile.md), [parser](src/parse.rs), [loose import](src/parse/import.rs) |
| Change interpolation, linked clocks or host events | [Sampler](src/lib.rs), [schedule](src/parse/schedule.rs), [player tests](tests/player.rs) |
| Change a frame field or borrowed buffer | [Frame contract](docs/profile.md#native-frame), [C header](smile.h), [bridge](src/bridge.rs) |
| Draw a frame | [Swift](apple/Player.swift), [JNI](wear/native.c), [Java](library/src/main/java/org/solpbc/smile/Player.java), [Web](web/smile.js) |
| Change compact scenes or Garmin presets | [File contract](SMILE.md), [compiler and reader](src/compact.rs), [CLI](src/bin/scene.rs), [Wasm bridge](web/bridge.rs), [preview](web/compact.js) |
| Edit the playground | [HTML](web/index.html), [CSS](web/style.css), [controls](web/playground.js), [packager](web/build.py) |

## Protect the contracts

- Use only synthetic data in source, artwork, tests, builds, logs and examples. Keep personal data and its derivatives out, including encrypted and aggregated copies. Never add credentials, private assets, telemetry or analytics.
- Keep the core independent of services. Never execute drawing scripts or fetch linked resources. Treat metadata as text. Only trusted bundled fixtures may enter the browser comparison document.
- Give strict errors a location and a useful reason. Make loose omissions visible. Preserve resource limits and masking boundaries in both modes. Update the profile when support changes.
- Compile reusable work at load time. Keep Rust sampling allocation-free. Preserve ordered input, atomic failure, replay after reset and [wake semantics](docs/embed.md#scheduling-and-errors).
- One owner drives each player. Read borrowed data before the next operation. Update every adapter and the frame contract together when the interface changes.
- Keep functions small. Remove unused options. Leave publication and releases to maintainers.

## Prove the change

1. Add the smallest drawing that exposes the behavior under `art/`. Register it once in [cases.json](tools/cases.json) with times in whole milliseconds. The `demos` group shares `art/input.txt`. Other groups use a matching `art/<name>.txt` when present.
2. Test the boundary that matters. For animation, compare visibly different poses and check that a stale frame fails. For parser work, include rejection cases and verify loose warnings. For host changes, exercise restart, idle and backward seek.
3. Run `make ci`. It checks Rust formatting, lints, tests, the fixture manifest, dependency notices and strict import. For dependency changes, review licenses and regenerate notices with `python3 tools/notices.py --write`.
4. For changes that affect a pose, run the [paired watch checks](docs/watches.md) and [browser suite](docs/web.md#verify). Use dedicated virtual watches. Name any untested targets in your report. Keep the comparison thresholds and capture receipts intact.
5. After changing the engine, examples or web sources, run `make playground` with the Wasm target installed, then `make web-test`. Commit the refreshed `playground.html` with its sources. Edit the sources directly and let the packager generate the HTML.

Follow [CONTRIBUTING.md](CONTRIBUTING.md) for sign-off. Report the affected drawings, sample times, commands run and any gaps in verification.
