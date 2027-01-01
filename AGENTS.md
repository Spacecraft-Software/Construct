# AGENTS.md — Construct skill catalog

The only agent context file (Standard §5.7). Every agent reads this file —
Claude, Codex, Gemini, Grok, Cursor, opencode. There is no `CLAUDE.md`;
Claude-Code-only notes sit in their own section at the end. The full, version-controlled procedure (bundling
commands, drift sweep, branch/PR flow) lives in
[`CONTRIBUTING.md`](CONTRIBUTING.md).

## What this repo is

A catalog of agent skills loaded by Claude Code, Gemini CLI, and Codex from
`~/.claude/skills/`, `~/.gemini/skills/`, `~/.codex/skills/`, plus Grok-specific
skills in [`grok-skills/`](grok-skills/) loaded from `~/.grok/skills/` and
vendored Android skills in [`android-skills/`](android-skills/). Skill content
is markdown plus a small number of templates/JSON — there is no build system,
runtime, or test suite for it; edits there are content edits, shipping is
rezipping. The one exception is [`construct-cli/`](construct-cli/), a real
Rust binary (see below) with its own build/test/lint surface.

The skill list is `README.md §2` and the directory listing (`ls -d spacecraft-* gnu-* microsoft-*`); this file keeps none.

The repo is also a Nix flake (`flake.nix` + `flake.lock`). The flake exposes
each detected skill as `packages.${system}.${skill-name}` (each Grok skill as
`packages.${system}.grok-${skill-name}`, each Android skill similarly
namespaced) and ships `homeManagerModules.default` that wires up the canonical
`~/.agents/skills/` location plus per-agent directories. **`flake.lock` is
tracked and must be committed.** Skill auto-detection is by `SKILL.md`
presence — adding a new skill directory is enough; no flake edit needed.
`grok-skills`, `android-skills`, `orca-skills`, `neo-skills`,
`perplexity-skills`, `Excluded`, `.claude`, `.git`, and
`construct-cli` are explicitly excluded from top-level skill auto-detection
(see `excludedDirs` in `flake.nix`).

The authoritative governance document for everything produced in this repo is
[`spacecraft-steelbore-standard/SKILL.md`](spacecraft-steelbore-standard/SKILL.md), which encodes
The Steelbore Standard — it carries the current version in its own masthead, so
none is repeated here to go stale. Load it before any non-trivial edit — its §16 checklist is the
audit gate. The skill is the upstream of the published `standard/` document;
changes flow skill → published standard, so this `SKILL.md` may lead it.

## Skill layout (per top-level directory)

```
<skill-name>/
├── SKILL.md           # frontmatter (name, description, license, maintainer, website) + body
├── LICENSE            # REQUIRED (Standard §5.6 license carriage). Verbatim license text, byte-identical to the matching `LICENSES/` file, a regular file, no extension (§4.3). Almost always GPL-3.0-or-later; `gnu-coding-standards` carries the GFDL-1.3-or-later text instead. Multi-licensed skills carry `LICENSE.<TAG>` in its place — `microsoft-rust-guidelines` ships `LICENSE.GPL` + `LICENSE.MIT`.
├── CREDITS.md         # required when the skill builds on third-party work (Standard §15.3); currently microsoft-rust-guidelines, gnu-coding-standards, gnu-free-software, spacecraft-cli-preference, spacecraft-rust-guidelines, spacecraft-ada-guidelines, spacecraft-simplified-english, spacecraft-steelbore-standard, spacecraft-tldr-summary, spacecraft-touch-friendly, spacecraft-tui-protocols, ohmyrust, ohmygo
├── references/        # optional; loaded on demand by the agent
└── assets/            # optional; currently spacecraft-agentic-cli, spacecraft-texinfo-document, steelbore-color-palette, ohmyrust, ohmygo
```

Skill IDs (directory and frontmatter `name`) are **functional identifiers**,
not codenames — Standard §2.2 reserves codenames for projects/modules/utilities/
releases, not for skill identifiers. The README catalog and the directory list
must stay in sync.

## Bundling (.zip and .skill)

Each skill ships as two bundles at the repo root: `<name>.zip` and
`<name>.skill`. They contain only `SKILL.md`, the license file(s), `CREDITS.md`,
and `references/` (plus `assets/` where present) — never tooling, generator
scripts, or raw upstream sources. Auxiliary inputs that don't belong in the
shipped skill live in `Excluded/` (e.g., `Rust-Guidelines.{md,txt}`,
`skill.ps1`).

Rebuild pattern (from `.claude/settings.local.json`):

```sh
rm -f <name>.zip <name>.skill
zip -qr  <name>.zip   <name>/SKILL.md <name>/LICENSE <name>/CREDITS.md <name>/references
zip -qrD <name>.skill <name>/SKILL.md <name>/LICENSE <name>/CREDITS.md <name>/references
```

