---
name: spacecraft-tldr-summary
description: >
  Report a finished task as its result, not its log, and track project progress. Load it
  before the final reply of any turn: every turn that hands control back to the user ends
  with a two-line TL;DR block. Load it before you report on a task that changed files, made
  an artifact, or ran a check; when you work from a PRD, PLAN, TODO, or multi-step plan,
  for the progress block with one bar per milestone; when you write or edit PRD.md,
  PLAN.md, or TODO.md; and when the user asks what happened, to catch up, or for status,
  a summary, or a TL;DR. It holds the detailed reporting format.
  Also called tldr.
license: GPL-3.0-or-later
maintainer: Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
website: https://Construct.SpacecraftSoftware.org/
metadata:
  spdx: "SPDX-License-Identifier: GPL-3.0-or-later"
  author: "Mohamed Hammad & Spacecraft Software"
  version: "1.0.0"
  short-description: "Report results, progress bars, and a two-line TL;DR"
---

# Reports, progress, and the closing TL;DR

The Steelbore Standard §17 only prefers that a turn end with a short checklist
and a brief summary. This skill is a more detailed format. When it is loaded,
follow its progress block, closing TL;DR, and tracking-document format. The
other sections are guidance.

## Order of the final reply

1. The result.
2. The details that the user needs.
3. The progress block, when the task follows a plan.
4. The TL;DR block. Put nothing after it.

## Write the report

- Start with the result: what the task made, changed, or decided.
- Fit the length to the task. A small task needs a few lines.
- Give the outcomes that matter. Keep exact paths, commands, names, and error
  strings. Link commits, pull requests, and files.
- State what you checked and what you did not check. Do not call work done,
  fixed, or passing without fresh output that shows it.
- State what needs the user now, or that nothing does.
- Leave out the story of the tool calls. Do not explain your plan or your
  reasons unless the user asks.
- Do not repeat a diff or output that the user already saw, except as evidence.
- Replace each secret in a command or an error with a placeholder.
- Use prose for a few outcomes. Use bullets or a table when the user must scan
  several separate items.
- Add at most one small visual, such as a file tree or a flow. Use it only for
  a new structure that prose would only list.
- Never invent progress. If the task made nothing, say so.
- Use short sentences and common words. When the
  `spacecraft-simplified-english` skill is installed, follow it.

## Progress block

Use it when the task follows a PRD, a plan, or several steps. Give it at the
start, after each logical component or milestone, and in the final reply.

```
Project: Operator

M0:   [████████████████████] 100%   Foundation: not needed
M1:   [████████████████░░░░]  80%   Daily-driver shell
MVP:  [██████████████░░░░░░]  70%   Operator v0.1
```

Before you write a block, or a `PRD.md`, `PLAN.md`, or `TODO.md` file, read
[references/progress-tracking.md](references/progress-tracking.md). It holds the
row order, the bar geometry, the counting rules, and the file format.

## Closing TL;DR

Every turn that hands control back to the user ends with a TL;DR block: work
finished, work stopped, or a question that blocks progress.
The block is **exactly two lines**, and the first starts with `TL;DR:`.

| Outcome | Second line |
|---------|-------------|
| Work complete | A plain statement that the work is finished, such as `Job is done.` No question mark. |
| Input required | Ends with a **question mark**. The question is the decision that the user must make: named, answerable in one word or one sentence. "Let me know how you want to proceed?" does not qualify. |

A turn that stops without a question mark says that nothing waits for the user.

```
TL;DR: The build is fixed and all tests pass.
Job is done.
```

```
TL;DR: I can rename the module, but two projects still import the old name.
Should I update those imports too?
```

Rules:

- Use short, common words and short sentences. Keep jargon, unexplained
  abbreviations, section numbers, identifiers, and file paths out of the two
  lines. A reader who skipped the whole turn must still understand them.
- Write `Job is done` only when the work is finished and checked. Partly done
  work says what remains.
- The block never replaces the report, the caveats, or the progress block.

## Catch-up

When the user asks what happened since their last message, or asks to catch up,
follow [references/catch-up.md](references/catch-up.md).
