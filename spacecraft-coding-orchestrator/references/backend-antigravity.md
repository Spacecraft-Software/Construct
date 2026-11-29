# Backend: Google Antigravity (`agy`, IDE, Desktop)

Back to [`../SKILL.md`](../SKILL.md). Used only when the user names
Antigravity, `agy` or a model through it. There are two ways in:

- **`agy` headless**, which the orchestrator drives like any other delegate:
  as a coder (*Writing code*) or as a read-only reviewer (*Reviewing*);
- **the Antigravity IDE or Desktop app**, which the user drives and the orchestrator
  checks (*IDE and Desktop*, further down).

Flags and models change between releases. Before the first run of a session,
confirm the flags below with `agy --help` and the models with `agy models`,
and follow what the machine prints where it differs from this file.
Google's documentation is at <https://antigravity.google/docs/cli/headless/>
(headless runs), <https://antigravity.google/docs/models/> (models and plans)
and <https://antigravity.google/docs/permissions?tab=cli> (permission rules).

## Reachability (§0.2)

- `agy --version` succeeds. Headless runs use the credentials cached by an
  interactive `agy` sign-in (browser OAuth; over SSH it prints a URL and takes
  a pasted code). A run that is not signed in exits with
  `authentication required`. Never sign in for the user: stop and ask them to
  run `agy` once themselves.
- **Never switch it to an API key.** Setting `"modelProvider": "gemini"` in
  the settings file with `GEMINI_API_KEY` exported moves `agy` off the
  subscription to the metered Gemini API. Never set either. If the user's
  settings already carry `modelProvider`, say so before the first run, because
  quota and data terms then follow the API, not the plan.
- `agy models` lists the slugs the account can use, one per line with its
  display name. Pick from that list, never from memory; `--model` with an
  unknown slug exits `1` rather than falling back.

## Models

The slug carries the effort (`gemini-4-carbon-high`), so pick the effort by
picking the slug and leave `--effort` out. The list below is what an
`agy models` on a paid Google AI Pro account printed on 2026-11-29, with what
Google positions each family for. It is a map, not the authority: a slug not
in today's `agy models` is not used, whatever this table says.

| Family (slugs) | Positioned for | Use here |
|----------------|----------------|----------|
| Gemini 4 Carbon (`gemini-4-carbon-low` / `-medium` / `-high`) | Google's strongest model for long software-engineering work and cybersecurity; "cybersecurity auditing, and adversarial verification" | **Detailed reviewer**: security-relevant diffs and any review the user asks to be thorough; hard coding tasks. Spends quota fast, so not the default |
| Gemini 4 Neon (`gemini-4-neon-low` / `-medium` / `-high` / `-xhigh`) | Antigravity's default model; maximum reasoning on a single model | Coder for hard multi-file work; second reviewer when Carbon is out of quota |
| Gemini 4 Hydrogen (`gemini-4-hydrogen-low` / `-medium` / `-high` / `-xhigh`) | Fast, cheap everyday execution (dependency upgrades, boilerplate, tests, docs); on every plan | Coder for routine tasks; **the default reviewer** (`gemini-4-hydrogen-medium`) |
| Orchestrator (`gemini-pro-orchestrator` = Carbon planner, `gemini-pro-orchestrator-neon`) | A Gemini 4 planner driving Hydrogen executors; Google's recommended default for feature work and multi-file debugging. Fixed reasoning budget: `--effort` does not apply | Coder for a whole feature-sized task only. Never a reviewer: a read-only review gains nothing from a planner and spends both models' quota |
| Claude Opus 5.5, Claude Sonnet 5.5 (`claude-opus-5-5-*`, `claude-sonnet-5-5-*`, `-low` / `-medium` / `-high`) | Anthropic's models on Antigravity's separate "Claude and GPT models" quota; paid Pro (not trials) and Ultra | Claude family (§7): a reviewer only for work no Claude model wrote, and never while a Claude model orchestrates and wants a second family |

