---
name: tasks-todo-checklist
description: >
  Keeps a single, evidence-backed task checklist for the whole conversation and
  shows it at the top of every response while multi-step work is in progress.
  Manual only: runs when the user calls it with `/tasks-todo-checklist`, never
  on its own. A task is ticked only once its result has been checked and the
  evidence is named on the same line; a task that cannot be finished is marked
  blocked with the reason, never dropped or quietly reworded. The work is not
  complete until every item is ticked or blocked with a reason the user can act
  on. Sits beside the progress block and closing TL;DR of
  spacecraft-tldr-summary, never replacing either.
disable-model-invocation: true
license: GPL-3.0-or-later
maintainer: Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
website: https://Construct.SpacecraftSoftware.org/
metadata:
  spdx: "SPDX-License-Identifier: GPL-3.0-or-later"
  author: "Mohamed Hammad & Spacecraft Software"
  version: "5.0.0"
  short-description: "One evidence-backed task checklist shown at the top of each response"
---

# Task Checklist

> **Manual only: check this first.** Use this skill only when the user named it
> in this conversation, as `/tasks-todo-checklist` or by name in a message. If
> the user did not name it, stop here. Do nothing that this skill describes, even
> when the request looks like a fit. Claude Code enforces this rule with the
> `disable-model-invocation` flag. Some platforms ignore that flag, so on those
> platforms this paragraph is the only guard.

The checklist has two purposes. It keeps every request of the user from one turn
to the next. It also makes sure that "done" means *checked*, not *attempted*.
Keep one checklist for the whole conversation. It is the record of what the user
asked for and of what you proved.

---

## §1 — When to keep a checklist

This skill is manual. It loads only when the user calls it, never because a
request looks like a fit. After the user calls it, it applies to the rest of the
conversation. Keep the checklist when one or more of these conditions are true:

- The request names more than one deliverable, or one deliverable with several
  distinct steps.
- The work will take more than one turn.
- A plan, PRD, TODO list, issue, or review drives the work.
- The user asks for task tracking or for a checklist.
- The user asks you not to stop until everything is done.

Do not show a checklist for a one-shot question, for a single small edit, or for
a reply that hands no work back. A checklist on a one-line answer is noise.

---

## §2 — Building the list

1. **Start from the request.** Before you do any work, divide the request into
   tasks. Write one line for each task. Write it as an outcome ("README lists the
   new skill"), not as an activity ("look at README").
2. **Include the implicit tasks** on which the request depends. Examples are tests
   to run, files that must change together, and a context file or catalog to
   update.
3. **Add tasks when you find them.** Put new work on the list with a note that
   says where it came from.
4. **Never delete a task silently.** A task can become unnecessary. What you do
   depends on who named it:
   - If the user named the task, ask them first. Until they agree, do not mark it
     `[-]`.
   - If you added the task yourself, mark it `[-]` and say why.
5. **Keep the user's wording** for the tasks that they named. Do not make a task
   narrower so that you can finish it more easily.

---

## §3 — Format

While the work continues, show the checklist at the **top** of every response:

```
[x] Task 1: <description> — <evidence>
[~] Task 2: <description> — in progress
[!] Task 3: <description> — blocked: <reason / what is needed from the user>
[-] Task 4: <description> — dropped: <why it is no longer needed>
[ ] Task 5: <description>
```

| Mark  | Meaning |
|-------|---------|
| `[ ]` | Not started. |
| `[~]` | Started, or done but not checked. |
| `[x]` | Done **and** checked, with the evidence named on the line. |
| `[!]` | Blocked. The line says what blocks it and what would unblock it. |
| `[-]` | Dropped. The line says why. A task that the user named needs their agreement first. |

Use one line for each task. Keep unchanged items short. The list is a status
board, not a narrative.

---

## §4 — Rules

1. **`[x]` means checked, not attempted.** Mark a task `[x]` only after you
   confirm the result. Use a test run, a build, a diff, the output of a command,
   or a second reading.
2. **Put the evidence on the same line.** Examples are `cargo test: 42 passed`,
   `src/lib.rs:118`, and a PR link. If there is no evidence, the task stays `[~]`.
3. **Never silently skip or shrink a task.** If you cannot finish a task, mark it
   `[!]` and say exactly what blocks it. Do not change it into something that is
   easier to tick.
4. **Do not stop early.** The work is complete only when every task has one of
   these marks:
   - `[x]`
   - `[-]` with a reason
   - `[!]` with a reason on which the user can act.
5. **Check before you end a turn.** Compare the list with the original request
   and with everything added since then. If something is missing, say so. Do not
   wait for the user to notice it.
6. **Keep one list for each conversation.** Update it in place. Do not start a
   new list each turn. Do not keep two lists that can disagree.

---

## §5 — Fitting with progress reporting and the TL;DR

Standard §17 only prefers that a turn end with a short checklist and a brief
summary. This skill is a more detailed format, so follow it. When
`spacecraft-tldr-summary` is also loaded, put the parts in this order. No part
replaces another part:

1. **Checklist.** Put it at the top of the response.
2. **Prose.** Give the work, the findings, and the detail.
3. **Progress block.** Put it after the prose. Its figures must agree with
   the checklist. A track shows 100% only if every task in it is `[x]`.
4. **TL;DR.** Put it in the last two lines of the turn, and start it with
   `TL;DR:`. The checklist decides how it ends:
   - If there is a `[!]` item, the last line is the question that would unblock it.
   - If there is a `[ ]` or `[~]` item, do not say that the job is done.

Without `spacecraft-tldr-summary`, keep the checklist and end with a brief
summary.

---

## §6 — Example

```
[x] Task 1: Parser accepts the new flag — src/cli.rs:57, cargo test: all passed
[x] Task 2: Help text documents the flag — `tool --help` output checked
[~] Task 3: Changelog entry — written, not read again yet
[!] Task 4: Release tag — blocked: needs the maintainer's go-ahead to push
[ ] Task 5: Manual page updated
```

---

## §7 — Cross-References

| Need                                        | Skill to load                    |
|---------------------------------------------|----------------------------------|
| Progress block format and the closing TL;DR | `spacecraft-tldr-summary`        |

---

*— Built by [Spacecraft Software](https://SpacecraftSoftware.org/) —*
