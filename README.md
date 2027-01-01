<!--
  README for the Spacecraft Software `Construct` repository.
  Audience: humans browsing on GitHub, and LLM agents loading these skills.
  Maintenance: keep the skill list in §2 aligned with the top-level directories.
-->

# Spacecraft Software Construct

A collection of **Claude / LLM agent skills** used across the Spacecraft Software
ecosystem. Each top-level directory is a self-contained skill — a `SKILL.md`
that the agent loads on demand, plus optional `references/` files consulted
only when a deeper lookup is warranted.

These skills encode conventions, tool preferences, brand rules, and compliance
requirements so agents produce Spacecraft Software-consistent output without needing
the rules re-attached to every prompt.

<!-- §1 — Who this is for -->
## Audience

- **LLM agents** (Claude Code, Gemini CLI, Copilot CLI, Codex, etc.) loading
  skills from `~/.claude/skills/`, `~/.gemini/skills/`, `~/.codex/skills/`.
- **Humans** reviewing, extending, or auditing Spacecraft Software's conventions.

<!-- §2 — Skill catalog: keep alphabetical, one line per skill -->
## Skills in this repository

| Skill | Purpose |
|-------|---------|
| [`gnu-coding-standards`](gnu-coding-standards/) | Applies the GNU Coding Standards to C, Rust, GNU Guile, Go, and Python — error-message grammar, CLI contract, i18n, build conventions, and free-software philosophy. |
| [`gnu-free-software`](gnu-free-software/) | Self-sufficient, distributable skill to produce and enforce **free software** in the FSF/GNU tradition — free license + `COPYING`, GNU Coding Standards (`--version`/`--help`, Texinfo, ChangeLog) across C/Guile/Rust/Go/Python, the JavaScript Trap, and GNU vocabulary. FSF-default; stands alone (no other skill required). |
| [`spacecraft-guile-guidelines`](spacecraft-guile-guidelines/) | Write idiomatic, functional, concurrent GNU Guile (Guile Scheme 3.x) — fibers/CSP, SRFI-1, tail calls, hygienic macros. |
| [`microsoft-rust-guidelines`](microsoft-rust-guidelines/) | Enforces Microsoft Pragmatic Rust Guidelines before any `.rs` edit. |
| [`ohmygo`](ohmygo/) | Go build caching, fast iteration, scaffolding, anti-pattern audit, `golangci-lint` / `govulncheck` gates and parity-tested porting, driven by the `ohmygo` CLI (`packages.ohmygo-cli`). Third-party, MIT. |
| [`ohmyrust`](ohmyrust/) | Rust scaffolding, build-cache and `./target` hygiene, static audit, verification receipts and porting, driven by the `ohmyrust` CLI (`packages.ohmyrust-cli`). Third-party, MIT. |
| [`recover-disk-space`](recover-disk-space/) | Approval-gated disk-space recovery: invoked as `/recover-disk-space` (the model only *suggests* it on a "No space left on device" error, never starts it). Surveys usage, then asks one multiple-choice question per cleanup — recommended option first, always a Skip — and runs only what the user picked; root commands are handed over as a list plus one combined line, never run with `sudo`. Uses Vacuum when installed (dry-run, trash, `cargo-prune`), with `dust`/`dua`/`kondo` fallbacks, and covers the Nix and NixOS cleanup Vacuum leaves out: generations by age, `nh clean`, stray GC roots, stale boot entries, store optimize. |
| [`spacecraft-accessibility-support`](spacecraft-accessibility-support/) | Implements and audits Standard §18 accessibility across CLI, TUI, and GUI — the `--accessible` / `SPACECRAFT_A11Y` activation contract, always-on status tags, TUI linear (non-redraw) mode, screen-reader bridges (AccessKit, `GtkAccessible`, Flutter `Semantics`, `QAccessible`), the `steelbore-high-contrast` / `steelbore-mono` variants, the recommended low-vision typeface (Atkinson Hyperlegible), and a run-it-don't-read-it audit checklist (WCAG 2.2 AA, EN 301 549 clause 11). |
| [`spacecraft-ada-guidelines`](spacecraft-ada-guidelines/) | Provably-correct safety-critical Ada/SPARK guidance — the `gnatprove` assurance ladder (Stone→Platinum), design-by-contract (`Pre`/`Post`/`Global`/`Depends`), strong typing, SPARK ownership, Ravenscar/Jorvik tasking, the AdaCore Safe & Secure 41-rule catalog (adapted, in `references/`), and the Alire/GNAT toolchain. |
| [`spacecraft-agentic-cli`](spacecraft-agentic-cli/) | Agent-facing UX layer for Spacecraft Software CLIs — pairs with `spacecraft-cli-standard`. Presence-based agent-env detection (harnesses set descriptive strings, not `=1`), run-to-verify auditing, and no-clobber scaffolding on the user's own machine. |
| [`spacecraft-brand-guidelines`](spacecraft-brand-guidelines/) | Applies Spacecraft Software's official colors and typography to artifacts. |
| [`spacecraft-carbon-guidelines`](spacecraft-carbon-guidelines/) | Type-safe highly-interoperable Carbon guidance — introducers (`let`/`var`), null safety (`Optional(T)`), bidirectional C++ interoperability (`import Cpp`), safety build profiles (debug/hardened), and C++ thread/atomic integrations. |
| [`spacecraft-chez-guidelines`](spacecraft-chez-guidelines/) | Functional, safe, concurrent Chez Scheme guidance — R6RS libraries + Akku, pure-first design, `optimize-level` as the safety lever (level 3 = `unsafe`), hand-built mailboxes/channels over real threads (no Fibers), the FFI + AOT/whole-program compilation, and Guile-habit guardrails. |
| [`spacecraft-clang-guidelines`](spacecraft-clang-guidelines/) | Memory-safe highly-hardened C guidance — NASA Power of 10 Rules (no runtime heap allocation, bounded loops, small functions, high assertion density), MISRA C safety subsets, CERT C secure coding rules, Clang `-fbounds-safety` compiler extensions, and C11 atomics. |
| [`spacecraft-cli-preference`](spacecraft-cli-preference/) | Modern CLI substitutions: `eza` for `ls`, `rg` for `grep`, `gitway` for Git SSH, etc. Conditional on the local host — substitute only when the tool is installed, fall back to the legacy tool with a note when it isn't, never launch a TUI in the agent's TTY-less shell, and get consent before anything that mutates or deletes. |
| [`spacecraft-cli-standard`](spacecraft-cli-standard/) | Enforces the Spacecraft Software Dual-Mode Self-Documenting CLI Standard (v1.1.0) on every CLI. Severity-tagged diagnostics (`[ERROR]`/`[WARN]`/`[OK]`/`[INFO]` + machine envelopes), presence-based agent-env detection (harnesses set descriptive strings, not `=1`), run-to-verify compliance, and no-clobber scaffolding on the user's own machine. |
| [`spacecraft-cli-shell`](spacecraft-cli-shell/) | Syntax-compliance guard for Nushell / Ion / POSIX / Bash commands. Measures the host instead of guessing it, and targets whichever shell will actually execute the command — agent-run, handed to the user, or written to a file. |
| [`spacecraft-clojure-guidelines`](spacecraft-clojure-guidelines/) | Functional, safe-concurrent Clojure guidance — immutable-first design, reference-type decision tree (atoms / refs+STM / agents / core.async), transducers, lazy-seq discipline, ClojureScript and Babashka platform notes, and `standard-clj` formatting. |
| [`spacecraft-coding-orchestrator`](spacecraft-coding-orchestrator/) | The session's own model (Claude in Claude Code, GPT in Codex, Kimi, …) plans and reviews while other models write or review the code: OpenCode Go through the `oc-*` subagents, OpenAI Codex (`codex exec`, `codex review`, `@codex review`), Poe API models, Google Antigravity (`agy`, IDE, Desktop), xAI Grok Build (`grok`), Meta Muse Code (`muse`, headless on the subscription with contributor mode off), Xiaomi MiMo Code (`mimo`, a hand-off the user drives unless they clear headless use), Qwen Code (run by the orchestrator on a Token Plan key only in a session the user drives; a hand-off on the legacy Coding Plan), or Qwen Coder (a cloud hand-off whose PR Claude checks and re-applies). Explicit-only, and only the backends the user names. Task briefs with a file allow-list, diff, push and gate checks after every delegate, fallbacks, worktrees for parallel work, a data-use guard for private repositories, a review chain before the PR, and an "orchestrator off" switch that keeps the rest of the session to the orchestrator's own model family (Claude, GPT, Kimi, …). |
| [`spacecraft-commonlisp-guidelines`](spacecraft-commonlisp-guidelines/) | Type-safe highly-concurrent Common Lisp guidance (targeting SBCL) — Bordeaux-Threads and `lparallel` pools, compare-and-swap (CAS) atomics, dynamic scope thread-local let-bindings, compile-time type declarations, safe FFI memory hygiene via `cffi:with-foreign-object`, and SBCL compiler optimization flags. |
| [`spacecraft-cpp-guidelines`](spacecraft-cpp-guidelines/) | Memory-safe highly-hardened C++ guidance — Safe C++ compile-time borrow checking (`safe` context blocks and `std2` library), compiler hardening flags for bounds-trapping assertions in Clang & GCC (`-fhardened`, `_LIBCPP_HARDENING_MODE_EXTENSIVE`), Fil-C runtime safety compilation, and C++20 `std::jthread` concurrent loops. |
| [`spacecraft-document-format`](spacecraft-document-format/) | Texinfo-first document authoring: `.texi` is canonical for prose (one source → Info/text, HTML, PDF, and GFM; Standard §8), ODF (`.odt`/`.ods`/`.odp`) is secondary for prose and primary for spreadsheets/presentations, MS Office (`.docx`/`.xlsx`/`.pptx`) is the last-resort fallback; GFM Markdown companion paired with every binary deliverable; PDF always an export; CC-BY-SA-4.0 document license; Void Navy + Standard §11 palette. |
| [`spacecraft-elixir-guidelines`](spacecraft-elixir-guidelines/) | Fault-tolerant concurrent Elixir/OTP guidance — supervision trees, `GenServer`/`Task.async_stream`, "let it crash" resilience, share-nothing message passing, pattern matching & `with` flow, ExUnit/StreamData testing, and `mix format`/Credo/Dialyzer gates. |
| [`spacecraft-erlang-guidelines`](spacecraft-erlang-guidelines/) | Fault-tolerant concurrent Erlang/OTP guidance — `gen_server`/`gen_statem`/`supervisor` behaviors, restart strategies, links & monitors, "let it crash", ETS/Mnesia state, `-spec` + Dialyzer, and the rebar3 (eunit/Common Test/xref/dialyzer) toolchain. |
| [`spacecraft-flutterdart-guidelines`](spacecraft-flutterdart-guidelines/) | Type-safe highly-concurrent Flutter & Dart guidance — Sound Null Safety (avoiding `!`), multithreaded isolate task loops (`Isolate.run`), event-loop concurrency, Flutter rendering checks (`const` caching and `RepaintBoundary`), widget testing, and explicit controller disposal. |
| [`spacecraft-gleam-guidelines`](spacecraft-gleam-guidelines/) | Type-safe fault-tolerant Gleam-on-the-BEAM guidance — gleam_otp 1.x typed actors and static/factory supervision, `Subject` message passing, `Result`/`use` error flow, exhaustive `case`, `@external` FFI discipline, gleeunit/qcheck/birdie testing, and the `gleam format --check` / `build --warnings-as-errors` gates. |
| [`spacecraft-golang-guidelines`](spacecraft-golang-guidelines/) | High-performance concurrent Go guidance — goroutines, channels, errgroup, context cancellation, atomics, `sync.Pool`, pprof / race-detector workflow, and memory-safe parallelism patterns. |
| [`spacecraft-gtk-guidelines`](spacecraft-gtk-guidelines/) | Memory-safe GTK 4 desktop guidance, Rust-first — `gtk-rs` GObject subclassing and composite templates, `glib::clone!` weak capture against reference cycles, main-thread affinity with `gio::spawn_blocking` handoff, `GtkAccessible` names and roles plus the AccessKit boundary for custom-drawn surfaces, `@define-color` theming, Flatpak/portal sandboxing, and a full C fallback chapter (`g_autoptr`, floating references, `GWeakRef`). |
| [`spacecraft-java-guidelines`](spacecraft-java-guidelines/) | Type-safe concurrent Java guidance — Virtual Threads (Project Loom), structured concurrency (`StructuredTaskScope`), avoiding thread pinning, garbage collection tuning (Generational ZGC), try-with-resources resource safety, and immutable records. |
| [`spacecraft-kotlin-guidelines`](spacecraft-kotlin-guidelines/) | Type-safe highly-concurrent Kotlin guidance — structured concurrency, `supervisorScope` failure isolation, injected dispatchers (`IO`/`Default`/`Main`), null safety (avoiding `!!`), Exposed ORM transaction boundaries, and functional `Either` error mappers. |
| [`spacecraft-lua-guidelines`](spacecraft-lua-guidelines/) | Expert guidelines for writing memory-safe, high-performance, and concurrent Lua code (targeting Lua 5.1/LuaJIT and Lua 5.4+) — local variables, table performance, metatable-based OOP, coroutine event loops, and LuaCATS. |
| [`spacecraft-markdown-document`](spacecraft-markdown-document/) | Produces well-formed GFM documents conforming to the GitHub Flavored Markdown spec and Spacecraft Software house style. Slash-command only: `/spacecraft-markdown-document`. |
| [`spacecraft-missing-pkg`](spacecraft-missing-pkg/) | Provides missing software on the user's own machine — ephemeral first (`guix shell`, `nix run`, `npx`/`uvx`), a committed project env when a repo needs it repeatedly, a proposed declarative config edit when it should persist, and consent-gated imperative installs only as a last resort. Never `sudo`, never system-distro managers. |
| [`spacecraft-nickel-guidelines`](spacecraft-nickel-guidelines/) | Expert guidelines for writing high-quality, correct, maintainable, and type-safe Nickel configuration code — contracts, merging, priorities, and import options. |
| [`spacecraft-nim-guidelines`](spacecraft-nim-guidelines/) | Type-safe highly-concurrent Nim guidance (targeting Nim 2.0+) — ARC/ORC deterministic memory management, move semantics (`sink`/`lent`), structured parallelism via `Malebolgia`, asynchronous networking with `Chronos`, safe FFI custom destructors (`=destroy`), and warnings-as-errors compiler configuration. |
| [`spacecraft-nix-guidelines`](spacecraft-nix-guidelines/) | Expert guidelines for writing high-performance, clean, reproducible, and type-safe Nix language expressions — formatting standard (RFC 166), recursive attributes avoidance, module options design, and flake inputs consolidation. |
| [`spacecraft-nu-guidelines`](spacecraft-nu-guidelines/) | Expert guidelines for writing high-performance, clean, and type-safe Nushell (Nu) script code — structured data pipelines, variables and mutability, custom commands, environment management, and error handling. |
| [`spacecraft-ocamel-guidelines`](spacecraft-ocamel-guidelines/) | Type-safe highly-concurrent OCaml guidance — direct-style I/O fibers via `Eio` and Domainslib task parallelism pools, Saturn lock-free structures, Software Transactional Memory with Kcas, C FFI memory safety (`CAMLparam`/`CAMLlocal`/`CAMLreturn`), and warning-as-errors compilation flags. |
| [`spacecraft-python-guidelines`](spacecraft-python-guidelines/) | Type-safe highly-concurrent Python guidance (targeting Python 3.12+) — strict static typing (`mypy`), boundary validation (`Pydantic v2`), non-blocking asynchronous event loops (`asyncio`), multiprocess CPU scaling (`ProcessPoolExecutor`), memory-optimized slots classes, and Ruff linting rules. |
| [`spacecraft-qt-guidelines`](spacecraft-qt-guidelines/) | Memory-safe Qt 6 desktop guidance, Rust-first — CXX-Qt bridges for logic and QML models with an honest coverage boundary, `QObject` single-ownership discipline, `deleteLater` and context-object connect rules, worker-object threading (never a `QThread` subclass), named `QMutexLocker` guards, `QAccessibleInterface` for custom paint, `QPalette`/QSS theming, and QML↔C++ ownership. |
| [`spacecraft-rust-guidelines`](spacecraft-rust-guidelines/) | High-performance concurrent Rust guidance — concurrency model selection, lock-free synchronization, memory layout, tooling gates, and unsafe hygiene — plus a distilled idiom layer (`references/idioms.md`, adapted from Apollo's Rust Best Practices, MIT) covering borrowing, clippy discipline, testing, dispatch, and type-state. |
| [`spacecraft-simplified-english`](spacecraft-simplified-english/) | Clear, unambiguous technical English informed by ASD-STE100, also called `use-simple-english` — short sentences, one instruction per step, active voice, simple tenses, and one term for one thing. For procedures, warnings, agent rules, and handoffs, not for chat or design rationale. Includes a project term-file format and an optional Rust linter (`tools/simple-english-lint/`). |
| [`spacecraft-steelbore-standard`](spacecraft-steelbore-standard/) | Authoritative compliance reference (The Steelbore Standard). |
| [`spacecraft-swift-guidelines`](spacecraft-swift-guidelines/) | Type-safe highly-concurrent Swift guidance (targeting Swift 6.2+) — Swift 6.2 concurrency, explicit `@concurrent` background offloading, isolated conformances, `@MainActor` isolated ViewModels, Swift Testing `@Suite` and `@Test` parameterized checks, and ARC reference cycle safety. |
| [`spacecraft-texinfo-document`](spacecraft-texinfo-document/) | How-to layer for authoring, building, linting, and converting GNU Texinfo — the canonical Spacecraft prose format (one `.texi` → Info/HTML/PDF/DocBook/text/EPUB); house-style header/licensing, node/menu discipline, `@def*` API docs, the `texi2any`/`texi2pdf` toolchain, and HTML/PDF brand theming. |
| [`spacecraft-theme-factory`](spacecraft-theme-factory/) | Generates Spacecraft Software-compliant themes for IDEs and terminals. |
| [`spacecraft-tldr-summary`](spacecraft-tldr-summary/) | Also called `tldr`. Reports results instead of a log, with a catch-up mode, and holds the detailed reporting format: labeled progress bars, the two-line closing `TL;DR:`, and the `PRD.md` / `PLAN.md` / `TODO.md` format. Report rules adapted from pwguler/skills (MIT). |
| [`spacecraft-touch-friendly`](spacecraft-touch-friendly/) | Short baseline for interfaces that work with fingers alone without losing keyboard or mouse use: visible tap routes, a replacement for every hidden control (close and on-screen keyboard buttons in the bar or panel), 48 dp targets, standard gestures, and a run-on-real-hardware checklist. Notes on Linux compositors, greeters and web pages, and where Apple, Google and WCAG differ. |
| [`spacecraft-tui-protocols`](spacecraft-tui-protocols/) | Modern terminal protocols in TUIs and CLIs, tiered by value: kitty keyboard, kitty graphics (fallback ladder sixel → iTerm2 inline → half-blocks → alt text), and OSC 52 clipboard; OSC 9;4 progress and OSC 22 pointer shapes; kitty animation and OSC 5522 as optional kitty-only extras; OSC 1337 clipboard ruled out. One detection pattern for all: TTY and agent gating, a DA1-fenced startup probe that never blocks, an allow-list where sequences collide (OSC 9), a user override, and a Rust restore guard for exit, panic and signals. |
| [`spacecraft-typescript-guidelines`](spacecraft-typescript-guidelines/) | Type-safe highly-concurrent TypeScript guidance (targeting TypeScript 7.0+) — Go native compiler optimizations, Project References (`composite`/`incremental`), strict type checking, non-blocking asynchronous event loops, CPU-parallel worker pools (`Piscina`), V8 engine tuning (hidden classes), and Zod data validation boundaries. |
| [`spacecraft-zig-guidelines`](spacecraft-zig-guidelines/) | Memory-safe high-performance concurrent Zig guidance — `std.Thread.Pool` / `std.Io.Threaded`, atomics, allocator discipline, comptime safety, and CPU-bound scaling patterns. |
| [`steelbore-color-palette`](steelbore-color-palette/) | Single source of truth for the Steelbore palette family (Standard §11, last amended in v2.21) — twenty-four palettes (Modern the default, plus Classic, Blue, Magnetar, Biolume, NavyWhite, Tokyo Night, Hanzo Steel, BlackPinkPanther, Green, Green Alt, the CVD-native Umbra, a light palette for each dark one since v2.21, and the two §11.5 fidelity palettes Solarized Dark/Light), 85 themes with per-background WCAG matrices, the §11.1 role-token contract, the §11.1.1 accessibility variants (including the thirty-eight color-vision-deficiency `-cvd` siblings, and WezTerm schemes for every theme with an ANSI table), the §11.6 system-theme resolution and declaration contract (`[resolution]`, polarity, light/dark pairing, `SPACECRAFT_THEME`, `/etc/steelbore/theme.toml`), and the shipped `assets/steelbore.toml` + `assets/spacecraft.css`. Consumer skills defer here for color values. |
| [`tasks-todo-checklist`](tasks-todo-checklist/) | Manual-only (`/tasks-todo-checklist`; `disable-model-invocation: true`, never auto-loaded in Claude Code). Keeps one evidence-backed task checklist for the whole conversation, shown at the top of every response during multi-step work — `[x]` only once a task is checked and its evidence named, `[!]` for blocked work with the reason, never a silently dropped task; stacks with the `spacecraft-tldr-summary` progress block and closing TL;DR. |
| [`use-american-english`](use-american-english/) | Makes every agent, whatever its model, write American English in replies, code, comments, documents, commits, and reviews (Standard §1.1) unless the user says otherwise. Leaves legal texts, quotations, proper names, third-party files, and existing identifiers unchanged. Instructions only, so it works the same in local and cloud sessions. |

<!-- §3 — Layout convention -->
## Directory layout

Every skill follows the same shape:

```
<skill-name>/
├── SKILL.md           # Frontmatter + the agent-facing instructions
├── LICENSE            # Skill license, verbatim and byte-identical to the matching `LICENSES/` text
│                     #   (Standard §4.3 naming, §5.6 carriage; no extension). Multi-licensed skills
│                     #   carry `LICENSE.<TAG>` instead — `microsoft-rust-guidelines` ships
│                     #   `LICENSE.GPL` + `LICENSE.MIT`. Third-party-derived skills keep their
│                     #   upstream license text (`gnu-coding-standards` is GFDL-1.3-or-later).
├── CREDITS.md         # Required when the skill builds on third-party work (Standard §15.3)
└── references/        # Optional; consulted only when depth is needed
    ├── <topic>.md
    └── ATTRIBUTION.md # Optional deeper credit file for adapted references
```

Skills are also distributed as `<skill-name>.skill` bundles (zipped) at the
repository root for drop-in installation.

<!-- §4 — Installation -->
## Installation

### Direct clone

Clone into any of the supported agent skill directories:

```sh
# Claude Code
git clone git@github.com:Spacecraft-Software/Construct.git ~/.claude/skills

# Gemini CLI
git clone git@github.com:Spacecraft-Software/Construct.git ~/.gemini/skills

# Codex
git clone git@github.com:Spacecraft-Software/Construct.git ~/.codex/skills

# Grok
git clone git@github.com:Spacecraft-Software/Construct.git ~/.grok/skills
```

The SSH remote is configured to work with
[Gitway](https://github.com/Spacecraft-Software/Gitway), Spacecraft Software's pinned-host-key
SSH transport for Git.

### Nix flake (Home Manager)

The repository is a Nix flake. Add it as an input and import the Home Manager
module:

```nix
{
  inputs.construct.url = "github:Spacecraft-Software/Construct";

  outputs = { self, nixpkgs, home-manager, construct, ... }: {
    homeConfigurations."you" = home-manager.lib.homeManagerConfiguration {
      pkgs = nixpkgs.legacyPackages.x86_64-linux;
      modules = [
        construct.homeManagerModules.default
        {
          spacecraft.construct.enable = true;       # cross-platform skills
          spacecraft.construct.enableGrok = true;   # Grok skills
        }
      ];
    };
  };
}
```

With `enable`, all cross-platform skills are installed to `~/.agents/skills/`
— the canonical hub, which most agents (Codex, Gemini CLI, Goose, Kimi,
OpenCode, Kilo, Mimo, Cursor, Grok, Copilot, Orca) read directly. Agents that
only read their own directory are listed in `spacecraft.construct.agentPaths`,
each entry a home-relative path with a `mode`:

- `"per-skill"` — the directory becomes a real directory holding one symlink
  per skill, drawn by the hub's own renderer. The renderer makes, re-points
  and prunes only its own links (those into the hub's source, the Nix store or
  the pointer); a real entry or a foreign symlink on a skill's name — a Vercel
  `skills add` link, a user's override — is reported and left as found, so
  anything the agent writes there stays private to it. A regular file or a
  foreign symlink at the path itself skips that entry with a note; the
  activation carries on. This is the mode for Claude Code (`.claude/skills`),
  Kiro CLI (`.kiro/skills`), Qwen Code (`.qwen/skills`) and Antigravity
  (`.gemini/config/skills`).
- `"none"` — for an agent that reads the hub itself; the module only removes a
  hub symlink it left there in an earlier generation.
- `"dir-symlink"` — the default, and what a bare string means, kept for
  compatibility: one directory symlink to the hub. Discouraged, because
  whatever the agent writes under its own skills directory then lands in the
  shared hub. A real directory, a file, or a symlink the module did not make
  at the path is reported and left alone. The module's default list
  (`.agent/skills`, `.claude/skills`, `.ai/skills`, `.gemini/skills`,
  `.codex/skills`) still uses it, so an existing configuration is unchanged.

A trailing `/` on a path is stripped; an absolute path, an empty one, or a
path listed twice fails evaluation with a message naming the entry.

With `enableGrok`, Grok-specific skills (from [`grok-skills/`](grok-skills/))
install to `~/.grok/skills/` — kept separate because Grok's bundle format is
flat (no enclosing skill-name directory) and is not interchangeable with the
Claude/Gemini/Codex layout.

To pick up the latest commit, run `nix flake update construct` in the consumer
flake and rebuild.

Individual skills are also exposed as packages — e.g.
`nix build github:Spacecraft-Software/Construct#spacecraft-steelbore-standard` produces
a `result/` directory with that skill's contents.

The `ohmyrust` and `ohmygo` skills each drive their own command-line tool,
packaged here from the pinned upstream forks:
`nix profile install github:Spacecraft-Software/Construct#ohmyrust-cli` (or
`#ohmygo-cli`). The Home Manager module does not install them.

### Grok skills

Skills authored for the Grok agent platform live in
[`grok-skills/`](grok-skills/) with their own catalog. The bundle layout
differs (flat zip root); see the section's README for details.

### Android skills

Google's official **[Android skills](https://github.com/android/skills)** are
vendored verbatim (Apache-2.0, © Google LLC) under
[`android-skills/`](android-skills/) with their own catalog. They use the same
open-standard `SKILL.md` format, so `spacecraft.construct.enableAndroid = true`
merges them into the canonical `~/.agents/skills/` tree alongside the
cross-platform skills. They are not first-party skills, so they are kept out of
the §2 catalog above and ship no `.zip`/`.skill` bundles (Google's `android`
CLI installs them from upstream). See the section's README for provenance and
the upstream→vendored path mapping.

### Orca skills

Three skills from **[Orca](https://github.com/stablyai/orca)** — `computer-use`,
`orca-cli`, `orchestration` — are vendored verbatim (MIT, © Lovecast Inc.) under
[`orca-skills/`](orca-skills/). They are third-party, so they stay out of the §2
catalog above.

They are **opt-in** (`spacecraft.construct.enableOrca = true`) and should stay
off wherever the Orca app is installed: Orca installs and updates its own
copies, and its updater rejects a copy served from the Nix store — store files
are hardlinked (`nlink != 1`) and read-only, both of which it refuses to
verify, so it reports every such skill as `Unrecognized` no matter how exactly
the bytes match. Pair `enableOrca = false` with
`spacecraft.construct.perSkillLinks.enable = true`, which renders
`~/.agents/skills` as a real directory so Orca has somewhere writable to own
them. Turn `enableOrca` on where nothing else provides these skills;
`packages.skills-with-orca` builds that tree.

### BrowserOS neo skills

[`neo-skills/`](neo-skills/) keeps a version-controlled copy of the skills
BrowserOS neo saves (`neo-<name>`, such as `neo-construct-skill-upload`).
They drive neo's browser tools, so they are **local-only**: never built,
released or uploaded to a web platform, and outside the §2 catalog. They
are **opt-in** for local agents (`spacecraft.construct.enableNeo = true`,
`packages.skills-with-neo`); leave that off where neo saved them, since neo
installs its own copies there.

### Perplexity skills

Perplexity caps an uploaded skill zip at **100 files**, which the
reference-heavy [`spacecraft-cli-preference`](spacecraft-cli-preference/) (110
per-tool files) exceeds. [`perplexity-skills/`](perplexity-skills/) holds a
**generated** consolidated bundle for it — the per-tool references merged into a
handful of category files, same nested layout — produced by
`construct skill build --target perplexity` from the canonical skill and the
map in `perplexity-skills/categories.toml`. It is a format variant of
an existing skill (like the Grok bundles), not a new first-party skill, so it is
kept out of the §2 catalog above. See the section's README for the
regeneration contract.

<!-- §5 — Contributing / standards -->
## Standards

All skills in this repository are expected to conform to
[The Steelbore Standard](spacecraft-steelbore-standard/) — including:

- **§4** SPDX/REUSE-compliant licensing (§4.3): two-tag headers / `REUSE.toml`, a
  `LICENSES/` directory, `reuse lint`-clean. Skills are GPL-3.0-or-later (§4.1.1);
  third-party-derived skills preserve their upstream license (§4.2).
- **§14** ISO 8601 dates throughout.
- Functional naming (no codenames for skill IDs).

<!-- §6 — License -->
## License

This repository follows the [REUSE specification](https://reuse.software) — see
`REUSE.toml` and the `LICENSES/` directory; run `reuse lint` to verify. Per Standard
§4.1.1, skills are **GPL-3.0-or-later** by default; third-party-derived skills keep
their upstream license (e.g. `microsoft-rust-guidelines` is MIT, `gnu-coding-standards`
is GFDL-1.3-or-later). The published Standard *document* is CC-BY-SA-4.0, but the
`spacecraft-steelbore-standard` *skill* here is GPL-3.0-or-later.

---

*─── Forged in Spacecraft Software ───*