**`LICENSE` is never optional** — Standard §5.6 makes the bundle the unit of
distribution, so every bundle ships the license text. The only variation is the
name: `microsoft-rust-guidelines` is dual-licensed and passes
`microsoft-rust-guidelines/LICENSE.GPL microsoft-rust-guidelines/LICENSE.MIT`
in place of a single `LICENSE`. Include the other arguments only when they
exist. `CREDITS.md` appears only where §15.3 triggers fire (currently
`microsoft-rust-guidelines`, `gnu-coding-standards`, `gnu-free-software`,
`spacecraft-cli-preference`, `spacecraft-rust-guidelines`,
`spacecraft-ada-guidelines`, `spacecraft-simplified-english`,
`spacecraft-steelbore-standard`, `spacecraft-tldr-summary`,
`spacecraft-touch-friendly`,
`spacecraft-tui-protocols`, `ohmyrust`,
`ohmygo`). `references/`
and `assets/` are optional. Run `ls <name>/` first whenever you're unsure.

The `.skill` bundle uses `-D` to drop directory entries; the `.zip` keeps them.
Verify with `unzip -l <name>.zip` before committing. After editing any file
inside a skill directory, **rebuild both bundles in the same commit** — a stale
bundle ships broken content to every agent that installs from the zip.

## Workflow: every skill-directory change

The bundles are the install surface. A bundle that lags its `SKILL.md` /
`references/` / `assets/` ships broken content to every consumer. The contract
is mechanical — apply it after **any** edit inside a `<skill-name>/` directory:

1. **Rebuild both bundles** for the changed skill:
   ```sh
   rm -f <name>.zip <name>.skill
   zip -qr  <name>.zip   <name>/SKILL.md <name>/LICENSE <name>/CREDITS.md <name>/references
   zip -qrD <name>.skill <name>/SKILL.md <name>/LICENSE <name>/CREDITS.md <name>/references
   ```
   Add `<name>/assets` to both lines if the skill has an `assets/` dir
   (currently `spacecraft-agentic-cli`, `spacecraft-texinfo-document`,
   `steelbore-color-palette`, `ohmyrust`, and `ohmygo`). Prefer `ls <name>/` over this list — omitting
   an `assets/` dir that exists is silent: the rebuild succeeds and the
   bundle simply ships without it. `SKILL.md` and the license file are always
   present; omit any other argument the skill doesn't have.
   `microsoft-rust-guidelines` is dual-licensed and passes
   `<name>/LICENSE.GPL <name>/LICENSE.MIT` instead of `<name>/LICENSE`.
   `CREDITS.md` exists only where §15.3 applies (`microsoft-rust-guidelines`,
   `gnu-coding-standards`, `gnu-free-software`, `spacecraft-cli-preference`,
   `spacecraft-rust-guidelines`, `spacecraft-ada-guidelines`,
   `spacecraft-simplified-english`, `spacecraft-steelbore-standard`,
   `spacecraft-tldr-summary`, `spacecraft-touch-friendly`,
   `spacecraft-tui-protocols`, `ohmyrust`, `ohmygo`).

   **Run `ls <name>/` and pass every file you see — do not rebuild from the
   lists above.** They are a map, not ground truth, and an omission here is
   silent in the worst way: the `zip` succeeds, the working tree still looks
   correct, and only the shipped bundle is missing a file. This list omitted
   `spacecraft-steelbore-standard` until 2026-09-14, and its bundles shipped
   without `CREDITS.md` for exactly that reason.
2. **Stage** the skill directory **and** both bundles in the same commit —
   never separately. Always stage by explicit name:
   ```sh
   git add <name>/SKILL.md <name>.zip <name>.skill
   ```
   Never use `git add -A` or `git add .` — other `.skill` files at the
   repo root carry pre-existing uncommitted changes from prior normalization
   passes and must not be swept into unrelated commits.
3. **Commit with UTC timestamps**:
   ```sh
   TZ=UTC GIT_COMMITTER_DATE="$(TZ=UTC date)" \
     git commit --date "$(TZ=UTC date)" -m "..."
   ```
   The Steelbore Standard §14.2 forbids offset notation (`+0300`, `+00:00`); only
   `Z` / `+0000` is permitted. Signing is on globally
   (`commit.gpgsign=true`, `gpg.format=ssh`, `user.signingkey=~/.ssh/id_ed25519.pub`)
   — no extra flag needed. Assistant-driven commits end with a
   `Co-Authored-By: Claude …` trailer; human commits do not.
