# AGENTS.md — construct

`construct` is the Spacecraft Software **Construct** skills package manager (Rust
CLI + TUI) — the first executable in the Construct catalog repository. It
conforms to the Spacecraft Software Dual-Mode Self-Documenting CLI Standard
(v1.1.0). This is the only agent context file (Standard §5.7); there is no `CLAUDE.md`.

## Build / test / lint

```sh
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo audit
# Via Nix, from the repository root:
nix build .#construct && ./result/bin/construct --version
```

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and
`cargo test` are gated in CI by the **`cargo`** job in
`.github/workflows/ci.yml`, and a separate **`msrv`** job runs `cargo check`
against the `rust-version` declared in `Cargo.toml` (1.88). The gate runs on
stable, so a clippy or rustfmt change can turn a green PR red — fix the finding
rather than pinning the toolchain. `cargo audit` is **not** in CI: a new
advisory would redden `main` for a reason unrelated to the change under review,
so run it locally before adding a dependency (Standard §3.3).

## Architecture

- `main.rs` is thin: parse → build `Context` → `commands::dispatch` → render.
- `cli.rs` — the clap derive tree and the §3 global flags (`global = true`).
- `context.rs` — per-invocation resolved state (output mode, color, flags).
- `src/output/` is the **only** place that writes to stdout:
  - `mode.rs` — the §5 detection cascade + §6 color precedence
    (FORCE_COLOR overrides NO_COLOR).
  - `envelope.rs` — the `{ metadata, data }` JSON envelope.
  - `error.rs` — the structured `AppError` (machine: single-line `{"error":…}`;
    human: `[ERROR]`-tagged line + indented `hint:`). Never suppressible.
  - `diagnostic.rs` — non-error diagnostics (`Severity` ladder `[OK]`/`[WARN]`/
    `[INFO]`, machine: single-line `{"diagnostic":…}`, human: `[TAG]` line),
    gated by `Context::severity_floor` (`--quiet` → errors only, agent env →
    `warn`+, default → `ok`+, `--verbose` → `info`+). See the CLI Standard's
    `references/diagnostics.md`.
  - `render.rs` — json / jsonl / yaml / csv / human renderers; `--fields`;
    the machine-mode `--version` envelope; `write_frame` for `construct mcp`.
  - `progress.rs` — progress bars and static step lines for long operations, **stderr
    only**, enabled only in human mode with a TTY stderr, no `--quiet`, and
    `TERM` ≠ `dumb` (resolved once into `Context::progress`); otherwise every
    handle is a no-op and not a byte changes. `--accessible` /
    `SPACECRAFT_A11Y` (flag wins; `Context::accessible`) swaps the animation
    for append-only `Working: <label>… 40%` lines, ≤ 1 per second, then
    `… done`. Every stderr writer (`Diagnostic::emit`, `emit_passthrough`,
    `AppError`) goes through `progress::write_stderr`, which erases a live line
    first — never write stderr around it.
  - `theme.rs` — the active theme: the eleven Standard §11.1 role tokens as
    `Paint` values (24-bit, or 4-bit ANSI for `steelbore-mono`), installed once
    at startup; `theme::active()` is the only way to read a color (no inline
    hex). Before installation it is built-in Steelbore Modern.
  - `theme_resolve.rs` — Standard §11.6.3 resolution, a pure function of
    `Inputs` (`--theme`, the per-user and system `theme.toml`,
    `SPACECRAFT_THEME`, `NO_COLOR`, accessible mode) over the embedded
    `assets/steelbore.toml`. That file is a copy of
    `../steelbore-color-palette/assets/steelbore.toml`; `tests/theme.rs`
    fails on drift, so copy it after any palette change. `Context` resolves
    only when something renders color or `--verbose` / `--theme` is given.