Not used, even when `agy models` still lists them: **Gemini 4 Argon**
(`gemini-4-argon-*`, `gemini-pro-orchestrator-argon`) and **Gemini 3.8 Flash**
(`gemini-3.8-flash-*`), which Google removes on 2026-11-30, and
**GPT-OSS 120B**, which leaves on the same date. A user who names one of them
is told it is being retired and offered the row above that fits the task.

## Data use (§0.3)

On a personal Google account (Free, Google AI Plus, Pro, Ultra) Antigravity
runs under its own terms (<https://antigravity.google/terms>): Google uses
interactions to improve its products and models, Google staff and contractors
may read them, the terms ask users not to submit confidential information, and
the opt-out is a setting in the app. Turning telemetry off does not stop the
data being used to provide the service. A Claude model run through Antigravity
also falls under Anthropic's commercial terms. Accounts under Gemini Enterprise
or Google Workspace follow the terms their administrator accepted instead.

So on a non-public repository, Antigravity gets the code only after the user
has cleared it for this account, as §0.3 says, and the clearance covers the
account, not one model.

## Quota

Quota is per plan, not per call: a five-hour allowance that refills until a
weekly limit is reached (Free and Google AI Plus refill weekly only), with
**separate meters for Gemini models and for Claude and GPT models**. Google
publishes no numbers; usage counts work done, so a long agentic run costs more
than a short one. `agy` shows the meters under `/usage` (alias `/quota`) in an
interactive session.

- Above the quota, Pro and Ultra can spend purchased AI credits when the
  user's **AI Credit Overages** setting is "Always". Never change that
  setting; when a run would draw on credits, say so first.
- A quota or rate-limit error stops that backend for the session: report it and
  skip it (§7), never retry in a loop. Moving from a Gemini model to a Claude one
  (a different meter) is a fallback, and needs the user's say (§5).
- Google Workspace accounts get no Antigravity plan quota.

## Permissions

A headless run that needs a tool it was not approved for is **soft-denied**:
the run continues, still exits `0` and still reports `"status": "SUCCESS"`,
with a notice on stderr and the denied tools in a `denied_actions` array in
the JSON output. A run with a non-empty `denied_actions`, or one that changed
nothing and printed that notice, failed on permissions, not on the task; say
so instead of counting it as an attempt.

**Always pass `--mode`.** Without it, and without an `agentMode` in the
user's settings, a headless run starts in `auto`, which lets commands run in
the terminal sandbox without asking. The modes are `plan` (read-only
investigation, then an outline), `accept-edits` (workspace edits approved,
commands asked) and `auto`. Explicit rules and `--dangerously-skip-permissions`
override every mode.

Pre-approval lives in the user's `~/.gemini/antigravity-cli/settings.json`
under `permissions`, as `action(target)` rules in `allow`, `ask` and `deny`
lists (deny wins over ask, ask over allow). The actions are `read_file`,
`write_file`, `read_url`, `execute_url`, `download_url`, `command` and `mcp`.
That is the user's configuration: never edit it yourself. When it lacks what a
task needs, propose the narrowest rules and let the user add them, for
example:

```json
{
  "permissions": {
    "allow": [
      "write_file(src/)",
      "command(regex:cargo (build|test|clippy|fmt)( .*)?)"
    ],
    "deny": [
      "write_file(.git/)",
      "command(git)",
      "command(gh)"
    ]
  }
}
```

Never propose an allow rule that lets it run `git` or `gh` (that is how a
delegate commits or pushes), and never pass `--dangerously-skip-permissions`.

## Writing code: `agy -p`

Run from the checkout (or worktree, §6) that §4 recorded, with the brief from
[`task-brief.md`](task-brief.md):

```sh
cd <checkout> && agy -p "$(cat <scratch>/brief-<task>.txt)" \
  --model <slug> --mode accept-edits --sandbox \
  --output-format json --print-timeout 15m \
  > <scratch>/agy-<task>.json
jq -r '.status, .response' <scratch>/agy-<task>.json
```

- Use the slug the user named; otherwise pick one from *Models* by the task
  and say which in the plan.
- `accept-edits` lets it edit the workspace and asks for every command, so
  only the commands the user's `allow` rules cover run (the gate commands, if
  they added them). Use `auto` only when the user asked for it.
