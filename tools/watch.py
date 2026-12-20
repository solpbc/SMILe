# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Build, verify the consumer and run a target's complete suite."""

import subprocess
import sys
from pathlib import Path

side, device, *groups = sys.argv[1:]
if side not in ("apple", "wear"):
    raise ValueError("choose apple or wear")
subprocess.run(["bash", side + "/build.sh"], check=True)
for tool, extra in [("smoke", []), ("capture", groups)]:
    subprocess.run(
        [sys.executable, "tools/" + tool + ".py", side, device, *extra], check=True
    )
if not groups or groups == ["all"]:
    with Path("captures", side + "-live.txt").open("w") as f:
        subprocess.run(
            [
                sys.executable,
                "tools/measure.py",
                side,
                device,
                "voyage",
                "eclipse",
                "linked",
                "morph",
                "cutout",
                "stencil",
                "runs",
                "dash-live",
                "gradient-spin",
            ],
            stdout=f,
            check=True,
        )