- `src/commands/` — one handler per command. `commands/mcp.rs` is the stdio
  MCP server: tool definitions come from `manifest.rs`, arguments map onto the
  clap argument with the same key (`mcp::arg_key`), and each `tools/call` runs
  this binary as a child with `--json` (in-process dispatch would write a
  handler's stdout into the frame stream). `commands/schema.rs` also renders
  the `--format anthropic|openai|gemini|mcp` provider shapes, which every other
  command refuses.
- `cli::command()` — the clap tree with the project footer appended to every
  command's help; parse and introspect through it, never `Cli::command()`.
- `catalog.rs` — root-skill discovery and `EXCLUDED_DIRS`, the one exclusion
  set for `skill build` and `skill ship` (pinned by a unit test to
  `.github/check-skill-frontmatter.py`'s `NOT_ROOT_SKILLS` and `flake.nix`'s
  `excludedDirs`). `install::plan::NON_SKILL_DIRS` is different on purpose: it
  serves arbitrary third-party sources.
- `gate.rs` — the Standard §5.6 frontmatter gate (description ≤ 1000,
  compatibility ≤ 500, strict YAML) shared by `ship`, `build`, and `vendor`. The counting
  rule stays `sources::skillmd::field_len`; `gate` owns the policy and the
  refusal shape.
- `src/bundle/` — the **pure** pipeline behind `skill build`: `collect` →
  `palette` → `frontmatter` (project + round-trip verify) → `consolidate`
  (Perplexity: a faithful port of the retired `perplexity-skills/build.py`,
  now the only generator of the committed
  `perplexity-skills/spacecraft-cli-preference.zip`, driven by
  `perplexity-skills/categories.toml`, reused for Gemini) / `gemini` (the
  Gemini app's allowed-extension renames + link rewrite + file-count gate) /
  `chatgpt` (ChatGPT's per-file, per-archive, and file-count limits) /
  `minimax` (`MiniMax` Agent's one-`SKILL.md`-per-bundle rule; the archive is
  the `chatgpt` build, shared through `build_agent_skills`) /
  `single` (single-file render) /
  `xlink` (sibling-skill links → skill name + GitHub fallback, every archive
  target; `vendor` keeps relative links) →
  `sink` (deterministic zips, atomic writes). `bundle::vendor_plan` runs the
  same gates and `claude` projection for `skill vendor`, and `tree` is its
  directory sink (ownership marker `.construct-vendor.toml`, stage → re-read →
  swap, symlinks never followed). It never sees a `Context`, never prints, and
  returns typed problems; `commands/build.rs` and `commands/vendor.rs` alone
  map them to exit codes.
  The seven targets (`claude`, `chatgpt`, `grok`, `perplexity`, `gemini`, `single-file`, `minimax`), what each
  platform is for, and the `dist/<target>/` layout are described under
  *Distribution targets* below.
- `manifest.rs` — the single source of truth for `schema` and `describe`; the
  `tests::manifest_in_sync_with_cli` test fails if it drifts from the clap tree.

## Invariants (do not break)

- Printing to stdout happens ONLY in `src/output/`. No `println!` elsewhere.
- Data commands return `CommandOutput`; `main` renders it. Handlers never call
  `std::process::exit` — `main` owns the exit code.
- All timestamps go through `time::now_iso8601()` → `YYYY-MM-DDTHH:MM:SSZ`
  (ISO 8601 UTC, whole seconds). Never local time, never sub-second, never
  `chrono::Local` / `NaiveDateTime`.
- Errors are `AppError` whose `hint` is a RUNNABLE command, not prose. A usage
  error's hint is the `--help` of the deepest command the line named
  (`cli::help_hint`).
- Arguments with a C0 control character (0x00–0x08, 0x0B–0x0C, 0x0E–0x1F) are
  refused in `main` before clap runs. An argument that becomes a path component
  (`skill init NAME`, `skill delete --skills`) is validated as one component
  first.
- `skill delete` asks on a human terminal (default no) and otherwise needs
  `--yes`; the refusal is `MISSING_ARGUMENT` with the re-run as its hint.
  `install::remove` plans first and calls its `confirm` callback with the real
  count before deleting anything.
- Progress never reaches stdout and is silent off a human TTY. A countable
  in-process loop uses the animated `output::progress::Progress::bar`, never a
  bare write. Every subprocess wait uses `progress::{step, step_command}`:
  one static line before and a `done`/`failed` line after, no animation —
  git, `gh`, and nix can all prompt on the terminal (credentials,
  `accept-flake-config`), and a redraw would bury the prompt. `bundle::plan` reports its `(skill, target)` steps through a
  callback, so the pipeline stays free of `Context` and output.
- Every non-error stderr message goes through `output::diagnostic::Diagnostic`
  (or `emit_passthrough` for raw subprocess output) so the severity floor and
  `[TAG]` rendering apply — no bare `eprintln!` diagnostics.
- Exit codes follow the canonical map (0,1,2,3,4,5,127,…).
- Every `.rs` / `.toml` starts with the two-line SPDX header; license is
  `GPL-3.0-or-later`.
- Build artifacts carry no timestamps: every zip entry uses the fixed
  `sink::BUNDLE_EPOCH`, entries are byte-sorted, and deflate runs at a fixed
  level, so identical inputs and an identical `Cargo.lock` give identical
  bytes. `skill build` gates every selected skill before the first byte is
  written (all-or-nothing) and replaces only directories carrying its
  `.construct-build` marker unless `--force`.
- Bundle and vendored file modes are host-independent: `0755` exactly when
  the catalog's git index records `100755` (one read-only
  `git ls-files -s -z` per run), else `0644` — never the working-tree exec
  bit, which `core.fileMode = false` makes unreliable.
- A partial `skill build` (named skills) never writes the `.construct-build`
  marker into a foreign directory, even under `--force`; only a directory it
  created, an empty one, or a full `--force` replacement is adopted.
- `skill vendor` never runs git in the consumer repository (its one git call
  is that read-only `ls-files` on the source catalog) and never writes
  through a symlink (not even under `--force`); skill names are validated as
  Agent Skills ids before any path is built from them. Tests always pass `--into <tempdir>` — a defaulted
  `--into` from `construct-cli/` resolves to the Construct work tree itself.

## Forbidden

- `println!` / `eprintln!` outside `src/output/` (and the no-subcommand help path).
- `chrono::Local`, naive/offset timestamps in any output.
- Hand-rolled argument parsing — use clap.
- Adding a command without a matching `manifest.rs` entry (the sync test fails).
- A manifest parameter that is not a clap argument of that command, or a
  visible clap argument missing from the manifest
  (`manifest_parameters_match_clap_args` fails) — `construct mcp` builds argv
  from those keys.
- A command with fewer than two examples, or none using `--json`, in either
  its `--help` or its manifest entry.

## Adding a command

1. Add the clap sub-command in `cli.rs`.
2. Add a handler under `src/commands/`.
3. Add a `CommandSpec` in `manifest.rs`.
4. Wire it in `commands::dispatch`.
5. Add black-box tests in `tests/cli.rs`.

<!-- Moved from the repository-root AGENTS.md; paths below are relative to the repository root unless they start with src/. -->

## Distribution targets

`construct skill build` writes one directory per target under `dist/` at the
repo root (`--out <dir>` moves it). `dist/` is gitignored — release artifacts,
never committed. Zips are deterministic (fixed member mtimes, sorted entries),
so two builds of the same tree are byte-identical and CI release artifacts
reproduce. The source `SKILL.md` is never edited; frontmatter is rewritten per
target.

| Target | Output | Platform / purpose |
|--------|--------|--------------------|
| `claude` | `dist/claude/<name>.zip` + `.skill`, nested `<name>/` layout | Claude Code (local and web), claude.ai, Gemini CLI, Codex. Spec-clean frontmatter: `name`, `description`, `license`, `compatibility` / `allowed-tools` when present, `maintainer` / `website` moved under `metadata:`; Claude Code's invocation controls `user-invocable` and `disable-model-invocation` kept (this target only). |
| `chatgpt` | `dist/chatgpt/<name>.zip` + `.skill`, nested `<name>/` layout | ChatGPT web (Skills → Create → Upload from your computer). The open Agent Skills layout ChatGPT validates against: the `claude` tree and frontmatter minus `user-invocable` and `disable-model-invocation`, never consolidated. Refused when over ChatGPT's published limits — 25 MB per uncompressed file, 50 MB per archive, 500 files (`src/bundle/chatgpt.rs`). A manual-only skill (`disable-model-invocation: true`) loses that control here, as on Perplexity. |
| `grok` | `dist/grok/<name>.zip` + `.skill`, **flat** (`SKILL.md`, `LICENSE`, `references/`, `assets/` at the zip root) | Grok. Every root skill plus the Grok-native `grok-skills/*`; frontmatter `name` + `description` only. |
| `perplexity` | `dist/perplexity/<name>.zip`, nested layout | Perplexity. Claude frontmatter minus `user-invocable` and `disable-model-invocation`; any skill over 100 files is consolidated from `perplexity-skills/categories.toml`. |
| `gemini` | `dist/gemini/<name>.zip` only (no `.skill`), **flat**, files only (no directory entries) | The Gemini app's skill upload. Every root skill (no Grok-native skills); frontmatter `name` + `description` only, the description byte-identical to the source. The app accepts only `.csv`, `.py`, `.txt`, and `.md` members, so any other file gets `.txt` appended — `LICENSE` → `LICENSE.txt`, `LICENSE.MIT` → `LICENSE.MIT.txt` (§5.6 license carriage; §4.3's no-extension rule governs repository files, not this platform bundle), `assets/steelbore.toml` → `assets/steelbore.toml.txt` — and every markdown link inside the skill that points at a renamed file is rewritten to follow it (links only, outside fenced code). Skills over 100 files are consolidated exactly as for `perplexity`; a bundle still over 100 files, a rename that collides with an existing file, or a `name` that is not kebab-case is refused. |
| `minimax` | `dist/minimax/<name>.zip` + `.skill`, nested `<name>/` layout | MiniMax Agent (web): Create → Upload a skill → "Saved to My skills" (personal; never press **Publish skill** — that is a public listing, gated by Standard §6.4). Byte-identical to `chatgpt`, which the uploader was verified to accept on 2026-10-06. Gated on the uploader's one stated rule, exactly one `SKILL.md` per `.zip` / `.skill`: a second one anywhere under `references/` or `assets/` is refused. MiniMax publishes no size limits for this uploader, so none is enforced. Not a MiniMax marketplace plugin (`.minimax-plugin/plugin.json`) — that route is a public submission. |
| `single-file` | `dist/single-file/<name>.md` | Platforms with no skill loader: a short frontmatter header, the `SKILL.md` body, every `references/` file inlined under its own heading with links rewritten to in-document anchors, text assets in fenced blocks, `CREDITS.md`, then a closing `## License` section carrying every `LICENSE` / `LICENSE.<TAG>` verbatim in fenced `text` blocks (§5.6 license carriage — `microsoft-rust-guidelines.md` ships both the GPL text and the MIT permission notice). No relative link survives outside a fenced block: a reference's `../SKILL.md` back-link points at the body's anchor, a link to a license file (`LICENSE.MIT`, a reference's `../LICENSE`) points at its subsection, a sibling-skill link becomes plain text naming that skill, and any other link that leaves the skill (upstream paths in `microsoft-rust-guidelines`) keeps its text and loses the link. Fenced content is verbatim. |

Every archive target (all but `single-file`) rewrites a relative link to a
sibling skill (`../<skill>/SKILL.md`, `../<skill>/`), which would dangle in a
one-skill upload, to name the skill with a GitHub fallback: `text (the
`<skill>` skill; use it if installed, otherwise read [its source](…/blob/main/<skill>/SKILL.md))`
(`src/bundle/xlink.rs`). The link targets `main`, so a fetch can
be newer than the upload; the maintainer accepted that over pinning.
`construct skill vendor` keeps the relative links, because it writes sibling
skills side by side.

Every non-source target vendors `steelbore-color-palette/assets/steelbore.toml`
into `spacecraft-brand-guidelines` and `spacecraft-accessibility-support` as
`assets/steelbore.toml` (`assets/steelbore.toml.txt` for `gemini`) and
verifies it byte-identical to the source. The build
enforces the §5.6 description cap (the same check `ship` uses) and the spec's
500-character `compatibility` cap, emitting nothing for an offending skill.
Scope is root skills (the `excludedDirs` set; `android-skills/` and
`orca-skills/` are never rewritten, and `neo-skills/` is never built) plus `grok-skills/*` for the `grok` target.
The committed root `<name>.zip` / `<name>.skill` and `grok-skills/*.zip`
bundles are separate and untouched by `build`.

**Claude Code cloud sessions** load only a repository's committed
`.claude/skills/`, not `~/.claude/skills`. To give a cloud session a skill, run
`construct skill vendor <skill>... --into <repo>` and commit what it prints.

## Releases

`.github/workflows/release.yml` publishes the `construct skill build` output as
a GitHub release. Nobody runs it by hand in the normal flow:

- **Trigger.** `workflow_run` on CI completing — it proceeds only when CI
  succeeded on a `push` to `main` of `Spacecraft-Software/Construct`, so a
  release never ships a tree the gates refused and a fork never cuts one
  (§6.4). `workflow_dispatch` (input `ref`, default `main`) is the manual
  backfill for a run that never fired; it is accepted only when dispatched
  from `main`, refuses any commit not on `main`, and does not re-check CI:
  `gh workflow run release.yml --ref main -f ref=<full-40-char-sha>` (a
  7-character sha fails checkout).
- **Three jobs, split on the token.** `build` (`contents: read`) compiles
  `construct` from a clean `cargo build --release --locked` — no rust-cache,
  so no restored artifact can reach the shipped binary — builds every target
  twice and fails on any byte difference, then packages. `publish`
  (`contents: write`, plus `id-token`/`attestations` for provenance) runs no
  repository code: it takes `build`'s artifact and talks to the Releases API
  with `gh`. `upload-todo` (`issues: write` only, no repository code) opens
  the upload issue described below. Every action is pinned to a full commit
  sha.
- **Tag.** `bundles-YYYY-MM-DD-<sha7>`, dated by the commit's UTC committer
  date, not the build — the tag is a function of the sha, so a re-run lands on
  the same tag. A tag on another commit, or any tag lookup failure other than a
  clean 404, fails the run. `--latest` is set unless the current latest
  release's commit already descends from this one.
- **Never rewrites a published byte.** On a re-run, every asset the release
  already holds is checked against this build by digest; any difference fails
  the run. Only missing or cut-off assets are uploaded (`manifest.json` is
  refreshed only alongside them), and a draft left by a killed job is
  completed and published.
- **Assets.** `construct-bundles-<target>.zip` per target — `claude`, `chatgpt`,
  `grok`, `perplexity`, `gemini`, `single-file`, `minimax` (the per-skill `.zip` /
  `.skill` / `.md` files; `claude`, `chatgpt`, `grok`, and `minimax` carry a `.zip` and a
  `.skill` per skill, the
  others one file per skill; the outer archives are themselves
  byte-stable), `SHA256SUMS` over those archives, and `manifest.json` (commit,
  UTC commit and build times, construct version, per-target skill counts,
  and a `skills` map: per skill its `metadata.version`, a `fingerprint` —
  sha256 over its shipped source files, the vendored palette included — its
  `standard_version` (the Standard version `spacecraft-steelbore-standard`
  carried at the last commit touching the skill, derived from history, never
  written by hand), and each target's bundle sha256).
  Each archive also carries a Sigstore build-provenance attestation binding it
  to `release.yml` on `main`; verify with `gh attestation verify <archive>
  --repo Spacecraft-Software/Construct --signer-workflow
  Spacecraft-Software/Construct/.github/workflows/release.yml --source-ref
  refs/heads/main` (`--repo` alone accepts any workflow on any branch). The
  attestation is minted only after the digest checks pass; `manifest.json`,
  not the attestation, names the source commit. The notes carry a
  per-platform install table.
- **Upload todo.** The web platforms are updated by hand, so each release
  opens one issue labeled `skill-upload` that lists, per platform, every
  skill whose bundle bytes differ from the previous release's archive (a
  metadata-only change therefore skips Grok and Gemini, which strip
  `metadata:`). Tick an item only after that upload is verified on the
  platform. Unticked items of older open upload issues are carried into the
  new one, which closes them, so one open issue holds everything still owed;
  a release whose bundles did not change opens none. Skills kept off one
  platform are left out of its list, including items carried from older issues
  (`NOT_ON_PLATFORM` in the script): seven language-guideline skills stay off
  Grok, which caps a user at 50 skills, and `ohmygo` and
  `spacecraft-ocamel-guidelines` stay off Gemini, whose upload scan refuses
  them. Their bundles are still built and released. On claude.ai always
  update with **Upload new version**, never delete and re-upload: deleting
  resets its counter to v1 and breaks the `metadata.version` match. On Grok,
  `spacecraft-markdown-document` stays **disabled** (its page → More options
  → Disable), because Grok's own `gfm-markdown` handles Markdown there: after
  every Grok upload of it, disable it again and tick the item only once its
  menu offers Enable. The todo item says so (`AFTER_UPLOAD` in the script),
  and the step is in the `neo-construct-skill-upload` BrowserOS neo skill
  that drives these uploads. When in doubt about
  what a platform holds, compare the skill's `metadata.version` there (where
  the target keeps it) with `manifest.json`, or run
  `python3 .github/skill-release-manifest.py check . manifest.json` to
  compare a checkout with a release. The same script computes the manifest
  map (`skills`) and the todo (`todo`) in CI.
- **No new commits.** The tag is created by Actions through the Releases API
  on the squash commit already on `main`, which is signed and Verified under
  Standard §6.3.

Maintainer: Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org> ·
Project: https://Construct.SpacecraftSoftware.org/
