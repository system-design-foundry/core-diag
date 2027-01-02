#!/usr/bin/env python3
"""Acquire pinned Provenance, its pinned Builder, and Builder's native seed."""
import argparse
from pathlib import Path
import subprocess
import sys
from dependencies import acquire

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--provenance-source", type=Path, help="optional local Provenance Git object source")
    parser.add_argument("--builder-source", type=Path, help="optional local Builder Git object source")
    parser.add_argument("--provenance-assets", type=Path, help="offline folder with Builder's exact native Provenance seed ZIP")
    args = parser.parse_args()
    provenance = acquire(Path(__file__).resolve().parents[1], args.provenance_source)
    command = [sys.executable, str(provenance / "scripts/acquire-builder.py")]
    if args.builder_source:
        command += ["--source", str(args.builder_source.resolve())]
    if args.provenance_assets:
        command += ["--provenance-assets", str(args.provenance_assets.resolve())]
    subprocess.run(command, check=True)
