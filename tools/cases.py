# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Shared test selection and capture provenance."""

import hashlib
import json
from pathlib import Path

groups = json.loads(Path("tools/cases.json").read_text())
cases = {k: v for group in groups.values() for k, v in group.items()}
if len(cases) != sum(map(len, groups.values())) or set(cases) != {
    p.stem for p in Path("art").glob("*.svg")
}:
    raise ValueError("Every drawing must appear exactly once")


def select(names):
    for name in names or ["all"]:
        for scene in cases if name == "all" else groups.get(name, [name]):
            yield scene, cases[scene]


def trace(scene):
    path = Path("art", ("input" if scene in groups["demos"] else scene) + ".txt")
    return path if path.exists() else None


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def source():
    files = [
        Path(x) for x in ["Cargo.toml", "Cargo.lock", "smile.h", "settings.gradle"]
    ]
    for root in ["src", "apple", "wear", "library"]:
        files.extend(
            p
            for p in Path(root).rglob("*")
            if p.suffix
            in (
                ".modulemap",
                ".swift",
                ".java",
                ".c",
                ".rs",
                ".gradle",
                ".sh",
                ".yml",
                ".xml",
                ".pro",
            )
            and "build" not in p.parts
            and ".gradle" not in p.parts
        )
    return hashlib.sha256(
        "".join(str(p) + digest(p) for p in sorted(files)).encode()
    ).hexdigest()


def receipt(path, scene, ms):
    events = trace(scene)
    return {
        "source": source(),
        "scene": scene,
        "ms": ms,
        "image": digest(path),
        "art": digest(Path("art", scene + ".svg")),
        "trace": digest(events) if events else "",
    }


def fingerprint(side):
    binary = {
        "apple": "target/apple/Build/Products/Release-watchsimulator/Demo.app/Demo",
        "wear": "wear/build/outputs/apk/debug/wear-debug.apk",
    }[side]
    return digest(Path(binary)) + ":" + source()


if __name__ == "__main__":
    import sys

    if len(sys.argv) == 2:
        side = sys.argv[1]
        Path("target", side + ".build").write_text(fingerprint(side))
    for name, times in cases.items():
        if (
            not times
            or times != sorted(set(times))
            or not all(isinstance(t, int) and t >= 0 for t in times)
        ):
            raise ValueError(name)
