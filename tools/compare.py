# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Compare fixed native crops with paused browser SMIL."""

import csv
import json
import sys
from io import BytesIO
from pathlib import Path

import numpy as np
from cases import groups, receipt, select, trace
from PIL import Image
from playwright.sync_api import sync_playwright

dest = Path("captures")
report = []

script = """([trace,ms])=>{
const svg=document.querySelector('svg');
svg.pauseAnimations();svg.setCurrentTime(0);
for (const line of trace.trim().split('\\n')){
 if (!line) continue;
 const [t,id,k,value]=line.split(' ');
 if (+t>ms) break;
 svg.setCurrentTime(+t/1000);
 const target=document.getElementById(id);
 if (+k===0) target.beginElement();
 else if (+k===1) {
   const pivot=target.getAttribute('transform').match(/rotate[(][^ ,)]+(.*)[)]/)[1];
   target.setAttribute('transform','rotate('+value+pivot+')');
 } else if (+k===4) target.setAttribute('transform','scale('+value+')');
 else if (+k===8 && ['linearGradient','radialGradient'].includes(target.localName)) {
   for (const stop of target.children)
     stop.setAttribute('stop-color','#'+(+value).toString(16).padStart(6,'0'));
 } else if (+k===5 || +k===6 || +k===17) {
   const m=target.transform.baseVal.consolidate()?.matrix || svg.createSVGMatrix();
   if (+k===17) {m.a=m.d=+value; m.b=m.c=0;} else m[+k===5?'e':'f']=+value;
   target.transform.baseVal.initialize(svg.createSVGTransformFromMatrix(m));
 } else if (+k===16) target.endElement();
 else {
   let a=({2:'fill-opacity',3:'stroke-opacity',7:'opacity',8:'fill',9:'stroke',10:'x',11:'y',
      12:'r',13:'width',14:'height',15:'stroke-width'})[k];
   if (target.localName==='stop') a=+k===8?'stop-color':'stop-opacity';
   if (!a) throw Error('unsupported input '+k);
   if (['circle','ellipse'].includes(target.localName) && ['x','y'].includes(a)) a='c'+a;
   target.setAttribute(a,(+k===8||+k===9)?'#'+(+value).toString(16).padStart(6,'0'):value);
 }
}
svg.setCurrentTime(ms/1000);
return document.getElementById('ping')?.parentNode.r.animVal.value;
}"""


def errors(scene, crop, original):
    diff = np.abs(np.asarray(crop, dtype=float) - np.asarray(original))
    if scene not in groups["demos"]:
        a, b = [
            np.asarray(im.resize((60, 60), Image.Resampling.BOX), dtype=float)
            for im in (crop, original)
        ]
        return diff.mean(), np.abs(a - b).reshape(10, 6, 10, 6, 3).mean(
            axis=(1, 3, 4)
        ).max()
    x, z = (
        (234, 108)
        if scene == "gauge"
        else (256, 191)
        if scene == "trail"
        else (180, 180)
    )
    return diff.mean(), diff[z - 22 : z + 22, x - 22 : x + 22].mean()


def accepted(mean, local):
    return mean < 8 and local < 20


def verify(scene, crop, original, mean, local):
    if scene in groups["fonts"]:

        def glyph(im):
            pixels = np.asarray(im).astype(float)
            ink = pixels.max(axis=2)
            y, x = np.where(ink > 64)
            return np.array([x.min(), y.min(), x.max(), y.max()]), ink.sum()

        left, mass = glyph(crop)
        right, refmass = glyph(original)
        assert mean < 8 and 0.72 < mass / refmass < 1.4
        assert all(abs(left - right) <= np.array([15, 6, 15, 6]))

        def ink_color(image):
            rgb = np.asarray(image, dtype=float)
            return np.median(rgb[rgb.max(axis=2) > 225], axis=0)

        assert max(abs(ink_color(crop) - ink_color(original))) < 12
    else:
        assert accepted(mean, local), (scene, mean, local)


