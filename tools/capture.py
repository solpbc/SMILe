# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Capture one local simulator or emulator. Run from the repository root."""
import hashlib
import pathlib
import subprocess
import sys
import time
import zipfile

side, device, *scenes = sys.argv[1:]
assert side in ("wear", "apple") and scenes
out = pathlib.Path("captures")
out.mkdir(exist_ok=True)
app = "org.solpbc.smile"


def run(*args, **kw):
    subprocess.run(tool + list(args), check=True, timeout=90, **kw)


def bundled(name):
    if side=="apple":
        return pathlib.Path("target/apple/Build/Products/Release-watchsimulator/Demo.app",name).read_bytes()
    with zipfile.ZipFile("wear/build/outputs/apk/debug/wear-debug.apk") as apk:
        return apk.read("assets/"+name)


for name in ["input.txt"]+[s+".svg" for s in scenes]:
    if bundled(name)!=pathlib.Path("art",name).read_bytes():
        raise ValueError("Rebuild after changing "+name)

if side == "apple":
    tool = ["xcrun", "simctl"]
    run("install", device, "target/apple/Build/Products/Release-watchsimulator/Demo.app")
else:
    tool = ["adb", "-s", device]
    run("install", "-r", "wear/build/outputs/apk/debug/wear-debug.apk")

for scene in scenes:
    for ms in (0, 1060, 1090, 1271):
        path = out / f"{scene}-{ms}-{side}.png"
        if side == "apple":
            run("launch", "--terminate-running-process", device, app,
                env=dict(__import__("os").environ, SIMCTL_CHILD_ART=scene, SIMCTL_CHILD_MS=str(ms)))
            time.sleep(2)
            run("io", device, "screenshot", str(path))
        else:
            run("shell", "am", "start", "-W", "-S", "-n", app+"/.Demo",
                "--es", "art", scene, "--el", "ms", str(ms))
            time.sleep(1)
            with path.open("wb") as f:
                run("exec-out", "screencap", "-p", stdout=f)
        data = bundled(scene+".svg") + bundled("input.txt")
        path.with_suffix(".sha").write_text(hashlib.sha256(data).hexdigest())
        print(path, device, hashlib.sha256(path.read_bytes()).hexdigest())
