# Backend: Meta Muse Code (`muse`, Muse subscription)

Back to [`../SKILL.md`](../SKILL.md). Used only when the user names Muse,
Muse Code or a Muse model for this request. Muse Code is Meta's coding agent
CLI, `muse`: it reads the tree, edits files and runs commands, so every run
goes through the whole of §4. It runs on the user's Muse subscription
(`muse usage` shows the allowance). The `oc-muse` subagent is a different
route to a Muse model, through OpenCode Go's *Contributor* tier, and is
governed by the OpenCode Go reference, not this one.

Flags change between releases. Before the first run of a session, confirm the
ones below with `muse exec --help`, and follow the help text where it differs.
They were read from Muse Code 1.5.1 on 2026-12-19.

## Reachability (§0.2)

- `muse --version` succeeds, and a one-line smoke test answers:
  `muse exec --contributor-mode off 'Say ok.'`. Headless runs use the
  credentials an interactive `muse login` stored. If they are missing or
  expired, stop and ask the user to run `muse login` themselves; never sign in
  for them, and never pass a key with `--api-key-stdin` unless the user asks
  for API billing.
- Whether the subscription allows scripted `muse exec` runs is the plan's
  terms, not this file's. The CLI ships `exec` as its own headless command,
  but if the user has not said that headless use is fine on their plan, ask
  once (see *Asking the user*): run headless, or hand off (*Hand-off*, below).

## Data use (§0.3)

Muse Code has a **contributor mode**: while it is on, the session's content
may be used to improve Meta's products, which includes training. It is a
per-account setting shown at startup, and `--contributor-mode off` turns it
off for one run without saving anything.

- **Every run the orchestrator starts passes `--contributor-mode off`**,
  whatever the repository's visibility, unless the user has said in this
  request that this repository may be shared with Meta. The flag is cheap and
  the setting is easy to have left on.
- On a non-public repository, a hand-off (where the user runs Muse) goes ahead
  only once the user has said contributor mode is off in their session.

## Permissions

Muse's approval and sandbox are **on by default**, which is what makes a
headless run safe to start. Keep both:

- Never pass `--yolo`, `--disable-sandbox` or `--trust-workspace`. `--yolo`
  turns off approval *and* the sandbox; `--trust-workspace` loads the
  repository's own skills and rules into the delegate, which the brief
  already covers.
- `--approval-mode never` stops it from waiting on prompts that nobody will
  answer; the sandbox still bounds what it can reach. Leave
  `--sandbox-network` at its default (`proxy-only`).
- `--disable-request-user-input` keeps it from stalling on a question.
- There is no deny-rule flag for commands, so the brief's ban on `git` and
  `gh` rests on the sandbox and on §4's branch, `HEAD` and remote checks
  afterwards, which always run.

Never edit the user's Muse settings or permission profiles. When a task needs
more than the flags give, propose the narrowest change and let the user make
it.

## Writing code: `muse exec`

Run from the checkout (or worktree, §6) that §4 recorded, with the brief from
[`task-brief.md`](task-brief.md):

```sh
cd <checkout> && timeout 20m muse exec \
  --prompt-file <scratch>/brief-<task>.txt \
  --workspace <checkout> --contributor-mode off \
  --approval-mode never --disable-request-user-input \
  --no-session-log --json > <scratch>/muse-<task>.jsonl
```

- Do not pass `-w` / `--worktree`: §4 and §6 own worktrees, so the run must
  write where the orchestrator recorded `$base`.
- Leave `--model` out unless the user named a model; `muse exec
  --list-models` lists what the account can use. A model the user named that
  the run rejects is reported, not swapped for another.
- `--reasoning-effort` only when the user named one; otherwise the model's
  own default applies.
- `--json` writes one JSON event per line. The final message is the
  `payload.text` of the `run.terminal.completed` event, and
  `payload.terminal` is `completed` on success:
  `jq -r 'select(.payload_type == "run.terminal.completed") | .payload.terminal, .payload.text' <scratch>/muse-<task>.jsonl`.
- A task that needs more than the timeout is two tasks.

## Hand-off

When the user prefers to drive it, or headless use is not cleared:

1. Prepare the clean checkout or worktree exactly as §4 says, and record
   `$branch`, `$base` and `$remote`.
2. Write the brief to a file outside the tree (the scratch directory), and
   give the user its path, the checkout, and the line to start with:
   `cd <checkout> && muse --contributor-mode off`, then paste the brief.
   Ask them not to approve any `git` or `gh` command it proposes.
3. Wait for the user to say Muse is done. Then run every §4 step.

## Reviewing

`muse exec` with the review instruction from the Poe reference and
`git diff <base>` in the prompt, with writes and the shell turned off:

```sh
cd <checkout> && muse exec --prompt-file <scratch>/review.txt \
  --workspace <checkout> --contributor-mode off \
  --disable-write --disable-shell --disable-request-user-input \
  --no-session-log --json > <scratch>/muse-review.jsonl
```

Run it in a clean tree and check `git status --porcelain
--untracked-files=all` afterwards: anything it changed rejects the review and
is reverted as §4 step 2 says. Triage the findings as §7 says.

## Errors

- An authentication error: the stored login expired. Stop and ask the user to
  run `muse login`.
- An allowance error: the subscription's window is spent. Report it with the
  reset time the CLI printed (`muse usage` shows it); do not switch to an API
  key on your own.

## Report fields

Provider `Meta`, harness `Muse Code CLI` (and for a hand-off
`Muse Code (driven by the user)`), model and effort as the run reported them,
and contributor mode `off`.
