# Backend: Qwen Code (QwenCloud Token Plan, Alibaba Coding Plan)

Back to [`../SKILL.md`](../SKILL.md). Used only when the user names Qwen,
Qwen Code or a Qwen model for this request. Qwen Code is Alibaba's coding
agent CLI, `qwen`: it reads the tree, edits files and runs commands. Its free
Qwen OAuth tier ended on 2026-04-15, so it runs on one of these keys:

| Plan | Key (prefix) | Environment variable Qwen Code reads | Run by the orchestrator |
|------|--------------|--------------------------------------|-------------------------|
| QwenCloud Token Plan (Individual: Lite, Essential, Standard, Pro; Team) | `sk-sp-` | `QWENCLOUD_TOKEN_PLAN_API_KEY` | **Yes, inside a session the user is driving** |
| Alibaba Model Studio Coding Plan (legacy) | `sk-sp-` | `BAILIAN_CODING_PLAN_API_KEY` | **No**: hand-off only |
| A pay-as-you-go API key (QwenCloud or Model Studio) | `sk-` / `sk-ws-` | `QWENCLOUD_API_KEY`, or the provider set in `~/.qwen/settings.json` | Yes, billed per token |

**Token Plan.** Its usage policy limits the plan to interactive use inside
coding and agent tools, and says that models reached through a tool's
extension mechanism (a Skill, a Slash Command or an Agent) by calls
*initiated interactively within a tool* are normal use. An orchestrator that
runs `qwen -p` because the user asked it, in this session, to delegate to
Qwen is that case. What the policy forbids is unattended use: automation
scripts, application backends and non-interactive batch calls, where
breaking it can suspend the subscription or ban the key. So, on a Token Plan
key:

- **The orchestrator may run `qwen -p` itself** (*Headless*, below), but only
  while the user is driving this session and asked for Qwen in it.
- **Never from anything unattended**: a git hook, cron or a scheduled task,
  CI, a watcher, a loop that outlives the user's turn, or a session nobody is
  in. Those runs are hand-offs, or they do not happen.
- **Concurrency follows the plan tier.** Individual Lite allows 1–2 agents at
  once and Essential 2–3; run Qwen delegates one at a time unless the user
  says their tier allows more. Never fan out parallel Qwen reviewers on Lite.
- Credits run out with a hard stop (an HTTP 429), not a bill; report it and
  do not retry in a loop. Prefer reviewing a diff or a few directories over
  a whole repository, since large contexts spend credits fast.

**Coding Plan (legacy).** Its terms lack the extension-mechanism wording
and forbid non-interactive calls outright, so the orchestrator never runs
`qwen` on it: the user runs Qwen Code (*Hand-off*, below).

**Pay-as-you-go key.** Headless runs only after the user has said that this
key may be billed for the request.

The Qwen consumer plans (Go and up, at chat.qwen.ai) give no key for Qwen
Code. Their cloud agent, Qwen Coder, is a separate backend:
[`backend-qwen-coder.md`](backend-qwen-coder.md).

## Reachability (§0.2)

- `qwen --version` succeeds. Ask the user which plan their Qwen Code is signed
  in with, unless they already said in this request; never read
  `~/.qwen/settings.json` or the environment for a key, and never print,
  store or pass one in argv.
- If no key is set up, stop and ask the user to run `/auth` in Qwen Code
  themselves.

## Data use (§0.3)

The plans run in Alibaba Cloud's regions (the Token Plan in Singapore), so
prompts and outputs leave the user's country, and the plans' pages do not say
whether they are used for training. On a non-public repository, Qwen gets the
code only after the user has cleared it for this account.

## Hand-off (Coding Plan, or whenever the user prefers to drive)

1. Prepare the clean checkout or worktree exactly as §4 says, and record
   `$branch`, `$base` and `$remote`.
2. Write the brief from [`task-brief.md`](task-brief.md) to a file outside the
   tree (the scratch directory), and give the user its path, the checkout to
   run in, and the line to start with, for example
   `cd <checkout> && qwen --approval-mode auto-edit`, then paste the brief.
   Ask them not to approve any `git` or `gh` command it proposes.
3. Wait for the user to say Qwen Code is done. Then run every §4 step, as for
   any other delegate: the result is checked, not trusted.

For a review, the user starts Qwen Code read-only with
`qwen --approval-mode plan`, in a clean tree, and gives it the review
instruction from the Poe reference and the output of `git diff <base>`.
Afterwards check `git status --porcelain --untracked-files=all`: anything it
changed rejects the review and is reverted as §4 step 2 says. Triage what the
user pastes back as §7 says.

## Headless: `qwen -p` (Token Plan in a session the user drives, or pay-as-you-go)

Run from the checkout (or worktree, §6) that §4 recorded:

```sh
cd <checkout> && qwen -p "$(cat <scratch>/brief-<task>.txt)" \
  --approval-mode auto-edit --sandbox \
  --exclude-tools agent --max-wall-time 20m \
  --output-format json > <scratch>/qwen-<task>.json
jq -r '.[] | select(.type == "result") | .is_error, .result' \
  <scratch>/qwen-<task>.json
```

- `auto-edit` approves file edits but not shell commands, so the delegate
  cannot run the CHECK itself; the orchestrator runs it in §4, as for Poe. Never pass
  `--yolo` or `--approval-mode yolo`: it runs every shell command, `git`
  included, with the host's privileges.
- `--sandbox` runs shell, write and edit tools in the sandbox image; where no
  sandbox runtime is available, say so rather than dropping the flag.
- Leave `-m` out unless the user named a model.
- `is_error: true`, exit `53` (turn limit) or `55` (budget) is a failed run.
- A task that needs more than `--max-wall-time` is two tasks.

## Reviewing headless (Token Plan in a session the user drives, or pay-as-you-go)

A read-only second opinion on the finished change, run by the orchestrator:

```sh
cd <checkout> && git diff <base> > <scratch>/review.diff && \
  qwen -p "$(cat <scratch>/review.txt)" --approval-mode plan \
  --max-wall-time 15m --output-format json > <scratch>/qwen-review.json
```

`review.txt` holds the review instruction from the Poe reference and points
at `<scratch>/review.diff`; review the diff and the files it touches, not the
whole repository. `plan` mode gives it no edit or shell tools. Check
`git status --porcelain --untracked-files=all` afterwards: anything it changed
rejects the review and is reverted as §4 step 2 says. Triage the findings as
§7 says.

## Report fields

Provider `Alibaba Cloud` (`QwenCloud` or `Model Studio`, as the plan says),
harness `Qwen Code`, and for a hand-off `Qwen Code (driven by the user)`;
model as the run reported it.