def check(browser, scene, times):
    xml = Path("art", scene + ".svg").read_text()
    events = trace(scene).read_text() if trace(scene) else ""
    sheet = Image.new("RGB", (3 * 360, len(times) * 360))
    for y, ms in enumerate(times):
        # The exported fixture has intrinsic dimensions but no viewBox.
        # Render at its authored size before normalizing both crops.
        side_px = 200 if scene == "export" else 360
        page = browser.new_page(viewport={"width": side_px, "height": side_px})
        page.set_content(
            "<style>body{margin:0;background:black}svg{width:100%;height:100%}</style>"
            + xml
        )
        if scene in groups["host"]:
            page.evaluate(script, ["", ms])
            untouched = Image.open(BytesIO(page.screenshot())).convert("RGB")
        radius = page.evaluate(script, [events, ms])
        if scene == "trail":
            assert abs(radius - [2, 12, 6, 2][y]) < 0.01, (ms, radius)
        if scene == "gauge":
            assert abs(radius - [1, 8, 4, 12][y]) < 0.01, (ms, radius)
        ref = dest / f"{scene}-{ms}-browser.png"
        page.screenshot(path=str(ref))
        if scene in (
            "mask",
            "clip",
            "mask-alpha",
            "matrixcolor",
            "blend",
            "blur",
            "offset",
        ):
            page.evaluate("""() => {
              for(const attr of ['mask','clip-path','filter','style'])
                document.querySelectorAll('svg ['+attr+']').forEach(n=>n.removeAttribute(attr))
            }""")
            missing = Image.open(BytesIO(page.screenshot())).convert("RGB")
            assert not accepted(
                *errors(scene, missing, Image.open(ref).convert("RGB"))
            ), (scene, "missing effect escaped")
        page.close()
        original = (
            Image.open(ref).convert("RGB").resize((360, 360), Image.Resampling.LANCZOS)
        )
        if scene in groups["host"]:
            assert not accepted(*errors(scene, untouched, original)), (
                scene,
                "missing input escaped",
            )
        sheet.paste(original, (0, y * 360))
        for col, side in enumerate(("apple", "wear"), 1):
            path = dest / f"{scene}-{ms}-{side}.png"
            info = json.loads(path.with_suffix(".json").read_text())
            build = info.pop("build")
            assert build == (dest / f"{side}.build").read_text() and build.endswith(
                ":" + info["source"]
            )
            stats = info.pop("stats")
            assert info == receipt(path, scene, ms), f"stale capture {path}"
            assert len(stats["draw"]) == 25 and len(stats["interval"]) == 24
            p95 = np.percentile(stats["draw"][1:], 95) / 1e6
            assert p95 < 1000 / 30, (path, p95)
            image = Image.open(path).convert("RGB")
            w, h = image.size
            s = (min(w, h) * 4 // 5) if side == "wear" else min(w, h) // 2 * 4 // 5 * 2
            if scene == "square" or (side == "wear" and scene in groups["light"]):
                s = (
                    int((min(w, h) - 16) / np.sqrt(2))
                    if side == "wear"
                    else min(w, h) - 96
                )
            a, b = (w - s) // 2, (h - s) // 2
            crop = image.crop((a, b, a + s, b + s)).resize(
                (360, 360), Image.Resampling.LANCZOS
            )
            sheet.paste(crop, (col * 360, y * 360))
            mean, local = errors(scene, crop, original)
            print(
                scene,
                ms,
                side,
                round(mean, 3),
                round(local, 3),
                "load/draw95 ms",
                round(stats["load"][0] / 1e6, 3),
                round(p95, 3),
            )
            assert not accepted(
                *errors(scene, Image.new("RGB", crop.size), original)
            ), "blank control passed"
            verify(scene, crop, original, mean, local)
            report.append(
                {
                    "scene": scene,
                    "ms": ms,
                    "side": side,
                    "mean": round(mean, 4),
                    "local": round(local, 4),
                    "load_ms": stats["load"][0] / 1e6,
                    "first_ms": stats["draw"][0] / 1e6,
                    "p95_ms": round(p95, 6),
                    "p99_ms": round(np.percentile(stats["draw"][1:], 99) / 1e6, 6),
                    "max_ms": max(stats["draw"][1:]) / 1e6,
                    "interval95_ms": round(
                        np.percentile(stats["interval"], 95) / 1e6, 6
                    ),
                }
            )
            if scene in ("morph", "cutout", "dash-live", "stencil", "smile", "halo", "ripples", "lanterns", "curtain") and y == 1:
                stale = sheet.crop((col * 360, 0, (col + 1) * 360, 360))
                assert not accepted(*errors(scene, stale, original)), (
                    scene,
                    "stale geometry escaped",
                )
            if scene == "gauge" and ms == 1090:
                stale = sheet.crop((col * 360, 360, (col + 1) * 360, 720))
                assert not accepted(*errors(scene, stale, original)), (
                    "stale child escaped"
                )
    sheet.save(dest / f"{scene}-pair.png")


if __name__ == "__main__":
    with sync_playwright() as p:
        browser = p.chromium.launch(
            executable_path=__import__("os").environ.get("CHROME")
        )
        for scene, times in select(sys.argv[1:]):
            check(browser, scene, times)
        browser.close()

    with (dest / "report.csv").open("w", newline="") as output:
        writer = csv.DictWriter(
            output, fieldnames=report[0].keys(), lineterminator="\n"
        )
        writer.writeheader()
        writer.writerows(report)
    for platform in ["apple", "wear"]:
        rows = [r for r in report if r["side"] == platform]
        print(
            platform,
            len(rows),
            "poses, maxima",
            {k: max(r[k] for r in rows) for k in list(rows[0])[3:]},
        )
