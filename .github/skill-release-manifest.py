#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Per-skill fingerprints, versions and the upload todo for a Construct release.

A release ships one archive per platform, and the web platforms (claude.ai,
ChatGPT, Gemini, Grok, MiniMax, Perplexity) are updated by hand, one skill at
a time. Nothing in a platform's UI says which revision of a skill it holds, so
this script records, for every skill, two things that do:

  * fingerprint: sha256 over the skill's shipped source files (SKILL.md,
    LICENSE*, CREDITS.md, references/**, assets/**, plus the palette the build
    vendors into two skills). The same checkout always gives the same value,
    so `check` can tell whether the tree in front of you is what a release
    shipped. It is the primary identifier.
  * version: `metadata.version` from the SKILL.md frontmatter, when present.
    Secondary and human-readable; on targets that keep `metadata:` it is also
    visible in the uploaded bundle, which helps when in doubt.

  * standard_version: the Steelbore Standard version the skill was last
    revised under, i.e. the version `spacecraft-steelbore-standard` carried
    at the last commit that touched the skill's shipped files. Derived from
    git history, never written by hand, so it cannot go stale the way a pin
    in the skill would (check-skill-refs.py forbids those). Needs full
    history; null in a shallow clone.

and, per target, the sha256 of each skill's bundle. Comparing those bundle
hashes with the previous release's archives says exactly which uploads each
platform needs; `todo` writes that as a checklist for a GitHub issue.

Usage:
    skill-release-manifest.py skills ROOT BUILD_JSON
        JSON object {skill: {version, fingerprint, bundles: {target: sha}}}.
    skill-release-manifest.py todo ROOT BUILD_JSON PREVIOUS_DIR TAG PREV_TAG OUT_MD
        Checklist of uploads that differ from the archives extracted under
        PREVIOUS_DIR (construct-bundles-<target>/<file>), leaving out the
        skills in NOT_ON_PLATFORM. Writes nothing and exits 0 when no upload is
        needed. PREV_TAG may be empty.
    skill-release-manifest.py check ROOT MANIFEST_JSON
        Compare the checkout's fingerprints with a release's manifest.json.
        Exits 1 when any skill differs.
    skill-release-manifest.py bumps ROOT MANIFEST_JSON
        For a pull request: warn (GitHub annotation, exit 0) about every skill
        whose metadata.version is out of step with the latest release: N.0.0
        tracks claude.ai's upload counter vN, so a skill changed since that
        release must be one major above it, an unchanged one equal. Never
        fails CI.

Standard library only: the release runner has no PyYAML, so the version is
read line-based from the frontmatter.
"""
import hashlib
import json
import os
import re
import sys

NOT_ROOT_SKILLS = {
    "grok-skills", "android-skills", "orca-skills", "neo-skills", "perplexity-skills",
    "Excluded", "construct-cli", "LICENSES", ".git", ".github", ".githooks",
    ".claude", "dist", "tools", "result",
}

# `construct skill build` copies the palette into these skills for every
# non-source target (construct-cli/src/bundle/palette.rs), so a palette change
# changes their bundles and must change their fingerprint.
PALETTE = "steelbore-color-palette/assets/steelbore.toml"
PALETTE_VENDORED = {"spacecraft-brand-guidelines", "spacecraft-accessibility-support"}

# Upload targets, in the order the checklist shows them. single-file has no
# skill loader to upload to, so it never appears.
PLATFORMS = [
    ("claude", "claude.ai"),
    ("chatgpt", "ChatGPT"),
    ("gemini", "Gemini"),
    ("grok", "Grok"),
    ("minimax", "MiniMax (My skills only; never Publish)"),
    ("perplexity", "Perplexity"),
]

# A step owed after uploading a skill to one platform, appended to its todo
# item so it is done in the same pass. Keyed by (target, skill).
AFTER_UPLOAD = {
    ("grok", "spacecraft-markdown-document"): (
        "then disable it (its page → More options → Disable): Grok's own "
        "gfm-markdown handles Markdown there; tick only once its menu offers Enable"
    ),
}

# Skills deliberately kept off one platform, so the todo never asks for them
# there. Their bundles are still built and released for every target. Grok
# caps a user at 50 skills; Gemini's upload scan refuses the two named here.
NOT_ON_PLATFORM = {
    "gemini": {
        "ohmygo",
        "spacecraft-ocamel-guidelines",
    },
    "grok": {
        "spacecraft-carbon-guidelines",
        "spacecraft-erlang-guidelines",
        "spacecraft-flutterdart-guidelines",
        "spacecraft-java-guidelines",
        "spacecraft-lua-guidelines",
        "spacecraft-ocamel-guidelines",
        "spacecraft-swift-guidelines",
    },
}

MARKER = "<!-- construct-upload-todo"


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    return h.hexdigest()


def skill_dirs(root):
    """Map skill name to its source directory: root skills, then Grok-native."""
    out = {}
    for entry in sorted(os.listdir(root)):
        path = os.path.join(root, entry)
        if entry in NOT_ROOT_SKILLS or not os.path.isdir(path):
            continue
        if os.path.isfile(os.path.join(path, "SKILL.md")):
            out[entry] = path
    grok = os.path.join(root, "grok-skills")
    if os.path.isdir(grok):
        for entry in sorted(os.listdir(grok)):
            path = os.path.join(grok, entry)
            if os.path.isdir(path) and os.path.isfile(os.path.join(path, "SKILL.md")):
                out.setdefault(entry, path)
    return out


def shipped_files(root, name, path):
    """(relative path, absolute path) for every file the bundles carry."""
    files = []
    for entry in sorted(os.listdir(path)):
        full = os.path.join(path, entry)
        if os.path.isfile(full) and (
            entry == "SKILL.md" or entry == "CREDITS.md"
            or entry == "LICENSE" or entry.startswith("LICENSE.")
        ):
            files.append((entry, full))
    for sub in ("references", "assets"):
        base = os.path.join(path, sub)
        for dirpath, dirnames, filenames in os.walk(base):
            dirnames.sort()
            for fn in sorted(filenames):
                full = os.path.join(dirpath, fn)
                files.append((os.path.relpath(full, path).replace(os.sep, "/"), full))
    if name in PALETTE_VENDORED:
        palette = os.path.join(root, PALETTE)
        if os.path.isfile(palette) and not any(r == "assets/steelbore.toml" for r, _ in files):
            files.append(("assets/steelbore.toml", palette))
    return sorted(files)


def fingerprint(root, name, path):
    h = hashlib.sha256()
    for rel, full in shipped_files(root, name, path):
        h.update(f"{rel}\0{sha256_file(full)}\n".encode())
    return "sha256:" + h.hexdigest()


def frontmatter_version(path):
    """metadata.version from SKILL.md, or None. Line-based, quotes stripped."""
    try:
        lines = open(os.path.join(path, "SKILL.md"), encoding="utf-8").read().splitlines()
    except OSError:
        return None
    if not lines or lines[0].strip() != "---":
        return None
    in_meta = False
    for line in lines[1:]:
        if line.strip() == "---":
            break
        if line and not line[0].isspace():
            in_meta = line.startswith("metadata:")
            continue
        if in_meta and line.strip().startswith("version:"):
            return line.split(":", 1)[1].strip().strip("'\"") or None
    return None


STANDARD_SKILL = "spacecraft-steelbore-standard/SKILL.md"
_STD_CACHE = {}


def _git(root, *args):
    import subprocess
    r = subprocess.run(["git", "-C", root, *args], capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None


def standard_at(root, commit):
    """Major.minor of the Standard at COMMIT, from the 'Standard vX.Y' the
    Standard skill's description has always carried. Never metadata.version:
    that tracks claude.ai's upload counter, not the Standard."""
    if commit in _STD_CACHE:
        return _STD_CACHE[commit]
    text = _git(root, "show", f"{commit}:{STANDARD_SKILL}")
    ver = None
    if text:
        lines = text.splitlines()
        fm = []
        if lines and lines[0].strip() == "---":
            for line in lines[1:]:
                if line.strip() == "---":
                    break
                fm.append(line)
        m = re.search(r"Standard v(\d+\.\d+)", "\n".join(fm))
        ver = m.group(1) if m else None
    _STD_CACHE[commit] = ver
    return ver


def standard_version(root, name, path):
    rels = [os.path.relpath(full, root).replace(os.sep, "/")
            for _, full in shipped_files(root, name, path)]
    if not rels or _git(root, "rev-parse", "--is-shallow-repository") != "false\n":
        return None
    commit = (_git(root, "log", "-1", "--format=%H", "--", *rels) or "").strip()
    return standard_at(root, commit) if commit else None


def bundle_files(build_json):
    """{target: {skill: path}} for the file a person uploads (.zip, else .md)."""
    data = json.load(open(build_json, encoding="utf-8"))["data"]
    out = {}
    for b in data["bundles"]:
        path = b["path"]
        if not (path.endswith(".zip") or path.endswith(".md")):
            continue
        out.setdefault(b["target"], {})[b["skill"]] = path
    return out


def cmd_skills(root, build_json):
    dirs = skill_dirs(root)
    bundles = bundle_files(build_json)
    out = {}
    built = sorted({s for per in bundles.values() for s in per})
    for name in built:
        entry = {"version": None, "fingerprint": None, "standard_version": None, "bundles": {}}
        if name in dirs:
            entry["version"] = frontmatter_version(dirs[name])
            entry["fingerprint"] = fingerprint(root, name, dirs[name])
            entry["standard_version"] = standard_version(root, name, dirs[name])
        for target in sorted(bundles):
            if name in bundles[target]:
                entry["bundles"][target] = "sha256:" + sha256_file(bundles[target][name])
        out[name] = entry
    json.dump(out, sys.stdout, indent=2, sort_keys=True)
    print()
    return 0


def short(fp):
    return fp.split(":", 1)[1][:12] if fp else "-"


def cmd_todo(root, build_json, previous_dir, tag, prev_tag, out_md):
    dirs = skill_dirs(root)
    bundles = bundle_files(build_json)
    have_previous = os.path.isdir(previous_dir) and any(
        n.startswith("construct-bundles-") for n in os.listdir(previous_dir)
    )
    sections, total = [], 0
    for target, label in PLATFORMS:
        current = bundles.get(target, {})
        prev_root = os.path.join(previous_dir, f"construct-bundles-{target}")
        prev = {}
        if os.path.isdir(prev_root):
            for fn in os.listdir(prev_root):
                stem, ext = os.path.splitext(fn)
                if ext in (".zip", ".md"):
                    prev[stem] = os.path.join(prev_root, fn)
        skipped = NOT_ON_PLATFORM.get(target, set())
        items = []
        for name in sorted(set(current) - skipped):
            old = prev.get(name)
            if old and sha256_file(old) == sha256_file(current[name]):
                continue
            path = dirs.get(name)
            ver = frontmatter_version(path) if path else None
            fp = fingerprint(root, name, path) if path else None
            std = standard_version(root, name, path) if path else None
            why = "changed" if old else ("new" if have_previous else "upload")
            note = AFTER_UPLOAD.get((target, name))
            items.append(
                f"- [ ] {name} · {why} · v{ver or '-'} · Standard {std or '-'} · `{short(fp)}`"
                + (f" · **{note}**" if note else "")
            )
        for name in sorted(set(prev) - set(current) - skipped) if have_previous else []:
            items.append(f"- [ ] {name} · removed: delete it from this platform")
        if items:
            total += len(items)
            sections.append(f"### {label}\n\n" + "\n".join(items))
    if not total:
        print("no uploads needed")
        return 0
    against = f"`{prev_tag}`" if prev_tag and have_previous else "no earlier release (every skill listed)"
    # release.yml carries unticked items over from older issues without this
    # file, so the body names what it must not carry.
    not_on = {label: sorted(NOT_ON_PLATFORM[target])
              for target, label in PLATFORMS if target in NOT_ON_PLATFORM}
    body = (
        f"{MARKER} tag={tag} -->\n"
        f"<!-- construct-not-on-platform {json.dumps(not_on)} -->\n"
        f"Skill uploads for release `{tag}`, compared with {against}. "
        "Each item is one skill bundle on one platform whose bytes differ from "
        "the earlier release.\n\n"
        "Tick an item only after that upload is verified on the platform. "
        "The version and the 12-character fingerprint prefix match "
        "`manifest.json`; `python3 .github/skill-release-manifest.py check . "
        "manifest.json` compares a checkout against it.\n\n"
        + "\n\n".join(sections) + "\n"
    )
    with open(out_md, "w", encoding="utf-8") as f:
        f.write(body)
    print(f"{total} uploads listed in {out_md}")
    return 0


def cmd_check(root, manifest_json):
    skills = json.load(open(manifest_json, encoding="utf-8")).get("skills")
    if not skills:
        print("manifest.json has no per-skill fingerprints (released before they were recorded)",
              file=sys.stderr)
        return 2
    dirs = skill_dirs(root)
    differ = 0
    for name in sorted(set(skills) | set(dirs)):
        rel = skills.get(name)
        if name not in dirs:
            print(f"only in release: {name}")
            differ += 1
            continue
        if rel is None:
            print(f"only in checkout: {name}")
            differ += 1
            continue
        fp = fingerprint(root, name, dirs[name])
        if fp != rel.get("fingerprint"):
            print(f"differs: {name} (checkout v{frontmatter_version(dirs[name]) or '-'} "
                  f"{short(fp)}, release v{rel.get('version') or '-'} {short(rel.get('fingerprint'))})")
            differ += 1
    print(f"{len(dirs) - differ if differ <= len(dirs) else 0} match, {differ} differ")
    return 1 if differ else 0


def _major(v):
    m = re.match(r"(\d+)\.(\d+)\.(\d+)$", v or "")
    if not m:
        return None, False
    return int(m.group(1)), (m.group(2) == "0" and m.group(3) == "0")


def cmd_bumps(root, manifest_json):
    """metadata.version N.0.0 tracks claude.ai's own upload counter vN.

    claude.ai adds one version per upload, and a release produces one upload
    per changed skill, so a skill moves exactly one major per release in
    which it changed, however many pull requests touched it. Compared with
    the latest release's manifest.json: a skill whose fingerprint differs
    must be at released major + 1, an unchanged one at its released
    version. Advisory: warnings, exit 0.
    """
    try:
        released = json.load(open(manifest_json, encoding="utf-8")).get("skills") or {}
    except (OSError, ValueError) as e:
        print(f"::warning::cannot read release manifest {manifest_json}: {e}")
        return 0
    warned = 0
    for name, path in skill_dirs(root).items():
        rel_skill = os.path.relpath(os.path.join(path, "SKILL.md"), root).replace(os.sep, "/")
        cur = frontmatter_version(path)
        rel = released.get(name)
        if rel is None or cur is None and rel.get("version") is None:
            continue  # new skill, or one that carries no version (Grok-native)
        cur_major, cur_clean = _major(cur)
        rel_major, rel_clean = _major(rel.get("version"))
        if not rel_clean:
            rel_major = None  # released before versions tracked claude.ai (2.22.0)
        changed = fingerprint(root, name, path) != rel.get("fingerprint")
        want = (rel_major + 1) if changed and rel_major is not None else rel_major
        problem = None
        if cur_major is None:
            problem = f"metadata.version {cur!r} is not N.0.0"
        elif not cur_clean:
            problem = f"metadata.version {cur} should be {cur_major}.0.0: only the major tracks claude.ai"
        elif want is not None and cur_major != want:
            problem = (f"metadata.version is {cur}, expected {want}.0.0: "
                       + ("it changed since the last release, which uploads it once (claude.ai "
                          f"v{want})" if changed else "it has not changed since the last release")
                       + "; bump at most one major per release")
        if problem:
            print(f"::warning file={rel_skill}::{name}: {problem}")
            warned += 1
    print(f"{warned} skill version(s) out of step with claude.ai's upload counter")
    return 0


def main(argv):
    if len(argv) >= 3 and argv[0] == "skills":
        return cmd_skills(argv[1], argv[2])
    if len(argv) == 7 and argv[0] == "todo":
        return cmd_todo(*argv[1:])
    if len(argv) == 3 and argv[0] == "bumps":
        return cmd_bumps(argv[1], argv[2])
    if len(argv) == 3 and argv[0] == "check":
        return cmd_check(argv[1], argv[2])
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
