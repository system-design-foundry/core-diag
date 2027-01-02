#!/usr/bin/env python3
"""Verify exact Provenance and Builder caches without network access or edits."""
from pathlib import Path
import subprocess
import sys
from dependencies import verify

if __name__ == "__main__":
    provenance = verify(Path(__file__).resolve().parents[1])
    subprocess.run([sys.executable, str(provenance / "scripts/check-builder.py")], check=True)
