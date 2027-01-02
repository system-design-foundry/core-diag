#!/usr/bin/env python3
"""Compile SONG Core Diag with SONG Provenance and test the generated Rust API."""
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("song", type=Path, help="path to a built SONG compiler")
    parser.add_argument("provenance", type=Path, help="path to Provenance's song/core.song")
    args = parser.parse_args()
    compiler = args.song.resolve()
    provenance = args.provenance.resolve()
    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    sources = sorted((ROOT / "song").glob("*.song"))
    sources.append(ROOT / "tests/song/codecs.song")
    with tempfile.TemporaryDirectory(prefix="song-core-diag-", dir=target) as directory:
        output = Path(directory) / "build"
        subprocess.run(
            [compiler, "build", provenance, *sources, "--target", "rust", "--output", output],
            cwd=ROOT,
            check=True,
        )
        product = output / "song_output"
        tests = product / "tests"
        binaries = product / "src" / "bin"
        tests.mkdir()
        binaries.mkdir()
        shutil.copyfile(ROOT / "tests/song/rendering.rs", tests / "rendering.rs")
        shutil.copyfile(ROOT / "tests/song/console.rs", binaries / "console.rs")
        subprocess.run(
            ["cargo", "test", "--offline", "--test", "rendering"],
            cwd=product,
            check=True,
        )


if __name__ == "__main__":
    main()
