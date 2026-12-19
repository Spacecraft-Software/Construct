# Backend: Xiaomi MiMo Code (`mimo`)

Back to [`../SKILL.md`](../SKILL.md). Used only when the user names MiMo,
MiMo Code or a MiMo model for this request. MiMo Code is Xiaomi's coding
agent CLI, `mimo`, a fork of OpenCode (MIT): it reads the tree, edits files
and runs commands, so every run goes through the whole of §4. It signs in to
the Xiaomi MiMo Platform by OAuth, and can also drive other providers
(ChatGPT through Codex OAuth, catalogue providers by key); this backend is the
MiMo Platform route. A MiMo model reached another way is that route's backend.

This reference was written from the project's README on 2026-12-19, without a
`mimo` binary to check it against. Before the first run of a session, read
`mimo --help` and `mimo run --help`, and follow the help text wherever it
differs from what is below.

## Reachability (§0.2)

- `mimo` is on `PATH` (`mimo --help` succeeds). Credentials live in
  `~/.local/share/mimocode/auth.json`; never read, print or copy that file.
  If the user is not signed in, stop and ask them to sign in from `mimo`
  themselves.
- Ask the user which plan their MiMo Code is signed in with, unless they
  already said in this request.

## Data use (§0.3)

The README states no training, retention or privacy terms for the MiMo
Platform; those are in the MiMo Terms of Service. On a non-public repository,
MiMo gets the code only after the user has cleared it for this account.

## Hand-off (the default)

The terms on scripted use of a MiMo plan are not stated in the README, so the
orchestrator does not run `mimo` itself until the user has said that headless
use is allowed on their plan. Until then:

1. Prepare the clean checkout or worktree exactly as §4 says, and record
   `$branch`, `$base` and `$remote`.
2. Write the brief from [`task-brief.md`](task-brief.md) to a file outside the
   tree (the scratch directory), and give the user its path, the checkout,
   and the line to start with, `cd <checkout> && mimo`, then paste the brief.
   Ask them not to approve any `git` or `gh` command it proposes.
3. Wait for the user to say MiMo Code is done. Then run every §4 step.

For a review, the user switches to the read-only `plan` agent (`Tab` in the
TUI) in a clean tree and gives it the review instruction from the Poe
reference and the output of `git diff <base>`. Afterwards check
`git status --porcelain --untracked-files=all`: anything it changed rejects
the review and is reverted as §4 step 2 says.

## Headless: `mimo run` (only once the user has cleared it)

`mimo run "<prompt>"` runs one task without the TUI. Its only documented way
to skip permission prompts is `--dangerously-skip-permissions` (or
`MIMOCODE_DANGEROUSLY_SKIP_PERMISSIONS=1`), which grants every tool
everything that is not explicitly denied, and the README itself confines it to
containers, sandboxes and CI. So:

- **Never pass it on the user's host.** Run headless only in a disposable
  container or VM holding nothing but the worktree; when there is none, hand
  off instead.
- Inside one, deny `git` and `gh` in the run's own project config
  (`.mimocode/mimocode.jsonc` in the container's copy, never the user's
  global `~/.config/mimocode/`): explicit `deny` rules still block under the
  flag. §4's branch, `HEAD` and remote checks run afterwards regardless.
- Leave the model unset unless the user named one; `mimo models` lists what
  the account offers.
- Wrap it in `timeout 20m`; a task that needs more is two tasks.

## Report fields

Provider `Xiaomi` (`MiMo Platform`), harness `MiMo Code CLI`, and for a
hand-off `MiMo Code (driven by the user)`; model as the run reported it.