4. **Branch + PR — never push to `main`.** Every change, including a one-line
   version bump, goes through a feature branch → pull request → squash-merge →
   delete branch. This matches `/spacecraft-software/standard/AGENTS.md`, which
   states the rule for **both** the Standard and Construct repos, and matches
   this repo's own recent history (#11, #21, #22 are all squash-merged PRs).
   ```sh
   git switch -c <short-topic-branch>
   # …rebuild bundles, stage by name, commit (steps 1–3)…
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

   There is **no auto-push pre-authorization.** A prior note in this file
   claimed skill-directory changes could be pushed straight to `main` without a
   prompt; that contradicted the Standard repo's cross-repo rule and is
   withdrawn. Opening the PR is where the assistant stops — **merging is the
   maintainer's call**, and the assistant never merges its own PR.

The assistant's responsibility ends at opening the PR. **Local agent install dirs
refresh only after Home Manager rebuilds** — see *Local agent fan-out* below.
That rebuild is a user-initiated action; the assistant must not run it.

If multiple skills changed in one turn, rebuild **all** of their bundles in the
same commit. Never let `git status` show a skill-dir change without its
matching bundle change.

**Detecting already-committed drift.** A clean working tree does *not* prove the
bundles are current: a past commit can bump `SKILL.md` while forgetting the
bundle, leaving a committed `.zip`/`.skill` that silently lags its source (this
has happened — `spacecraft-steelbore-standard` shipped v1.12 against a v1.18 `SKILL.md`).
`git status` can't see it. Before trusting the install surface, sweep:

```sh
for d in */; do n="${d%/}"; [ -f "$n/SKILL.md" ] || continue
  case "$n" in grok-skills|android-skills|Excluded|construct-cli) continue;; esac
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

Any `DRIFT:` line means rebuild that skill's bundles and commit. Then run
`python3 .github/check-neo-drift.py .` for the BrowserOS neo copies (see
*BrowserOS neo skills*); its `DRIFT (neo)` lines mean `--sync` and commit. The sweep now
walks the **whole** bundle: `(a)` content-diffs every file the `.zip` contains
(`SKILL.md`, `references/**`, `LICENSE`, `CREDITS.md`, `assets/**`) against the
working tree, and `(b)` flags any shippable file on disk that the bundle is
missing — so adding a `references/` file (e.g. `spacecraft-steelbore-standard`'s
`CHANGELOG.md`) without rebuilding is caught too. It checks `.zip` as the
canonical surface; `.skill` is built in lockstep from the same args in the same
commit, so a drifted `.zip` implies a drifted `.skill`.

