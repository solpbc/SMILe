# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Exercise the built package in three engines with no network access."""

import base64
import csv
import os
from io import BytesIO
from pathlib import Path
from urllib.parse import urlparse

from cases import cases, trace
from compare import accepted, errors, script, verify
from PIL import Image
from playwright.sync_api import sync_playwright

root = Path("target/web")
out = Path("target/web-test")
out.mkdir(exist_ok=True)
origin = "https://smile.test/"
failures = []


def host(page):
    requests = []

    def route(r):
        url = r.request.url
        path = urlparse(url).path[1:]
        if url == origin:
            return r.fulfill(
                body='<body style="margin:0;background:black"><canvas width="360" height="360"></canvas>',
                content_type="text/html",
            )
        if url.startswith(origin) and path in (
            "smile.js",
            "smile.wasm",
            "index.html",
            "gauge.svg",
            "trail.svg",
        ):
            return r.fulfill(
                path=(Path("art") if path.endswith(".svg") else root) / path
            )
        requests.append(url)
        r.abort()

    page.route("**/*", route)
    page.goto(origin)
    return requests


def reference(browser, name, xml, events, t):
    # Only committed test artwork is trusted in the independent reference.
    size = 200 if name == "export" else 360
    page = browser.new_page(viewport={"width": size, "height": size})
    page.set_content(
        "<style>body{margin:0;background:black}svg{width:100%;height:100%}</style>"
        + xml
    )
    page.evaluate(script, [events, t])
    image = (
        Image.open(BytesIO(page.screenshot()))
        .convert("RGB")
        .resize((360, 360), Image.Resampling.LANCZOS)
    )
    page.close()
    image.save(out / f"{name}-{t}.png")
    return image


def measure(page, engine, timings):
    # Aggregate across changing poses to accommodate coarse browser timers.
    # This measures submission, not frame presentation or battery use.
    for scene in (
        "voyage",
        "eclipse",
        "linked",
        "morph",
        "cutout",
        "stencil",
        "runs",
        "dash-live",
        "gradient-spin",
    ):
        ms = page.evaluate(
            """xml=>{
            const live=create(xml)
            live.draw(canvas,0)
            const start=performance.now()
            for(let i=1;i<=180;i++)live.draw(canvas,i*16)
            const elapsed=performance.now()-start
            live.close()
            return elapsed
        }""",
            Path("art", scene + ".svg").read_text(),
        )
        timings.writerow([engine, scene, 180, round(ms, 3), round(ms / 180, 5)])
        assert ms / 180 < 1000 / 30, (engine, scene, ms)


def compare(browser, engine, timings):
    page = browser.new_page()
    requests = host(page)
    page.evaluate("""async()=>{ const api=await import('./smile.js');
        window.create=await api.compile(); window.canvas=document.querySelector('canvas') }""")
    assert page.evaluate("""()=>{
      const p=create('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><text id="note" y="40">start</text></svg>');
      const draw=()=>{p.draw(canvas,0);return canvas.toDataURL()};
      const before=draw();
      p.setText("note","夜 & day");
      const after=draw();
      let rejected=false;
      try {p.setText("note","x\\ny")} catch {rejected=true}
      const stable=draw();
      p.reset();
      const restored=draw();
      p.close();
      return rejected && before!==after && after===stable && before===restored;
    }""")
    report = []
    for name, times in cases.items():
        xml = Path("art", name + ".svg").read_text()
        events = trace(name).read_text() if trace(name) else ""
        page.evaluate("xml=>{window.player=create(xml)}", xml)
        last = None
        for t in times:
            ref = (
                reference(browser, name, xml, events, t)
                if engine == "chromium"
                else Image.open(out / f"{name}-{t}.png").convert("RGB")
            )
            batch = []
            for line in events.splitlines():
                at, key, kind, v = line.split()
                if int(at) <= t:
                    batch.append([int(at), key, int(kind), float(v)])
            url = page.evaluate(
                """([t,batch])=>{
              player.reset();player.draw(canvas,t,batch)
              return canvas.toDataURL()
            }""",
                [t, batch],
            )
            rgba = Image.open(BytesIO(base64.b64decode(url.split(",")[1]))).convert(
                "RGBA"
            )
            image = Image.new("RGB", rgba.size)
            image.paste(rgba, mask=rgba.getchannel("A"))
            mean, local = errors(name, image, ref)
            try:
                verify(name, image, ref, mean, local)
                if last is not None and (
                    name in ("cutout", "morph", "stencil", "dash-live", "smile", "halo", "ripples", "lanterns", "curtain")
                    and t == times[1]
                    or name == "gauge"
                    and t == 1090
                ):
                    assert not accepted(*errors(name, last, ref))
            except AssertionError:
                image.save(out / f"{engine}-{name}-{t}.png")
                failures.append((engine, name, t, float(mean), float(local)))
                print("FAIL", failures[-1], flush=True)
            last = image
            report.append([engine, name, t, round(mean, 4), round(local, 4)])
        page.evaluate("player.close()")
    measure(page, engine, timings)
    assert not requests, requests
    page.close()
    print(engine, browser.version, len(report), "poses", flush=True)
    return report


if __name__ == "__main__":
    with (
        sync_playwright() as p,
        (out / "report.csv").open("w", newline="") as f,
        (out / "draw.csv").open("w", newline="") as t,
    ):
        timings = csv.writer(t, lineterminator="\n")
        timings.writerow(["engine", "scene", "frames", "elapsed_ms", "mean_ms"])
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(["engine", "scene", "ms", "mean", "local"])
        for typ in [p.chromium, p.firefox, p.webkit]:
            browser = typ.launch(executable_path=os.environ.get(typ.name.upper()))
            writer.writerows(compare(browser, typ.name, timings))
            browser.close()
    assert not failures, failures
