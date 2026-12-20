# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Reproduce dependency notices from the exact locked registry sources."""

import json
import subprocess
import sys
from pathlib import Path

packages = json.loads(
    subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1"])
)["packages"]
sections = []
for package in sorted(packages, key=lambda p: (p["name"], p["version"])):
    if not package["source"]:
        continue
    choices = package["license"].split(" OR ")
    if not set(choices).intersection({"MIT", "BSD-2-Clause", "BSD-3-Clause", "Zlib"}):
        raise ValueError(package["name"])
    folder = Path(package["manifest_path"]).parent
    name = package["name"] + "-" + package["version"]
    license_file = next(
        folder / f
        for f in ["LICENSE-MIT", "LICENSE-MIT.md", "LICENSE", "LICENSE.md"]
        if (folder / f).is_file()
    )
    license_text = "\n".join(
        line.rstrip() for line in license_file.read_text().splitlines()
    )
    if "MIT" in choices and "permission is hereby granted" not in " ".join(
        license_text.lower().split()
    ):
        raise ValueError(name)
    sections.append(name + "\n" + license_text.strip())
path = Path("NOTICES.txt")
content = "\n\n".join(sections) + "\n"
if "--write" in sys.argv:
    path.write_text(content)
elif path.read_text() != content:
    sys.exit("Review dependency licenses and run python3 tools/notices.py --write")
print(len(sections), "registry packages")
