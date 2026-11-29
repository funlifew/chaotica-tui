#!/usr/bin/env python3
"""Regenerate or verify README's attractor atlas from the Rust catalog."""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
README = ROOT / "README.md"
START = "<!-- BEGIN GENERATED ATLAS -->"
END = "<!-- END GENERATED ATLAS -->"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Fail if the atlas is stale or media is absent")
    args = parser.parse_args()
    env = dict(os.environ, CARGO_TERM_COLOR="never")
    gallery = subprocess.check_output(
        ["cargo", "+stable", "run", "--locked", "--quiet", "--example", "catalog"],
        cwd=ROOT,
        env=env,
        encoding="utf-8",
    ).strip()
    original = README.read_text(encoding="utf-8")
    if original.count(START) != 1 or original.count(END) != 1:
        parser.error("README must contain exactly one atlas marker pair.")
    before, remainder = original.split(START, 1)
    _, after = remainder.split(END, 1)
    updated = f"{before}{START}\n\n{gallery}\n\n{END}{after}"

    if args.check:
        if updated != original:
            print("README's atlas is stale; run python3 scripts/update_catalog.py", file=sys.stderr)
            raise SystemExit(1)
        links = set(re.findall(r"docs/media/[a-z0-9-]+\.(?:png|gif|mp4)", updated))
        missing = [name for name in sorted(links) if not (ROOT / name).is_file() or (ROOT / name).stat().st_size == 0]
        if missing:
            print("Missing atlas media: " + ", ".join(missing), file=sys.stderr)
            raise SystemExit(1)
        print(f"Atlas is up to date; {len(links)} media paths verified.")
    else:
        README.write_text(updated, encoding="utf-8")
        print("Updated README attractor atlas.")


if __name__ == "__main__":
    main()
