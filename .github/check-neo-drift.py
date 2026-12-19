#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Drift check for the BrowserOS neo skills copied into neo-skills/.

BrowserOS neo is the writer of every neo-* skill: `save_skill` rewrites its
live copy, which neo installs into the agents' skill directories next to a
`.browserclaw-managed.json` marker whose `contentHash` is the sha256 of that
SKILL.md. neo-skills/ is a copy, and neo-skills/SHA256SUMS records the hash
each copy was taken at. Three things can drift:

  * repo   — a neo-skills/*/SKILL.md no longer matches SHA256SUMS (a hand
             edit, or a copy without the lock updated). Checked everywhere,
             CI included.
  * neo    — neo's live copy differs from the repo copy (neo learned or was
             revised), or neo holds a skill the repo lacks, or the repo holds
             one neo no longer has. Checked only where neo's copies exist,
             i.e. on the user's own machine; skipped with a note elsewhere.

Usage:
    check-neo-drift.py [ROOT]            report; exit 1 on any drift
    check-neo-drift.py [ROOT] --sync     copy neo's live SKILL.md for every
                                         changed or new skill into the repo
                                         (a new one also gets LICENSE) and
                                         rewrite SHA256SUMS; never deletes
    check-neo-drift.py [ROOT] --repo-only   the repo check alone (CI)

`--home DIR` replaces $HOME when looking for neo's live copies.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import sys
from pathlib import Path

NEO_DIR = "neo-skills"
LOCK = "SHA256SUMS"
MARKER = ".browserclaw-managed.json"
# Where neo installs its live copies, hub first. The hub is the reference copy;
# the others are checked against it so a half-finished neo fan-out shows up too.
LIVE_ROOTS = (
    ".agents/skills",
    ".claude/skills",
    ".config/opencode/skills",
    ".copilot/skills",
    ".cursor/skills",
)


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_lock(repo: Path) -> dict[str, str]:
    lock = repo / NEO_DIR / LOCK
    out: dict[str, str] = {}
    if not lock.exists():
        return out
    for line in lock.read_text().splitlines():
        if not line.strip():
            continue
        digest, name = line.split(maxsplit=1)
        out[name.lstrip("*").removesuffix("/SKILL.md")] = digest
    return out


def write_lock(repo: Path, verified: set[str], old: dict[str, str]) -> None:
    """Re-hash only copies just verified against neo; keep every other entry.

    A copy neo cannot vouch for (hand-edited, or gone from neo) keeps its old
    hash, so --sync never blesses an edit made in the repo, and an entry whose
    copy is missing stays listed until someone removes it on purpose.
    """
    entries = dict(old)
    for name in verified:
        entries[name] = sha256(repo / NEO_DIR / name / "SKILL.md")
    lines = [f"{entries[n]}  {n}/SKILL.md" for n in sorted(entries)]
    (repo / NEO_DIR / LOCK).write_text("\n".join(lines) + "\n")


def live_copies(home: Path) -> dict[str, list[Path]]:
    """neo-* skill name -> neo-managed SKILL.md paths, hub first."""
    found: dict[str, list[Path]] = {}
    for rel in LIVE_ROOTS:
        root = home / rel
        if not root.is_dir():
            continue
        for d in sorted(root.glob("neo-*")):
            marker, skill = d / MARKER, d / "SKILL.md"
            if not (marker.is_file() and skill.is_file()):
                continue
            try:
                managed = json.loads(marker.read_text()).get("managedBy")
            except (OSError, ValueError):
                managed = None
            if managed == "browserclaw":
                found.setdefault(d.name, []).append(skill)
    return found


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("root", nargs="?", default=".")
    ap.add_argument("--sync", action="store_true")
    ap.add_argument("--repo-only", action="store_true")
    ap.add_argument("--home", default=os.path.expanduser("~"))
    args = ap.parse_args(argv)

    repo = Path(args.root).resolve()
    neo = repo / NEO_DIR
    problems: list[str] = []

    # repo: every copy matches the lock, and the lock lists exactly the copies.
    lock = read_lock(repo)
    copies = {p.parent.name: p for p in sorted(neo.glob("neo-*/SKILL.md"))}
    for name, path in copies.items():
        if name not in lock:
            problems.append(f"repo: {name} is not in {NEO_DIR}/{LOCK}")
        elif sha256(path) != lock[name]:
            problems.append(
                f"repo: {name}/SKILL.md differs from {NEO_DIR}/{LOCK} "
                "(edited by hand? the change belongs in neo, then --sync)")
    for name in sorted(set(lock) - set(copies)):
        problems.append(f"repo: {NEO_DIR}/{LOCK} lists {name}, which has no copy")

    if args.repo_only:
        return report(problems, checked_live=None)

    live = live_copies(Path(args.home))
    if not live:
        return report(problems, checked_live=False)

    to_sync: list[str] = []
    verified: set[str] = set()
    for name, paths in sorted(live.items()):
        ref = sha256(paths[0])
        trusted = True
        for other in paths[1:]:
            if sha256(other) != ref:
                problems.append(f"neo: {other} differs from neo's hub copy {paths[0]}")
                trusted = False
        marker_hash = json.loads((paths[0].parent / MARKER).read_text()).get("contentHash")
        if marker_hash and marker_hash != ref:
            problems.append(f"neo: {paths[0]} no longer matches its own {MARKER} contentHash")
            trusted = False
        if not trusted:
            # neo's own copies disagree: nothing here is safe to copy or hash.
            problems.append(f"neo: {name} not synced until neo's copies agree (re-save it in neo)")
            continue
        if name not in copies:
            problems.append(f"neo: {name} is in neo but not in {NEO_DIR}/ (new skill)")
            to_sync.append(name)
        elif sha256(copies[name]) != ref:
            problems.append(f"neo: {name} differs from neo's live copy ({ref[:12]}); neo revised it, or the repo copy changed")
            to_sync.append(name)
        elif lock.get(name) != ref:
            verified.add(name)  # copy matches neo; only the lock is stale
    for name in sorted(set(copies) - set(live)):
        problems.append(
            f"neo: {name} is in {NEO_DIR}/ but neo no longer has it "
            "(delete it from the repo only if that is intended)")

    if args.sync and (to_sync or verified):
        for name in to_sync:
            dest = neo / name
            dest.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(live[name][0], dest / "SKILL.md")
            if not (dest / "LICENSE").exists():
                shutil.copyfile(repo / "LICENSE", dest / "LICENSE")
            print(f"synced {name} from {live[name][0]}")
        write_lock(repo, verified | set(to_sync), lock)
        return main([str(repo), "--home", args.home])
    if args.sync and any(p.startswith("repo:") for p in problems):
        print("nothing to copy from neo; fix the repo-side problems first", file=sys.stderr)
    return report(problems, checked_live=True)


def report(problems: list[str], checked_live: bool | None) -> int:
    if checked_live is False:
        print("note: no neo-managed skills found on this machine; neo-side check skipped",
              file=sys.stderr)
    for p in problems:
        print(f"DRIFT ({p.split(':', 1)[0]}):{p.split(':', 1)[1]}")
    if problems:
        print(f"{len(problems)} neo-skill drift problem(s). "
              "Run `python3 .github/check-neo-drift.py . --sync`, review, "
              "and commit neo-skills/ with its SHA256SUMS.", file=sys.stderr)
        return 1
    print("neo skills: no drift")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
