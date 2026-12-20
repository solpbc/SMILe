# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Build and launch a standalone app with only the packaged player."""

import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

side, device = sys.argv[1:]
app = "example.smoke"
with tempfile.TemporaryDirectory() as temp:
    root = Path(temp)

    def run(*args):
        subprocess.run(args, cwd=root, check=True, timeout=300)

    if side == "apple":
        shutil.copytree("target/SMILe", root / "SMILe")
        shutil.copy("tools/consumer/Demo.swift", root)
        spec = Path("apple/project.yml").read_text().replace("org.solpbc.smile", app)
        spec = spec.replace("../target/SMILe", "SMILe").replace(
            "      - path: ../art\n        buildPhase: resources\n", ""
        )
        (root / "project.yml").write_text(spec)
        run("xcodegen", "generate")
        run(
            "xcodebuild",
            "-quiet",
            "-scheme",
            "Demo",
            "-configuration",
            "Release",
            "-destination",
            "generic/platform=watchOS Simulator",
            "-derivedDataPath",
            "out",
            "ARCHS=arm64",
            "build",
        )
        run(
            "xcrun",
            "simctl",
            "install",
            device,
            "out/Build/Products/Release-watchsimulator/Demo.app",
        )
        proc = subprocess.Popen(
            [
                "xcrun",
                "simctl",
                "launch",
                "--console",
                "--terminate-running-process",
                device,
                app,
            ],
            stdout=subprocess.PIPE,
            text=True,
        )
        time.sleep(3)
        run("xcrun", "simctl", "io", device, "screenshot", "smoke.png")
        run("xcrun", "simctl", "terminate", device, app)
        run("xcrun", "swift", str(Path("tools/consumer/pixels.swift").resolve()))
        log = proc.communicate(timeout=20)[0]
    elif side == "wear":
        shutil.copy("library/build/outputs/aar/library-release.aar", root)
        (root / "settings.gradle").write_text(
            Path("settings.gradle").read_text().split("include ")[0]
        )
        spec = Path("wear/build.gradle").read_text().replace("org.solpbc.smile", app)
        spec = spec.replace("../library/build/outputs/aar/", "").replace(
            "    sourceSets.main.assets.srcDirs = ['../art']", ""
        )
        (root / "build.gradle").write_text(spec)
        src = root / "src/main/java"
        src.mkdir(parents=True)
        shutil.copy("tools/consumer/Demo.java", src)
        shutil.copy("wear/src/main/AndroidManifest.xml", src.parent)
        run("gradle", "--console", "plain", "assembleDebug")
        adb = ["adb", "-s", device]
        run(
            *adb, "install", "-r", str(next(root.glob("build/outputs/apk/debug/*.apk")))
        )
        run(*adb, "shell", "am", "start", "-W", "-S", "-n", app + "/.Demo")
        pid = subprocess.check_output(adb + ["shell", "pidof", app], text=True).strip()
        log = subprocess.check_output(
            adb + ["logcat", "-d", "--pid=" + pid, "-v", "raw", "SMILe:I", "*:S"],
            text=True,
        )
    else:
        raise ValueError(side)
    if "SMILe consumer passed" not in log:
        raise RuntimeError(log)
    print(side, "standalone consumer passed")
