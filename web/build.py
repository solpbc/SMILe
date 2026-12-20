# SPDX-License-Identifier: MIT
# Copyright (c) 2026 sol pbc
"""Build with the native lockfile, without changing the watch crates."""

import json
import os
import shutil
import subprocess
from pathlib import Path

os.chdir(Path(__file__).resolve().parents[1])
target = "wasm32-unknown-unknown"
out = Path("target/web")
out.mkdir(parents=True, exist_ok=True)
# Keep local registry and checkout paths out of the public Wasm binary.
flags = os.environ.get("CARGO_ENCODED_RUSTFLAGS")
extra = flags.split("\x1f") if flags else os.environ.get("RUSTFLAGS", "").split()
cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
remaps = [
    f"--remap-path-prefix={cargo_home}=/cargo",
    f"--remap-path-prefix={Path.cwd()}=/smile",
]
os.environ["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(extra + remaps)
logs = subprocess.check_output(
    [
        "cargo",
        "build",
        "--lib",
        "--locked",
        "--release",
        "--target",
        target,
        "--message-format=json-render-diagnostics",
    ]
)
# Cargo can store dependencies in a shared folder or a separate one per crate.
deps = set()
for line in logs.splitlines():
    entry = json.loads(line)
    for file in entry.get("filenames", []):
        if file.endswith(".rlib"):
            deps.add(str(Path(file).parent))
            if entry["target"]["name"] == "smile":
                core = file
subprocess.run(
    [
        "rustc",
        "web/bridge.rs",
        *remaps,
        "--crate-type=cdylib",
        "--edition=2024",
        "--target",
        target,
        "-Copt-level=s",
        "-Cstrip=symbols",
        "-Cpanic=abort",
        "--extern",
        "smile=" + core,
        *["-Ldependency=" + p for p in sorted(deps)],
        "-o",
        out / "smile.wasm",
    ],
    check=True,
)
for file in ["web/smile.js", "LICENSE", "NOTICES.txt"]:
    shutil.copy(file, out)

# One portable document. No fetches or service worker needed when opened offline.
import base64
import gzip
import html
import sys

sys.path.insert(0, "tools")
from cases import cases, groups, trace

examples = {}
for name in cases:
    events = trace(name)
    examples[name] = [
        Path("art", name + ".svg").read_text(),
        events.read_text() if events else "",
    ]
payload = json.dumps([groups, examples], ensure_ascii=True).replace("<", "\\u003c")
app = Path("web/playground.js").read_text().replace("BUNDLED_EXAMPLES", payload)
# Normalize the gzip OS byte across Python versions and build hosts.
binary = bytearray(gzip.compress((out / "smile.wasm").read_bytes(), compresslevel=9, mtime=0))
binary[9] = 255
app = app.replace("@@BINARY@@", base64.b64encode(binary).decode())
page = Path("web/index.html").read_text()
for key, value in {
    "LICENSE": html.escape(
        Path("LICENSE").read_text() + "\n" + Path("NOTICES.txt").read_text()
    ),
    "CSS": Path("web/style.css").read_text(),
    "PLAYER": Path("web/smile.js").read_text() + "\n" + Path("web/compact.js").read_text(),
    "APP": app,
}.items():
    page = page.replace("@@" + key + "@@", value)
(out / "index.html").write_text(page)
print(out / "index.html", len(page.encode()), "bytes")