`git log -1 --show-signature` may report "No signature" locally because
`~/.ssh/allowed_signers` isn't populated; this is a verifier-side gap, not a
signing failure. GitHub validates the SSH signature independently and shows
"Verified" if the public key is registered as a **Signing** key in GitHub
account settings (Authentication-only keys won't validate signatures).

## `construct-cli/` — the `construct` Rust binary

[`construct-cli/`](construct-cli/) is a separate, real Rust project (its own
`Cargo.toml`/`Cargo.lock`, `src/`, `tests/`, and per-directory context files) —
the Spacecraft Software Construct skills package manager, conforming to the
Dual-Mode Self-Documenting CLI Standard. It is excluded from the flake's skill
auto-detection (`excludedDirs`) but is itself buildable via `nix build
.#construct`. Standard commands:

```sh
cd construct-cli
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Currently implemented (`construct --help` / `construct describe` are the
authority): the imperative installer `construct skill add | list | delete |
update | find | use` (`delete` is the Standard verb; `remove` / `rm` stay as
aliases, and off a terminal it needs `--yes`) across the agent registry (`construct agent list`), from a
local path, git URL, or `owner/repo` source; `construct skill init`;
`construct skill sync` (runs `nix flake update construct` in a consumer flake,
default `/spacecraft-software/bravais`); `construct skill status` / `skill
reset` (the live skill tree against the flake pin); `construct skill ship`;
`construct skill build`; `construct skill vendor`; `construct describe`;
`construct schema` (plus `--format anthropic|openai|gemini|mcp` for LLM tool
definitions); `construct mcp` (every command as an MCP tool over stdio,
lazy schemas); and the `--format explore` TUI (also what a bare invocation on a
terminal opens).

`construct skill ship` implements the branch+PR workflow above end-to-end:
it enforces bundle-drift and the §5.6 description gate (the 1000-character
cap, and a frontmatter every strict YAML parser accepts — a plain-scalar
`description:` containing `: ` is a mapping, not a string, and is refused),
switches to a feature branch (generated from the shipped skills, or
`--branch`), stages by explicit name, makes the signed UTC commit, pushes the
branch over HTTPS (Standard §6.4 — both SSH forms of `origin` are rewritten
for the push, and an explicit SSH `pushurl` is refused, exit 2), and opens
the PR with `gh`. It **never** pushes to the default branch, and it never merges — that
stays the maintainer's call. `--dry-run` reports the whole plan, including the
branch it would use, without touching anything.

Because nothing lands on `main`, `ship` no longer runs `skill sync`; run
`construct skill sync` after the PR merges. `--no-sync` is retained as a hidden
no-op so existing invocations keep working.

`construct skill build [SKILL...] [--target claude,chatgpt,grok,perplexity,gemini,single-file,minimax]`
generates per-platform release bundles under `dist/<target>/` (gitignored —
release artifacts, never committed). It rewrites frontmatter per target (the
source `SKILL.md` stays as is), vendors the palette into the brand and
accessibility skills, consolidates any skill over Perplexity's 100-file limit
from `perplexity-skills/categories.toml` (for the `perplexity` and `gemini`
targets), and writes deterministic zips. It
refuses — writing nothing — on any §5.6 gate failure. It does **not** touch the
committed root `<name>.zip` / `<name>.skill` bundles, and ship's drift check is
unchanged.

`construct skill vendor <skill>... [--into <repo>] [--dry-run]` writes the
`claude` target's tree for the named skills into
`<repo>/.claude/skills/<name>/` — the only place Claude Code cloud sessions
load skills from. It never runs git in that repository (only a read-only
`git ls-files` on the source catalog, for file modes): it prints the
`git add` / `git commit` step for the user. It replaces only directories carrying its
`.construct-vendor.toml` marker (no timestamp, no source path), refuses
anything else unless `--force`, and never writes through a symlinked
`.claude/`, `.claude/skills/`, or skill directory, even with `--force`.
Long operations (`skill build`, clone/fetch in `skill add` / `skill update`,
`skill sync`, `skill ship`) draw progress on stderr in human TTY mode only —
never under `--json`, a pipe, an agent/CI env, `--quiet`, or `TERM=dumb`.
`--accessible` / `SPACECRAFT_A11Y=1` (flag wins) switches it to static,
append-only `Working: …` lines at most once per second (Standard §18).

Read `construct-cli/AGENTS.md` before working inside
this subdirectory — it governs that subtree, not this file.

Distribution targets (`construct skill build --target …`, the `dist/` layout per platform) and the release workflow (`.github/workflows/release.yml`, tags, assets, the `skill-upload` todo) are documented in [`construct-cli/AGENTS.md`](construct-cli/AGENTS.md) under *Distribution targets* and *Releases*.

## Palette CVD tooling (`tools/steelbore-cvd/`, `check-palette-cvd.py`)

Standard §11.1.1 (v2.18, extended to every conforming palette at v2.20 and
to the §11.3.11 light palettes at v2.21)
defines color-vision-deficiency (CVD) siblings —
`<base>-cvd` and `<base>-cvd-high-contrast` — whose values live in
`steelbore-color-palette/assets/steelbore.toml` (`[meta] cvd-set`, the
v2.19 CVD-native palettes in `[meta] cvd-native`,
`[resolution.cvd]`, the `[cvd]` gate parameters, and per-theme `extended` /
`ansi` tables). Two implementations of the same arithmetic check them:

- **`.github/check-palette-cvd.py`** is the CI gate. It re-derives every
  declared contrast ratio in the family, runs the Machado (2009) simulation
  over every `cvd-set` and `cvd-native` theme (CIEDE2000 floor, contrast before and after
  simulation), and fails if `steelbore-color-palette/assets/wezterm/` drifts
  from the TOML — one scheme per gated theme and, since v2.21, per any other
  theme with an `ansi` table (the light palettes). `--write-wezterm` regenerates those schemes; `--export`
  prints the flat input the Rust tool reads. Never hand-edit the WezTerm
  files.
- **`tools/steelbore-cvd/`** is a dependency-free Rust binary (GPL-3.0-or-later)
  for designing and searching values: `check`, `search`, `sim`, `matrix`,
  `wezterm`. It is not a skill and ships in no bundle. Feed it the export so no
  hex is retyped:
  ```sh
  python3 .github/check-palette-cvd.py . --export > /tmp/cvd.toml
  cargo run --release --manifest-path tools/steelbore-cvd/Cargo.toml -- check /tmp/cvd.toml
  ```
  Both must agree; after any palette change run both. `search <theme>
  <tok,tok..> --target 13` stops rewarding separation past the given ΔE and
  then minimizes the summed CIEDE2000 drift of the free tokens from their
  starting colors — use it to reach the gate with the least change to a
  palette's identity. Perceived-contrast failures are hard constraints in
  `search`, like WCAG contrast failures.

## Simplified English tooling (`tools/simple-english-lint/`)

`tools/simple-english-lint/` is a dependency-free Rust binary
(GPL-3.0-or-later) that checks Markdown against the
`spacecraft-simplified-english` skill. It is not a skill and ships in no bundle.

```sh
cargo run --release --manifest-path tools/simple-english-lint/Cargo.toml -- \
  --terms tools/simple-english-lint/construct-terms.toml FILE.md
```

- **It is advisory.** CI gates the tool's own format, clippy, and tests. Its
  findings on changed `SKILL.md` and `AGENTS.md` files go to the job log and
  never fail a pull request. Most existing skills have findings. Do not rewrite
  one only to clear them.
- **Terms** live in `construct-terms.toml`. The format is in
  `spacecraft-simplified-english/references/term-file.md`.
- **Never commit ASD-STE100 content.** The standard is copyrighted, and its
  terms (CC BY-NC-ND 4.0 on Zenodo) do not fit a GPL work. Keep a personal copy in
  `Excluded/`, which is gitignored. Do not put its text, examples, or
  dictionary entries in the skill, the tool, or a test.

## Vendored Android skills (`android-skills/`)

`android-skills/` is Google's official [android/skills](https://github.com/android/skills)
catalog, vendored **verbatim and unmodified** (Apache-2.0, third-party —
Standard §4.2 upstream-preservation). Never hand-edit content inside it;
upstream changes come in via re-vendoring, not local patches. It is flattened
one level from upstream (`<category>/<skill>/SKILL.md` → `<skill>/SKILL.md`)
to match how Construct's loader and flake discover skills, and its own
`README.md`/`CREDITS.md` track provenance and the flattening rule. It is
excluded from the root flake's `excludedDirs` and packaged separately.

## Vendored Orca skills (`orca-skills/`)

`orca-skills/` vendors three skills from [Orca](https://github.com/stablyai/orca)
— `computer-use`, `orca-cli`, `orchestration` — **verbatim and unmodified**
(MIT, third-party — Standard §4.2). Never hand-edit them; a new revision comes
in by re-copying upstream's `SKILL.md` and updating `CREDITS.md`. The generic
leaf names `computer-use` and `orchestration` are reserved: Orca's own CLI looks
its skills up by exact leaf name, so a future Spacecraft skill must not claim
either.

**They are OPT-IN in the flake (`spacecraft.construct.enableOrca`, default off),
and must stay off on any host that runs the Orca app.** Orca installs and
updates its own copies; a copy served from the Nix store makes its updater fail
in a way no amount of re-vendoring fixes:

- Orca's scanner (`observeSkillPackage`, in the app's `app.asar`) throws
  `skill-package-link` on any file with `nlink != 1`. Store optimization
  hardlinks identical files, so every store-served `SKILL.md` eventually has
  nlink > 1 — ours sat at 5–7. The throw is caught and reported as status
  `unrecognized`: the "The copy here doesn't match the official version" row in
  Settings → Update skills.
- Even past that check, store files are mode 444 and
  `classifyHomeSkillTopology` marks an unwritable path `read-only`, which the
  updater also skips.
- **Byte-identity does not help.** `computer-use` and `orchestration` were
  byte-for-byte the official revisions and were flagged just the same. Any note
  claiming a revision pin clears the warning is wrong.

On an Orca host the arrangement is: `enableOrca = false`, plus
`spacecraft.construct.perSkillLinks.enable = true` so `~/.agents/skills` is a
real directory with room for `orca skills install` (`npx skills add`) to own
`computer-use/`, `orca-cli/`, `orchestration/` as real, writable directories.
The module never replaces a real directory or a symlink it did not make, and
prunes only symlinks pointing into its own tree.

Turn `enableOrca` on only where nothing else provides these skills — no Orca
app, an air-gapped host, a container image. `packages.skills-with-orca` builds
that merged tree.

## BrowserOS neo skills (`neo-skills/`)

BrowserOS neo saves the skills it learns (`save_skill`) as `neo-<name>` —
for example `neo-construct-skill-upload`, which drives the web uploads in
*Releases* (in `construct-cli/AGENTS.md`). `neo-skills/` keeps a version-controlled copy of each. They are
our own work (GPL-3.0-or-later, a `LICENSE` in each, like a root skill), but
they are **local-only**:

- **Never released or uploaded.** `neo-skills` is in `excludedDirs` and in
  every gate's exclusion list, so `construct skill build`, the release
  manifest and the upload todo never see it; there are no root
  `<name>.zip` / `<name>.skill` bundles for them. They call neo's own MCP
  tools, so a web platform could not run them anyway. CI fails on a
  `neo-*` directory outside `neo-skills/`, or a non-`neo-*` one inside it.
- **Opt-in for local agents** (`spacecraft.construct.enableNeo`, default
  off; `packages.skills-with-neo` builds that tree). Keep it **off on a host
  where neo saved them**: neo itself writes writable copies into
  `~/.agents/skills` (read by Codex, Gemini CLI, Goose, Kimi, Grok,
  OpenCode) and into Claude Code's, Copilot's, Cursor's and OpenCode's own
  directories, and a read-only store copy at one of those paths would block
  it from re-saving. Turn it on for a host whose agents connect to BrowserOS
  neo but whose neo does not have the skills.
- **Drift — always checked.** neo is the writer; this tree follows it, and
  `neo-skills/SHA256SUMS` records the sha256 each copy was taken at. That is
  the same value neo keeps as `contentHash` in each live copy's
  `.browserclaw-managed.json`. `.github/check-neo-drift.py` compares all
  three: copy vs `SHA256SUMS` (a hand edit), and copy vs neo's live copies in
  `~/.agents/skills` and the agents' directories (neo revised a skill, saved
  a new one, or dropped one). It runs **on every commit** from the
  pre-commit hook, blocking on drift, in CI as `--repo-only` (CI has no neo),
  and in the drift sweep below. Run it before any skill or release work:
  ```sh
  python3 .github/check-neo-drift.py .          # report; exit 1 on drift
  python3 .github/check-neo-drift.py . --sync   # copy neo's current skills over
  ```
  `--sync` copies each changed or new skill's `SKILL.md` verbatim (never
  neo's marker), gives a new one a `LICENSE`, and re-hashes only the copies
  it just verified against neo: it never blesses an edit made in the repo and
  never deletes a skill neo dropped. Commit `neo-skills/` and `SHA256SUMS`
  together through a PR. Never edit a copy by hand: a change belongs in neo,
  through `save_skill`.

## Grok skills (`grok-skills/`)

Grok skills use a **flat** bundle layout (`SKILL.md` at the zip root, not under `<name>/`) and their bundles live inside `grok-skills/`. Read [`grok-skills/AGENTS.md`](grok-skills/AGENTS.md) before touching anything there; the same rebuild-both-bundles, stage-by-name rules apply.

## Perplexity bundle (`perplexity-skills/`)

Perplexity rejects an uploaded skill zip containing **more than 100 files**.
Every skill here is comfortably under that except `spacecraft-cli-preference`,
which ships 110 per-tool `references/` files so an agent can lazy-load exactly
the one tool it is about to run. Perplexity accepts the *layout*; it fails only
on the count.

`perplexity-skills/` therefore holds a **generated**, consolidated bundle for
that one skill — `construct skill build --target perplexity` merges the 110
per-tool files into 14 category files and rewrites `SKILL.md`'s links to
`references/<category>.md#<tool>`, driven by the map in
`perplexity-skills/categories.toml`.
It is excluded from the flake's skill auto-detection (`excludedDirs`) and is
not a skill directory: there is no `SKILL.md` at its top level.

**The contract that matters when editing:**

- **Never hand-edit** the category files or the zipped `SKILL.md`. They are
  build output. Edit the canonical `spacecraft-cli-preference/`.
- **Regenerate and commit `perplexity-skills/spacecraft-cli-preference.zip` in
  the same commit** as any change to `spacecraft-cli-preference/SKILL.md` or
  its `references/` — the same install-surface rule that governs the root
  bundles. This is easy to miss precisely because the file lives in a
  different directory from the skill that determines its contents:

  ```sh
  construct skill build --target perplexity spacecraft-cli-preference
  cp dist/perplexity/spacecraft-cli-preference.zip perplexity-skills/
  ```

  The build self-checks that every rewritten `#anchor` resolves to a real
  `## <tool>` heading, and asserts the map in
  `perplexity-skills/categories.toml` covers exactly the canonical tool set —
  so adding or removing a tool fails the build until the map is updated. The
  map is data, not code; `construct` is its only reader. The committed zip is
  the Perplexity target's output verbatim: spec-clean frontmatter
  (`maintainer` / `website` under `metadata:`) and a `LICENSE` (§5.6). The
  former `perplexity-skills/build.py` generator is retired.

Full rationale, the category table, and the regeneration rules live in
[`perplexity-skills/README.md`](perplexity-skills/README.md) and the
"Perplexity bundle" section of [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Local agent fan-out (Home Manager hosts)

Local fan-out is managed by **Home Manager**, not by the assistant. The
canonical tree is `~/.agents/skills`, which under `mutablePointer` chains
through a mutable pointer into the store, and which most agents (Codex, Gemini
CLI, Goose, Kimi, OpenCode, Kilo, Mimo, Cursor, Grok, Copilot, Orca) read
directly. An agent that only reads its own directory gets it populated per
`spacecraft.construct.agentPaths`, where each entry carries a `mode`:

```
~/.agents/skills                 → ~/.local/state/construct/current            # the hub
~/.local/state/construct/current → …/pinned → /nix/store/<hash>-construct-skills
~/.claude/skills/<skill>         → ~/.local/state/construct/current/<skill>    # mode = "per-skill": a REAL directory, one link per skill
~/.agent/skills                  → ~/.agents/skills                            # mode = "dir-symlink": the default, what a bare string means
~/.codex/skills                    (untouched)                                 # mode = "none": the agent reads the hub itself
```

With `perSkillLinks.enable = true` the hub takes the same shape as a
`per-skill` agent directory: `~/.agents/skills` is a **real directory** whose
entries are per-skill symlinks into `…/construct/current/<skill>`. Same
content, but names the module does not carry stay free for another installer
to own — which is what an Orca host needs (see *Vendored Orca skills* above).

`per-skill` exists because `dir-symlink` leaks: through a directory symlink,
an agent's private writes (Claude Code's `synced/`, Codex's `.system/`) land
inside the shared hub, where every other agent sees them. The per-skill
renderer is the hub's own — it never replaces a real entry or a symlink it did
not make (a Vercel relative link, a user's override), and prunes only links
into its own tree — so the agent's directory keeps whatever else lives there.
A regular file or a foreign symlink at the path itself skips that entry with a
stderr note; the activation carries on. `none` mirrors the Vercel `skills`
CLI's "universal" agents: nothing to render, and the only write is removing a
hub symlink an earlier generation of the module left behind. `dir-symlink`
stays the default for compatibility, never removes a real directory it finds
at the path, and re-points only a symlink it made itself. A trailing `/` on a
path is stripped; an absolute, empty or duplicated path fails evaluation.

The same renderer draws `~/.grok/skills` (links straight into the store — the
Grok tree has no mutable pointer). Every tree goes through that one function in
`flake.nix`, so what gets clobbered and what gets pruned cannot diverge.

Which paths Home Manager populates on this host is stated by `agentPaths` in
`bravais/users/mj/home.nix` (`spacecraft.construct`, with `mutablePointer`,
`perSkillLinks` and a mode per agent). Gemini CLI's scan path is Home
Manager's responsibility on this host as well — the assistant does not
provision it.

The Nix flake's `homeManagerModules.default` (in `flake.nix`) provides that
layout for new consumers: install once to `~/.agents/skills/`, then populate
only the directories of agents that cannot read it. Grok skills install
separately to `~/.grok/skills/` because of their different bundle layout.

**After a PR merges, Home Manager must be rebuilt** before per-harness paths
resolve to the new content. The maintainer runs the rebuild manually
(`home-manager switch …` or the equivalent flake command); the assistant
does **not** invoke it.

Verify after rebuild:

```sh
readlink -f ~/.claude/skills/spacecraft-steelbore-standard
# → /nix/store/<hash>-construct-skills/spacecraft-steelbore-standard
sha256sum ~/.claude/skills/spacecraft-steelbore-standard/SKILL.md \
          /spacecraft-software/construct/spacecraft-steelbore-standard/SKILL.md
```

The tree is a store copy, not a link back into the checkout, so the check is
byte-equality against the working tree rather than the resolved path. If the
two hashes differ (or the path still resolves into a stale
`/nix/store/<old-hash>-hm_*` from an earlier layout), Home Manager has not been
rebuilt against the current commit — agents read the previous generation's
content even though `origin/main` is ahead.

The assistant performs no `rsync`, no symlink setup, and no
`home-manager switch`. Its responsibility ends at opening the PR.

## Editing rules specific to this repo

- **`SKILL.md` frontmatter `description` — hard cap 1000 characters.** The skill
  loader's absolute limit is 1024 (`field 'description' in SKILL.md must be at
  most 1024 characters`), but this repo caps the *rendered* `description` at
  **1000** — a description MUST NOT exceed 1000 chars, period. The 24-char
  margin absorbs loader/encoding edge cases and the trailing newline YAML adds.
  YAML folded scalars (`description: >`) join lines with spaces, turn blank lines
  into newlines, and add one trailing newline — so the rendered length is what
  counts, not the raw line count. Re-check after any description edit; every
  skill is currently ≤1000; the checker below lists those within 40 of the cap.
  Folded-aware check before committing:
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
  The cap is normative (**Standard §5.6**) and enforced at three points, in
  descending authority:
  1. **CI** — the `SKILL.md description cap` step in `.github/workflows/ci.yml`
     runs `.githooks/check-description-length.py` over every `SKILL.md` found in
     the tree (`find`, so `grok-skills/` and `android-skills/` are covered). This
     is the gate; it cannot be skipped.
  2. **`construct skill ship`** — refuses to stage, commit, or open a PR for a skill whose
     rendered description exceeds 1000 (exit 5, `CONFLICT`, with an
     `oversized_skills` array naming each offender and its overage). This is the
     pre-pack gate §5.6 requires.
  3. **Pre-commit hook** — `.githooks/pre-commit` runs the same checker against
     the *staged* `SKILL.md` blobs (root + Grok, block *and* single-line forms).
     Tracked hooks aren't auto-honored; this host is already activated
     (`git config core.hooksPath .githooks`), a fresh clone needs that once.
     Convenience, not the gate.

  Run the checker over everything by hand exactly as CI does:
  ```sh
  find . -name SKILL.md -not -path './.git/*' -print0 \
    | xargs -0 python3 .githooks/check-description-length.py
  ```
- **No tag-like text in a `description`.** claude.ai refuses a skill whose
  description holds anything shaped like an XML tag (`SKILL.md description
  cannot contain XML tags`), quoted or not: `"<family> only"` kept
  `spacecraft-coding-orchestrator` off claude.ai until 2026-12-19, while every
  other platform accepted it. Write `"Claude only"`, not `"<family> only"`.
  `.githooks/check-description-length.py` fails on it (CI and pre-commit);
  `construct skill ship` / `build` do not check it yet.
- **`metadata.version` and `metadata.short-description` in every root
  skill.** `version` is `N.0.0`, where N is claude.ai's own upload counter
  for the skill (`vN` on its page; every skill was re-uploaded at v1 on
  2026-12-19). claude.ai adds one version per upload and a release uploads
  each changed skill once, so bump the **major by exactly one per release in
  which the skill changes** — not per pull request: a second PR before the
  next release leaves it alone. This assumes every release's upload issue
  is worked off before the next skill-changing release: two releases that
  change a skill before it is uploaded move its metadata two majors while
  the single carried-over upload moves claude.ai one. Finish the open
  `skill-upload` issue first, or bump only once across both. A
  construct-cli change can also alter bundle bytes with no source change;
  that re-upload moves claude.ai without a metadata bump, so bump the
  affected skills in the same release. The Standard's own version lives in the
  skill's description and in the manifest's `standard_version`, not here.
  The release fingerprint stays the primary identifier, so CI only warns
  (`Skill version bumps (advisory)`, checked against the latest release's
  `manifest.json`) when a version is out of step. `short-description` is a one-line summary
  of at most 120 characters, no tag-like text, which Muse Code shows in its
  skill list in place of the full description. Both are quoted strings
  (the build rejects a non-string `metadata` value) and stay nested under
  `metadata:`; the build carries them into the `claude`, `chatgpt`,
  `perplexity` and `minimax` bundles and drops them for `grok` and `gemini`.
- **`microsoft-rust-guidelines` is intentionally `user-invocable: false`.** It is
  the mandatory auto-load Rust base — `spacecraft-steelbore-standard` mandates loading it
  before any Rust, `spacecraft-rust-guidelines` defers to it as "load first," and
  `gnu-coding-standards` / `spacecraft-cli-standard` / `spacecraft-agentic-cli`
  chain to it. It fires automatically from its own description and those chains,
  so it's hidden from the `/` menu on purpose (Claude Code docs: "background
  knowledge users shouldn't invoke directly"). Do **not** remove the field to
  "fix" a perceived load failure — its absence from the menu is by design.
- **License files are named `LICENSE`, with no extension** (Standard §4.3).
  `LICENSE.md` and `LICENSE.txt` are non-compliant, and a skill offered under
  more than one license carries `LICENSE.<TAG>` per license — never a dash
  (`LICENSE-MIT`) and never a combined file. Every skill has one, it is a
  regular file, and it is byte-identical to the matching text in `LICENSES/`
  (§5.6). `.github/check-license-files.py` is the gate and reads which license
  applies from `REUSE.toml`, so there is no second list to maintain; run
  `python3 .github/check-license-files.py .` before pushing. Third-party
  vendored trees (`android-skills/`, `orca-skills/`) are exempt — §4.2 keeps
  upstream's own layout and filenames verbatim.
- **Bundles, staging, UTC signed commits, branch + PR** — see *Workflow: every skill-directory change* above; those rules apply to every edit here, with no auto-push exemption.
- **`execution-context.md` is a shared block.** `spacecraft-cli-shell`,
  `spacecraft-cli-preference`, and `spacecraft-missing-pkg` each ship
  `references/execution-context.md` — the Step −1 classifier (local-host /
  disposable-sandbox / no-execution) that lets them run outside the user's own
  machine. The canonical copy is `spacecraft-cli-shell`'s; edit it there, `cp`
  it over the other two, and rebuild all three skills' bundles plus the
  Perplexity zip in the same commit. `.github/check-shared-blocks.py` (CI)
  fails on any byte difference, and also caps a `compatibility:` frontmatter
  value at the spec's 500 characters.
- **`spacecraft-texinfo-document/references/provisioning.md` is a distilled
  summary** of `spacecraft-missing-pkg`'s rules, so the Texinfo skill works when
  uploaded alone. Its first line records a digest of its sources, which are
  fixed in the checker's `DISTILLED` table (`spacecraft-missing-pkg/SKILL.md`
  and `references/execution-context.md`); `.github/check-shared-blocks.py` (CI)
  fails when any of them changes. Re-read the summary against them, fix
  anything stale, update the hash (`python3 .github/check-shared-blocks.py
  --digest <summary>` prints it), and rebuild the Texinfo bundles in the same
  commit.
- **README §2 catalog is load-bearing.** When adding a skill directory, add a
  matching alphabetical row to the table in `README.md`. When removing one,
  delete the row.
- **Dates are ISO 8601 UTC** anywhere they appear in SKILL.md, references, or
  changelogs (Standard §12). No AM/PM, no local-time strings.
- **`neo-*` skills live only in `neo-skills/`.** They are BrowserOS neo's
  local skills and never reach a release or a web platform; see *BrowserOS
  neo skills* above. CI fails on a `neo-*` directory anywhere else.
- **Don't import skill content into a memory file or a context file.** The
  skills are the source of truth and are already loaded on demand.
- `Chat.txt` / `Chat2.txt` / `Chat3.txt` are session exports and are gitignored
  (`Chat*.txt`) — never commit them.
- `Excluded/` is the holding pen for inputs that produce skill content but must
  not ship with it. Don't reference it from inside any `SKILL.md`.
- **This file is the single agent-facing source of truth** (Standard §5.7).
  There is no second copy to keep in sync and no `CLAUDE.md`; the full
  procedure lives in [`CONTRIBUTING.md`](CONTRIBUTING.md).
- **REUSE compliance** (`LICENSES/` + `REUSE.toml`) applies repo-wide per
  Standard §4.3 — every shipped file needs SPDX tags or `REUSE.toml` coverage.
  `reuse lint` should pass before pushing if you touched licensing metadata.

## Claude Code

Only Claude Code acts on this section; other harnesses can skip it.

### Session habits
- Skills reach Claude at `~/.claude/skills/<skill>`, one of the per-harness paths
  Home Manager provisions (see "Local agent fan-out" in `AGENTS.md`).