- `--sandbox` turns on the terminal sandbox, which is off by default.
- Anything but `"status": "SUCCESS"` is a failed run; the reason is in
  `.error` and on stderr.
- A task that needs more than `--print-timeout` is two tasks.

## Reviewing

A review is a read-only run in plan mode on the finished change, with the
review instruction from the Poe reference and the diff in the prompt. Run it
from the clean checkout and give it a schema so the findings come back as
data. The prompt opens by forbidding tools: even with the whole diff in the
prompt, a model in plan mode may reach for a shell command, which a headless
run cannot approve, and it then stops with no answer (seen on 2026-11-29 with
`gemini-4-hydrogen-medium`; the same run with the line below returned a real
review):

```sh
cd <checkout>
git diff <base> > <scratch>/review-<task>.diff
agy -p "Do not call any tools (no shell, no file reads); answer from the diff below alone.

$(cat <scratch>/review-instruction.txt)

Repository rules that apply: <quoted rules>

$(cat <scratch>/review-<task>.diff)" \
  --model <slug> --mode plan --sandbox \
  --output-format json --json-schema <scratch>/review-schema.json \
  --print-timeout 15m > <scratch>/agy-review-<task>.json
jq '.status, .denied_actions, .response, .structured_output' <scratch>/agy-review-<task>.json
git status --porcelain   # must print nothing
```

with `review-schema.json`:

```json
{
  "type": "object",
  "properties": {
    "findings": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "file": { "type": "string" },
          "line": { "type": "integer" },
          "severity": { "enum": ["critical", "major", "minor"] },
          "defect": { "type": "string" },
          "why": { "type": "string" }
        },
        "required": ["file", "defect", "why"]
      }
    }
  },
  "required": ["findings"]
}
```

- **Which model.** The one the user named. Otherwise, from today's
  `agy models`: **`gemini-4-hydrogen-medium` is the default** for every
  review, because it goes far on a Pro plan's quota. Carbon is the ideal model
  for detailed reviews but uses quota quickly, so it runs only when it is
  needed: `gemini-4-carbon-high` when the diff is security-relevant (the list
  in §7), and `gemini-4-carbon-medium` when the user asks for a detailed or
  thorough review. A security-relevant diff gets the Carbon pass even after a
  Hydrogen one has come back clean.
- **Which family.** A Gemini model never reviews work a Gemini model wrote, and
  agy's Claude models never review work a Claude model wrote (§7). The family
  is the model's, not the harness's: Claude Opus 5.5 through `agy` is still
  Claude.
- **Read-only is checked, not assumed.** Plan mode investigates with
  read-only tools, but the documentation does not promise that it blocks
  every write in a headless run. Never add write or command rules for a
  review, and run `git status --porcelain` afterwards: anything it prints
  means the run touched the tree. Discard those changes (§4's rollback) and
  report the review as failed.
- **Size.** Linux caps one argument at 128 KiB. Keep each prompt under about
  100 KB; split a larger diff by file and run one review per part.
- **A failed review can still say `SUCCESS`.** A `"status"` other than
  `"SUCCESS"`, a non-empty `denied_actions`, an empty `response`, or a missing
  `structured_output` is a failed review, whatever the exit code: report it,
  and do not re-run it in a loop. An empty `findings` array from a run that
  passed these checks is a clean review, and one pass from the default model
  is a second opinion, not proof. Triage the findings
  as §7 says.

## IDE and Desktop

The orchestrator cannot drive the Antigravity IDE or the Desktop app. When the user
wants a task done there:

1. Prepare the clean checkout or worktree exactly as §4 says, and record
   `$branch`, `$base` and `$remote`.
2. Write the brief to a file outside the tree (the scratch directory), and
   give the user its path and the worktree to open.
3. Wait for the user to say the agent is done. Then run every §4 step, as for
   any other delegate: the IDE agent's result is checked, not trusted.

## Report fields

Provider `Google` (it serves the Claude models too), harness
`Antigravity CLI`, `Antigravity IDE` or `Antigravity Desktop`, model the slug
used (which carries the effort), and `review` or `code` for the run's role.
