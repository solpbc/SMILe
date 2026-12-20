# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Capture one local simulator or emulator. Run from the repository root."""

import json
import pathlib
import subprocess
import sys
import time
import zipfile

from cases import groups, fingerprint, receipt, select, trace

side, device, *scenes = sys.argv[1:]
assert side in ("wear", "apple")
out = pathlib.Path("captures")
out.mkdir(exist_ok=True)
app = "org.solpbc.smile"


def run(*args, **kw):
    subprocess.run(tool + list(args), check=True, timeout=90, **kw)


def bundled(name):
    if side == "apple":
        return pathlib.Path(
            "target/apple/Build/Products/Release-watchsimulator/Demo.app", name
        ).read_bytes()
    with zipfile.ZipFile("wear/build/outputs/apk/debug/wear-debug.apk") as apk:
        return apk.read("assets/" + name)


build = fingerprint(side)
if build != pathlib.Path("target", side + ".build").read_text():
    raise ValueError("Rebuild after changing source or binary")
scenes = dict(select(scenes))
for name in [trace(s).name for s in scenes if trace(s)] + [s + ".svg" for s in scenes]:
    if bundled(name) != pathlib.Path("art", name).read_bytes():
        raise ValueError("Rebuild after changing " + name)

if side == "apple":
    tool = ["xcrun", "simctl"]
    run(
        "install", device, "target/apple/Build/Products/Release-watchsimulator/Demo.app"
    )
else:
    tool = ["adb", "-s", device]
    run("install", "-r", "wear/build/outputs/apk/debug/wear-debug.apk")

if side == "apple":
    root = subprocess.check_output(
        tool + ["get_app_container", device, app, "data"], text=True
    ).strip()
    metrics = pathlib.Path(root, "Documents/metrics.json")
(out / f"{side}.build").write_text(build)
for scene, times in scenes.items():
    for ms in times:
        path = out / f"{scene}-{ms}-{side}.png"
        if side == "apple":
            metrics.unlink(missing_ok=True)
            run(
                "launch",
                "--terminate-running-process",
                device,
                app,
                env=dict(
                    __import__("os").environ,
                    SIMCTL_CHILD_BENCH="fixed",
                    SIMCTL_CHILD_ART=scene,
                    SIMCTL_CHILD_MS=str(ms),
                ),
            )
            time.sleep(2)
            stats = json.loads(metrics.read_text())
            run("io", device, "screenshot", str(path))
        else:
            run("shell", "run-as", app, "rm", "-f", "files/metrics.json")
            run(
                "shell",
                "am",
                "start",
                "-W",
                "-S",
                "-n",
                app + "/.Demo",
                "--es",
                "bench",
                "fixed",
                "--es",
                "art",
                scene,
                "--ez",
                "square",
                "true"
                if scene == "square" or scene in groups["light"] or __import__("os").getenv("SQUARE") == "1"
                else "false",
                "--el",
                "ms",
                str(ms),
            )
            time.sleep(1.5)
            stats = json.loads(
                subprocess.check_output(
                    tool + ["exec-out", "run-as", app, "cat", "files/metrics.json"]
                )
            )
            with path.open("wb") as f:
                run("exec-out", "screencap", "-p", stdout=f)
        info = receipt(path, scene, ms)
        info.update(build=build, stats=stats)
        path.with_suffix(".json").write_text(json.dumps(info))
        print(path, device, info["image"])
