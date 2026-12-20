# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Run the demo in the foreground on a dedicated test watch."""

import os
import re
import subprocess
import sys
import time

side, device, *scenes = sys.argv[1:]
assert side in ("apple", "wear")
app = "org.solpbc.smile"
tool = ["xcrun", "simctl"] if side == "apple" else ["adb", "-s", device]


def call(*args, **kw):
    return subprocess.check_output(tool + list(args), text=True, timeout=45, **kw)


if side == "wear":
    call("install", "-r", "wear/build/outputs/apk/benchmark/wear-benchmark.apk")
else:
    call(
        "install", device, "target/apple/Build/Products/Release-watchsimulator/Demo.app"
    )
for case, scene in (
    [("probe", "gauge")]
    + [(mode, "harbour") for mode in ("cached", "rebuild", "rebuild", "cached")]
    + [("cached", name) for name in scenes]
):
    print(scene, case, flush=True)
    if side == "apple":
        proc = subprocess.Popen(
            tool + ["launch", "--terminate-running-process", "--console", device, app],
            stdout=subprocess.PIPE,
            text=True,
            env=dict(os.environ, SIMCTL_CHILD_ART=scene, SIMCTL_CHILD_BENCH=case),
        )
    else:
        call(
            "shell",
            "am",
            "start",
            "-S",
            "-W",
            "-n",
            app + "/.Demo",
            "--es",
            "art",
            scene,
            "--es",
            "bench",
            case,
        )
        pid = call("shell", "pidof", app).strip()
    time.sleep(4 if case == "probe" else 10)
    if side == "apple":
        call("terminate", device, app)
        result = proc.communicate(timeout=30)[0]
    else:
        result = call("logcat", "-d", "--pid=" + pid, "-v", "raw", "SMILe:I", "*:S")
    print(result, flush=True)
    if case == "probe":
        first, again, last = map(int, re.findall(r"tap=(\d+)", result))
        frames = [
            (int(t), int(w)) for t, w in re.findall(r"ms=(\d+) wake=(-?\d+)", result)
        ]
        assert first < again < first + 200 < again + 200 < last
        assert any(t < first and w == 0 for t, w in frames)
        assert any(first + 200 <= t < again + 200 and w == -1 for t, w in frames)
        for at, end in [(again, last), (last, 100000)]:
            active = [t for t, w in frames if at <= t < end and w == -1]
            idle = [t for t, w in frames if at + 200 <= t < end and w == 0]
            assert active and idle and max(active) < min(idle) and max(idle) < at + 400
    else:
        assert case in result and "frames=180" in result
        assert int(re.search(r"p95_ns=(\d+)", result).group(1)) < 1e9 / 30
