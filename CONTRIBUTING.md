# Contributing to Construct

Construct is the **skill catalogue** for the Spacecraft Software ecosystem — a
collection of agent skills (markdown plus a few templates/JSON) loaded by Claude
Code, Gemini CLI, Codex, and Grok. There is no build system, runtime, or test
suite: every artifact is content, and "shipping" is rebuilding the bundle.

This document is the **version-controlled workflow** for changing a skill. It is
the contributor-facing companion to the terse [`AGENTS.md`](AGENTS.md) digest.
(There is no `CLAUDE.md`: Standard §5.7 makes `AGENTS.md` the only agent
context file, and Claude Code reads it directly.)

For project stance and general etiquette, see the umbrella
[CONTRIBUTING](https://github.com/Spacecraft-Software) guidance — Spacecraft
Software is a personal hobby project; external input is welcome but discretionary.

## The one rule that matters: bundles are the install surface

Each skill ships as two bundles at the repo root: `<name>.zip` and `<name>.skill`.
Consumers install from these. **A bundle that lags its `SKILL.md` / `references/`
ships broken content to every consumer.** So the contract is mechanical: after
*any* edit inside a `<skill-name>/` directory, rebuild both bundles **in the same
commit** as the source change.

## Skill layout

```
<skill-name>/
├── SKILL.md              # frontmatter (name, description, …) + body
├── LICENSE               # REQUIRED (§5.6): verbatim text, byte-identical to the
│                         #   matching LICENSES/ file, regular file, no extension
│                         #   (§4.3). Multi-licensed skills carry LICENSE.<TAG>.
├── CREDITS.md            # required when the skill builds on third-party work
│                         #   (Standard §15.3)
├── references/           # optional; loaded on demand by the agent
└── assets/               # optional
```

Skill IDs (directory name and frontmatter `name`) are **functional identifiers**,
not codenames (Standard §2.2 reserves codenames for projects, not skill IDs).

## Bundling (`.zip` and `.skill`)

Bundles contain only `SKILL.md`, the license file(s), `CREDITS.md`, and `references/` (plus
`assets/` where present) — never tooling, generator scripts, or raw upstream
sources (those live in `Excluded/`, which is gitignored).

```sh
rm -f <name>.zip <name>.skill
zip -qr  <name>.zip   <name>/SKILL.md <name>/LICENSE <name>/CREDITS.md <name>/references
zip -qrD <name>.skill <name>/SKILL.md <name>/LICENSE <name>/CREDITS.md <name>/references
```

`SKILL.md` and the license file are always present (§5.6);
`microsoft-rust-guidelines` passes `<name>/LICENSE.GPL <name>/LICENSE.MIT`
instead of `<name>/LICENSE`. Include each other argument only when it exists —
run `ls <name>/` first when unsure. Add `<name>/assets` to both lines if the skill has
one. The `.skill` bundle uses `-D` to drop directory entries; the `.zip` keeps
them. The two are built from the **same args in the same commit**, so they never
diverge. Verify with `unzip -l <name>.zip` before committing.

## Workflow: every skill-directory change

1. **Rebuild both bundles** for the changed skill (commands above). If multiple
   skills changed in one turn, rebuild **all** of their bundles.
2. **Stage explicitly by name** — the skill files **and** both bundles together:
   ```sh
   git add <name>/SKILL.md <name>.zip <name>.skill
   ```
   **Never `git add -A` / `git add .`** — other root `.skill` files may carry
   unrelated uncommitted changes that must not be swept into your commit.
3. **Commit in UTC.** The Steelbore Standard §14.2 forbids offset notation
   (`+0300`); only `Z` / `+0000` is permitted:
   ```sh
   TZ=UTC GIT_COMMITTER_DATE="$(TZ=UTC date)" \
     git commit --date "$(TZ=UTC date)" -m "..."
   ```
4. **Sign every commit (mandatory).** Commits to a Spacecraft Software remote must
   be cryptographically signed and show "Verified" on GitHub (Standard §6.3).
   Ed25519 SSH signing is the default (`commit.gpgsign=true`, `gpg.format=ssh`,
   with the signing key registered as a **Signing** key on GitHub — auth-only keys
   do not validate signatures). Assistant-driven commits add a
   `Co-Authored-By: …` trailer; human commits do not.
5. **Branch + PR — never push to `main`.** Every change, including a one-line
   version bump, goes through a feature branch → pull request → squash-merge →
   delete branch. This is a **two-repo rule**: `/spacecraft-software/standard/`
   states it for the Standard *and* Construct, and it binds human and
   assistant-driven changes alike. There is no auto-push exemption for
   skill-directory edits.
   ```sh
   git switch -c <short-topic-branch>
   # …steps 1–4 above…
   git push -u https://github.com/Spacecraft-Software/Construct.git <branch>
   gh pr create --repo Spacecraft-Software/Construct --base main --head <branch> \
     --title "…" --body "…"
   ```
   Push over HTTPS, never SSH — Standard §6.4 (v2.13) requires it for every
   push to GitHub. Pass the HTTPS URL as above, or rewrite both SSH forms:
   `git config --global --add url.https://github.com/.pushInsteadOf git@github.com:`
   and the same with `ssh://git@github.com/`, so a push to an SSH-configured
   `origin` is rewritten (an explicit `pushurl` bypasses the rewrite and must
   itself be HTTPS). The HTTPS push still
   carries the locally-made signed commit, so GitHub's "Verified" status is
   preserved.

   Contributing agents stop at opening the PR — **merging is the maintainer's
   call**, and an agent never merges its own PR.

   > `construct skill ship` automates steps 1–5: it enforces bundle-drift and
   > the §5.6 description gate (the cap, and strict-YAML frontmatter — see
   > *Editing rules*), switches to a feature branch (generated from the
   > shipped skills, or `--branch`), stages by explicit name, makes the signed
   > UTC commit, pushes the branch, and opens the PR with `gh`. It never pushes
   > to the default branch and never merges. `--dry-run` reports the full plan,
   > branch included, without changing anything.
   >
   > Because nothing lands on the default branch, `ship` does not sync — run
   > `construct skill sync` after the PR merges.

Never let `git status` show a skill-dir change without its matching bundle change.

## Detecting already-committed drift

A clean working tree does **not** prove the bundles are current: a past commit can
bump `SKILL.md` while forgetting the bundle, leaving a committed `.zip`/`.skill`
that silently lags its source. `git status` can't see it. Before trusting the
install surface, sweep:

```sh
for d in */; do n="${d%/}"; [ -f "$n/SKILL.md" ] || continue
  case "$n" in grok-skills|android-skills|perplexity-skills|Excluded|construct-cli) continue;; esac
  inzip="$(unzip -Z1 "$n.zip" 2>/dev/null | grep -v '/$')"
  # (a) content drift: every file inside the bundle must match the working tree
  printf '%s\n' "$inzip" | while read -r f; do [ -n "$f" ] || continue
    unzip -p "$n.zip" "$f" 2>/dev/null | diff -q - "$f" >/dev/null \
      || echo "DRIFT (content): $n.zip :: $f"
  done
  # (b) missing from bundle: every shippable file on disk must be in the bundle
  find "$n" -type f \( -name SKILL.md -o -name 'LICENSE*' -o -name CREDITS.md \
      -o -path "$n/references/*" -o -path "$n/assets/*" \) 2>/dev/null | while read -r f; do
    printf '%s\n' "$inzip" | grep -qxF "$f" \
      || echo "DRIFT (missing): $n.zip lacks $f"
  done
done
```

Any `DRIFT:` line means rebuild that skill's bundles and commit. The sweep checks
`.zip` as the canonical surface; `.skill` is built in lockstep, so a drifted `.zip`
implies a drifted `.skill`.

## Grok skills (`grok-skills/`)

Grok uses a **flat** bundle format — `SKILL.md` and any `assets/` / `references/`
live at the **root** of the `.zip`, not inside a `<skill-name>/` directory. Build
from inside the skill directory so the paths land at the zip root:

```sh
cd grok-skills/<name>
rm -f ../<name>.zip ../<name>.skill
zip -qr  ../<name>.zip   SKILL.md [assets] [references]
zip -qrD ../<name>.skill SKILL.md [assets] [references]
```

Verify the zip top level is `SKILL.md` (not `<name>/SKILL.md`) before committing —
a nested layout breaks Grok's loader. The same staging/commit contract applies.
Grok bundles ship **inside** `grok-skills/`, and `grok-skills/README.md` must stay
in sync with the subdirectory listing.

## Perplexity bundle (`perplexity-skills/`)

Perplexity rejects an uploaded zip with more than **100 files**. Only
`spacecraft-cli-preference` (110 per-tool `references/` files) exceeds that.
[`perplexity-skills/`](perplexity-skills/) ships a **generated** consolidated
bundle for it: `construct skill build --target perplexity` merges the per-tool
files into 14 category files, driven by the map in
`perplexity-skills/categories.toml`, and emits a 20-entry zip in the same
nested layout Perplexity accepts. The canonical `spacecraft-cli-preference/`
stays the single source of truth and is unchanged.

**Regeneration contract.** After any edit to `spacecraft-cli-preference/SKILL.md`
or its `references/`, rebuild and commit the regenerated zip in the **same
commit** — the Perplexity analogue of the "bundles are the install surface"
rule:

```sh
construct skill build --target perplexity spacecraft-cli-preference
cp dist/perplexity/spacecraft-cli-preference.zip perplexity-skills/
```

The committed zip is the Perplexity target's output verbatim: frontmatter is
spec-clean (`maintainer` / `website` under `metadata:`) and the bundle carries
`LICENSE` (§5.6). The build self-checks every rewritten anchor. The former
`perplexity-skills/build.py` generator is retired.

Never hand-edit the category files or the zipped `SKILL.md` — edit the canonical
skill and rebuild. When a tool is added to or removed from the canonical skill,
update its entry in `perplexity-skills/categories.toml` — the map is data, not
code; the build asserts it covers exactly the canonical tool set and fails
loudly otherwise. `perplexity-skills/` is excluded from the flake skill
auto-detection and from the drift sweep above (the consolidated zip
intentionally differs from any on-disk tree).

## Distribution targets (`construct skill build`)

`construct skill build [SKILL...] [--target claude,chatgpt,grok,perplexity,gemini,single-file,minimax]`
writes per-platform release bundles under `dist/<target>/` (gitignored; never
commit it). Zips are deterministic — fixed mtimes, sorted entries — so CI
release artifacts reproduce byte for byte. The source `SKILL.md` is never
edited; frontmatter is rewritten per target.

| Target | Platform / purpose |
|--------|--------------------|
| `claude` | Claude Code (local and web), claude.ai, Gemini CLI, Codex. Nested `<name>/` layout; `maintainer` / `website` under `metadata:`; keeps `user-invocable` and `disable-model-invocation`. |
| `chatgpt` | ChatGPT web. The `claude` layout without `user-invocable` or `disable-model-invocation`; refused over ChatGPT's published limits (25 MB per file, 50 MB per archive, 500 files). |
| `grok` | Grok. Flat zips for every root skill plus `grok-skills/*`; frontmatter `name` + `description` only. |
| `perplexity` | Perplexity. Claude layout without `user-invocable` or `disable-model-invocation`; skills over 100 files consolidated from `categories.toml`. |
| `gemini` | The Gemini app. Flat `<name>.zip` only, files only, root skills only; frontmatter `name` + `description` only. Only `.csv`/`.py`/`.txt`/`.md` members are accepted, so any other file gets `.txt` appended (`LICENSE` → `LICENSE.txt`, `assets/steelbore.toml` → `assets/steelbore.toml.txt`) and links to it inside the skill are rewritten. Consolidated like `perplexity`; refused over 100 files or for a non-kebab-case `name`. |
| `minimax` | MiniMax Agent (web), Create → Upload a skill. Byte-identical to `chatgpt` (verified accepted 2026-10-06); refused when a second `SKILL.md` sits anywhere in the tree. Save to My skills only — **Publish skill** is a public listing, gated by Standard §6.4. |
| `single-file` | Platforms with no skill loader: one self-contained `<name>.md` with references inlined and links rewritten to in-document anchors. The document carries its license text (§5.6): every `LICENSE` / `LICENSE.<TAG>` is appended verbatim under a closing `## License` section, and links to those files anchor there. Outside fenced blocks, a sibling-skill link becomes plain text naming the skill and any other link that leaves the skill (upstream paths) keeps its text and loses the link. |

Every target vendors the palette into `spacecraft-brand-guidelines` and
`spacecraft-accessibility-support` (verified byte-identical; `gemini` ships it
as `assets/steelbore.toml.txt`), and the build
refuses any skill that fails the §5.6 description cap or the 500-character
`compatibility` cap. It never touches the committed root or `grok-skills/`
bundles.

Claude Code **cloud sessions** load only a repository's committed
`.claude/skills/`. `construct skill vendor <skill>... [--into <repo>]
[--dry-run]` writes the `claude` target's tree there; it never runs git in that
repository — commit the paths it prints. It replaces only directories it created (marked by
`.construct-vendor.toml`) unless `--force`.

### Releases

You do not cut releases by hand. After CI passes on a push to `main`,
`.github/workflows/release.yml` builds every target (twice, failing on any
difference), packages one `construct-bundles-<target>.zip` per target plus
`SHA256SUMS` and `manifest.json`, and publishes them as a GitHub release tagged
`bundles-YYYY-MM-DD-<sha7>` — dated by the commit, so the tag names the
content. The tag is created by Actions on the signed squash commit already on
`main`; nothing is committed or pushed. Each archive carries a build-provenance
attestation; verify it with `--signer-workflow
Spacecraft-Software/Construct/.github/workflows/release.yml --source-ref
refs/heads/main` as the release notes show (`--repo` alone accepts any workflow
on any branch).
If a release is missing, backfill it with
`gh workflow run release.yml --ref main -f ref=<full-40-char-sha>`; the commit
must be on `main`. A re-run never replaces a published asset: it uploads only
what is missing and fails if any existing asset differs from the rebuild.

## Editing rules

- **`SKILL.md` frontmatter `description` — hard cap 1000 characters.** The loader's
  absolute limit is 1024 (it rejects anything longer), but this repo caps the
  *rendered* description at **1000** — a description MUST NOT exceed 1000 chars.
  YAML folded scalars (`description: >`) join lines with spaces and add a trailing
  newline, so the **rendered** length is what counts. Re-check after any
  description edit:
  ```sh
  python3 - "$skill/SKILL.md" <<'PY'
  import sys
  L=open(sys.argv[1]).read().splitlines(); i=L.index('---',1); fm=L[1:i]
  j=[k for k,l in enumerate(fm) if l.startswith('description:')][0]
  body=[fm[k].strip() for k in range(j+1,len(fm)) if fm[k].startswith(' ') or not fm[k].strip()]
  out=[]; buf=[]
  for b in body:
    (out.append(' '.join(buf)),buf.clear()) if b=='' else buf.append(b)
  if buf: out.append(' '.join(buf))
  print(len('\n'.join(out))+1)
  PY
  ```
  The cap is **normative** (Standard §5.6) and enforced in three places, so the
  snippet above is only for a quick manual count:
  - **CI** — the `SKILL.md description cap` step runs the checker over every
    `SKILL.md` in the tree on each PR and push to `main`. This is the gate.
  - **`construct skill ship`** — refuses to stage, commit, or open a PR for a skill whose
    description is over the cap, before any bundle is shipped (exit 5,
    `CONFLICT`, with an `oversized_skills` list naming each offender).
  - **The [pre-commit hook](#pre-commit-hook)** — the fast local signal. It is
    opt-in per clone, so it is explicitly *not* the gate; §5.6 requires the two
    above precisely because a hook can be skipped.
- **No tag-like text in a `description`.** claude.ai refuses any description
  holding something shaped like an XML tag, quoted or not (`"<family> only"`
  was rejected on 2026-12-18). Write `"Claude only"` instead.
  `.githooks/check-description-length.py` fails on it, in CI and pre-commit.
- **Bump `metadata.version` once per release a skill changes in.** Each
  root skill carries `metadata.version` (`N.0.0`, matching claude.ai's own
  upload counter `vN`) and `metadata.short-description` (one line, at most
  120 characters, shown by Muse Code). Bump the major by one in the first
  change to a skill after a release, and not again until the next release;
  CI warns when a version is out of step with the latest release. Each release records every skill's version, source fingerprint, the
  Standard version it was last revised under (derived from git history, so
  never pin one in the skill) and bundle hashes in `manifest.json`, and opens a `skill-upload` issue listing
  the uploads each web platform needs.
- **`SKILL.md` frontmatter must be YAML a strict parser accepts — write the
  description as a block scalar.** A plain scalar stops being a string the
  moment it contains `: ` (`… the house look: slide decks …`): to a YAML parser
  that is the start of a nested mapping, and the whole frontmatter is rejected
  with "mapping values are not allowed in this context". Lenient readers repair
  it silently (the skill kept appearing in Claude Code with its description
  intact), strict ones do not — `construct skill find` listed the skill with
  no description, and `construct skill ship` exempted it from the cap because
  an unparseable description was "nothing to measure". The line-based
  checkers above cannot see it either, by design. `description: >-` (folded,
  no trailing newline) or `description: >` (one trailing newline, which counts
  toward the cap) carries any text, `: ` included, wrapped at 78 columns.
  Enforced in the same two places as the cap:
  - **CI** — `validate-configs.py` parses the frontmatter of every root and
    Grok `SKILL.md` with PyYAML (the same walk as `check-skill-frontmatter.py`;
    vendored trees are §4.2 upstream content and are not gated).
  - **`construct skill ship`** — refuses a skill whose frontmatter does not
    parse before anything is staged (exit 5, `CONFLICT`, with an
    `invalid_frontmatter` list carrying each parser diagnostic).
- **`microsoft-rust-guidelines` is intentionally `user-invocable: false`.** It is
  the mandatory auto-load Rust base — `spacecraft-steelbore-standard` mandates loading it
  before any Rust and `spacecraft-rust-guidelines` defers to it as "load first," so
  it fires automatically and is hidden from the `/` menu on purpose. Do **not**
  remove the field to "fix" a perceived load failure — that is by design.
- **`README.md` §2 catalogue is load-bearing.** Adding a skill directory means
  adding a matching **alphabetical** row to the table; removing one means deleting
  the row. The README catalogue and the directory list must always agree.
- **Dates are ISO 8601 UTC** wherever they appear (SKILL.md, references,
  changelogs) — `YYYY-MM-DD`, no AM/PM or local-time strings (Standard §14).
- **Licensing / REUSE.** Skills are software-class → `GPL-3.0-or-later` by default
  (Standard §4.1.1); third-party-derived skills preserve their upstream license
  (`microsoft-rust-guidelines` is MIT, `gnu-coding-standards` is GFDL-1.3-or-later).
  Coverage is via `REUSE.toml` (the `**` default plus per-skill overrides); ship
  license texts in `LICENSES/`. `reuse lint` must pass.
- **Don't import skill content into other docs.** The skills are the source of
  truth and load on demand; don't copy their bodies into README, AGENTS.md, or
  CONTRIBUTING.md.
- **`Excluded/`** is the holding pen for inputs that produce skill content but must
  not ship with it; never reference it from inside a `SKILL.md`. Session exports
  (`Chat*.txt`) are gitignored — never commit them.

## Pre-commit hook

A tracked hook catches an over-long description before it reaches a commit — the
fastest of the three enforcement points, though not the authoritative one (CI and
`construct skill ship` are; see the cap rule under [Editing rules](#editing-rules)).
Git does **not** honour tracked hooks automatically, so activate it **once per
clone**:

```sh
git config core.hooksPath .githooks
```

On every `git commit`, `.githooks/pre-commit` checks the **staged** `SKILL.md`
files (root and Grok) with `.githooks/check-description-length.py`, which
reproduces the folded-scalar rendering above and aborts the commit if any
rendered description exceeds **1000** characters. It validates the *staged blob*,
not the working tree, so a fixup you forgot to re-stage is still caught. The
only dependency is `python3`.

Run the same checker by hand over the whole catalogue any time — this is the
command CI runs, so it covers `android-skills/` and any future nesting too:

```sh
find . -name SKILL.md -not -path './.git/*' -print0 \
  | xargs -0 python3 .githooks/check-description-length.py
```

It exits non-zero and lists each offender (with how many chars over) when any
description is too long, and is silent for files with no frontmatter or no
`description` key.

## Nix flake

The repo is also a Nix flake. Skill auto-detection is by `SKILL.md` presence, so
**adding a new skill directory needs no flake edit**. `flake.lock` is tracked and
must be committed when it changes.

*— Built by Spacecraft Software —*
