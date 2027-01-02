"""Exact Provenance source acquisition for the Core Diag recipe crate."""
import json
from pathlib import Path
import subprocess


def git(root, *args):
    return subprocess.check_output(["git", "-C", str(root), *args], text=True).strip()


def load_lock(root):
    lock = json.loads((root / "dependencies/provenance.json").read_text())
    if (lock.get("schema_version"), lock.get("repository"), lock.get("directory")) != (
        1, "https://github.com/system-design-foundry/provenance.git", ".toolchains/provenance"
    ):
        raise ValueError("unsupported Provenance dependency lock")
    revision = lock.get("revision", "")
    if len(revision) != 40 or any(c not in "0123456789abcdef" for c in revision):
        raise ValueError("Provenance revision must be a full Git commit ID")
    return lock


def verify(root):
    lock = load_lock(root)
    destination = root / lock["directory"]
    if any(p.is_symlink() for p in (destination, destination.parent)):
        raise ValueError("dependency cache must not use symlinks")
    if Path(git(destination, "rev-parse", "--show-toplevel")).resolve() != destination:
        raise ValueError("Provenance cache is not an independent repository")
    if git(destination, "rev-parse", "HEAD") != lock["revision"]:
        raise ValueError("Provenance cache revision differs; left unchanged")
    if git(destination, "remote", "get-url", "origin") != lock["repository"]:
        raise ValueError("Provenance cache repository differs")
    if git(destination, "status", "--porcelain=v1", "--untracked-files=all"):
        raise ValueError("Provenance cache has source changes; left unchanged")
    print(f"Verified Provenance {lock['revision']} at {destination}")
    return destination


def acquire(root, source=None):
    lock = load_lock(root)
    destination = root / lock["directory"]
    if any(p.is_symlink() for p in (destination, destination.parent)):
        raise ValueError("dependency cache must not use symlinks")
    if not destination.exists():
        if source is not None:
            source = source.resolve()
            if Path(git(source, "rev-parse", "--show-toplevel")).resolve() != source:
                raise ValueError("local Provenance source must be a repository root")
            if git(source, "remote", "get-url", "origin") != lock["repository"]:
                raise ValueError("local Provenance repository differs")
            git(source, "cat-file", "-e", lock["revision"] + "^{commit}")
        destination.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "clone", "--no-hardlinks", "--no-checkout", "-c",
                        "core.autocrlf=false", str(source or lock["repository"]), str(destination)], check=True)
        git(destination, "remote", "set-url", "origin", lock["repository"])
        git(destination, "checkout", "--detach", lock["revision"])
    return verify(root)
