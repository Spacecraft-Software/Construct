---
name: recover-disk-space
description: >
  Recovers disk space on the user's machine through a guided, approval-gated
  session: measures what is using space, then offers each cleanup as a
  multiple-choice question (recommended option first, always a Skip) and runs
  only what the user picked. Uses Vacuum (the Spacecraft disk-recovery CLI)
  whenever it is installed, and covers Nix and NixOS cleanup that Vacuum
  leaves out: old system, user and Home Manager generations, stray GC roots,
  store optimize and stale boot entries. Run it when the user calls
  /recover-disk-space or asks to free disk space. If a command fails with "No
  space left on device" during other work, only mention in one line that
  /recover-disk-space can help; never start it unasked. Nothing is deleted,
  collected, pruned or emptied without the user's explicit pick.
license: GPL-3.0-or-later
maintainer: Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
website: https://Construct.SpacecraftSoftware.org/
metadata:
  spdx: "SPDX-License-Identifier: GPL-3.0-or-later"
  author: "Mohamed Hammad & Spacecraft Software"
  version: "3.0.0"
  short-description: "Guided, approval-gated disk cleanup with Vacuum plus Nix and NixOS generations"
---

# Recover disk space

This skill frees disk space without surprises. It measures the disk, explains
what can go and what that costs, and then asks. **The user approves every action
that changes anything on disk, one decision at a time.** A session that frees
less space is a success. A session that deletes something the user wanted is a
failure, and no amount of free space makes up for it.

Read each of these two references only when it applies:

| Reference | Read when |
|-----------|-----------|
| [`references/vacuum.md`](references/vacuum.md) | `vacuum` is on `PATH` |
| [`references/nix.md`](references/nix.md) | `nix` is on `PATH`, or the host is NixOS (`/etc/NIXOS` exists) |

## The approval rule (non-negotiable)

1. **Run only read-only commands without a pick, and only after the user picks a
   survey in Step 1.** The read-only commands are:
   - `df` and `findmnt`
   - `du`, `dust`, and `dua` (non-interactive)
   - `command -v`
   - `nix-store --gc --print-roots`, `nix-env --list-generations`, and
     `nix config show`
   - `vacuum scan`, `vacuum list`, `vacuum describe`, and `vacuum schema`
   - `vacuum clean` **without** `--apply` (a dry run).
2. **Every other command needs a pick.** Before you ask, show the exact command
   lines that the option will run. A pick approves those lines, as shown, and
   nothing else. Each of these is a new question:
   - a new candidate
   - a wider path
   - a stronger flag, such as `-d` instead of `--delete-older-than`, or `--purge`
     instead of the trash.
3. **Do not add a flag that skips a confirmation.** Examples are `--yes`, `-y`,
   `-f`, `--force`, `--purge`, and `kondo -a`. Use such a flag only if the option
   that the user picked shows it.
   - Some tools need such a flag when they do not run on a terminal. For example,
     `vacuum clean --apply` needs `--yes`. Show the flag in the option, and then
     you can use it.
   - Some commands stop to ask on stdin, where nobody can answer. Show their `-f`
     or `-y` in the option too.
4. **Paths are arguments, never shell text.** A name with spaces, a leading `-`,
   or shell metacharacters must reach the command unchanged.
   - Pass every path or link that the user picked as its own argument (the tool's
     argv), or quote it for the user's shell.
   - Put `--` before paths where the command accepts it, as in `rm -r -- <path>`
     and `gio trash -- <path>`.
5. **Never escalate.** Do not run `sudo`, `doas`, or `run0`, and do not ask for a
   password. Give the commands that need root to the user (see *Handing commands
   to the user*). Vacuum has the same rule.
6. **No pick, no action.** Take **no** action for a decision in any of these
   cases, and say so:
   - The user dismisses the question.
   - The answer is ambiguous.
   - The session cannot ask at all (headless, CI, a scheduled run).

   Unlike other skills, a missing answer never means the recommended option.
7. **Auto-loaded is not invoked.** A disk-full error in unrelated work can load
   this skill. In that case, say in one line that `/recover-disk-space` can help.
   Then return to the task. Do not survey.

## Asking the user

Ask each decision as one multiple-choice question. Use the question tool of the
harness:

- In Claude Code, use `AskUserQuestion`.
- On a thread surface, use a decision card.
- In all other cases, write a numbered list that the user answers with one
  number.

Each question obeys these rules:

- Offer two to four **concrete options**. For each one, show the commands that it
  runs and approximately how much space it frees. If you cannot know the amount,
  write "unknown until run." Package GC never shows its size in advance.
- List the **recommended option first**. Mark it, and give the reason in a few
  words.
- Always include **Skip** as an option, and leave room for the user's own answer.
- Say what the user cannot undo. Examples are `--purge`, an empty trash, and a
  collected generation, which removes the rollback to it.

Put independent decisions, such as Nix generations and Vacuum's caches, in one
round when the tool allows it. Use one question for each. Ask each decision only
once.

## Step 0 — Where this runs

A cleanup helps only on the machine that is short of space. This session can also
run in a disposable cloud sandbox, or in a container that is not the user's
machine. In that case, say so before Step 1, and offer these two options:

- Free space **in this sandbox**.
- **Hand the user the commands** to run on their own machine. Step 1 then surveys
  nothing, and each later step only shows commands.

If you reach the user's machine through a remote-control or folder bridge, treat
it as local.

## Step 1 — Survey (read-only, one question)

Ask which survey to run:

- **Quick survey (recommended)** — free space for each filesystem, and
  `vacuum list` if Vacuum is installed. If Nix is present, include the ESP and the
  filesystem that holds `/nix/store`. This takes seconds.
- **Full survey** — the quick survey, the largest directories under `$HOME`, and
  the Nix GC roots and generations. This can take a minute on a big home.
- **Skip** — go straight to a cleanup that the user names.

Always start the survey with tool detection, which is cheap and read-only:

```sh
command -v vacuum nix nh home-manager dust dua kondo rg gio flatpak podman docker journalctl systemd-tmpfiles
df -h -x tmpfs -x devtmpfs -x efivarfs
```

Without Vacuum, measure directories with `dust -d 1 ~` or `dua ~`. Both are Rust
tools. Prefer them to `du -sh`. If neither is installed, use
`du -xsh ~/* ~/.[!.]* | sort -h`.

Report the survey as a short table with the filesystem, used space, free space,
and percentage. Then list the top consumers. Name the filesystem that is short of
space. For example, a cleanup of `$HOME` does nothing for a full ESP (`/boot`,
`/efi`, or `/boot/efi`).

## Step 2 — Offer the cleanups

Offer only what the survey found and what applies to the filesystem that is short
of space. Put the questions in order. Start with the cleanups that free the most
space at the lowest risk:

| Area | Source of the options | Typical risk |
|------|-----------------------|--------------|
| Nix generations and store | `references/nix.md` | Loses rollback targets |
| Stale boot entries (ESP full on NixOS) | `references/nix.md` | Low |
| Build artifacts (`target/`, `node_modules`, …) | Vacuum `build-artifacts`, `cargo-prune`; else `kondo` | Rebuild time |
| App and user caches | Vacuum `caches`; else named `~/.cache/<app>` dirs | Re-download |
| Stale temp files | Vacuum `temp-files`; root-owned ones via `systemd-tmpfiles --clean` | Low |
| Journal, Flatpak, containers | Vacuum `package-gc`; else the commands below | Low |
| Large files | Vacuum `large-files`; else `dust` / `dua` listing | The user's call, file by file |
| The trash | `vacuum empty-trash`; else `gio trash --empty` | **Irreversible** |

Without Vacuum, the system-level commands are:

```sh
flatpak --user uninstall --unused -y    # the user's installation; the session can run it
flatpak --system uninstall --unused     # shared runtimes: hand to the user (polkit asks)
sudo journalctl --vacuum-time=7d        # root: hand to the user
podman system prune -f                  # -f: the pick is the confirmation, no stdin prompt
docker system prune -f
sudo systemd-tmpfiles --clean           # root: hand to the user
```

Without Vacuum, use `kondo ~/projects` for build artifacts. It lists the projects
and asks about each one. **Never run `kondo -a`** unless the picked option showed
it. Skip each project in which this session has uncommitted work.

**The trash does not free space.** If you move a file to the XDG trash on the same
filesystem, you free nothing until the user empties the trash. If the short
filesystem holds `~/.local/share/Trash`, do both of these things:

- Say this in the option text.
- Offer to empty the trash as a separate question with its own approval. Say that
  this action is irreversible. Do not put it first as the recommended option
  unless the user already reviewed the contents of the trash.

## Step 3 — Run what was picked

Run each approved command as shown, in the order in which the user approved them.
If a command fails, stop. Report the failure, and ask before you continue. Run
user-level commands yourself. Hand root-level commands to the user.

### Handing commands to the user

Sometimes the user must run the commands: they need root, or this session cannot
reach the machine. In that case:

1. List **only the commands that the user approved**. Put one on each line, with a
   short comment.
2. End with **one combined line of those same commands** that stops at the first
   failure.
3. Match the user's shell in that line. Use `;` in Nushell and mjsh, where the
   failure of an external command stops the line. Use `&&` in POSIX shells (bash,
   zsh, dash).
4. If you do not know the shell, check `$env.NU_VERSION` or `$SHELL`, or give both
   lines.

This is an example for Nushell:

```nu
sudo nix-collect-garbage --delete-older-than 14d          # system and root generations older than 14 days (your own: the session ran the user form)
sudo /run/current-system/bin/switch-to-configuration boot # drop boot entries for the collected generations
sudo journalctl --vacuum-time=7d                          # journal entries older than a week

sudo nix-collect-garbage --delete-older-than 14d; sudo /run/current-system/bin/switch-to-configuration boot; sudo journalctl --vacuum-time=7d
```

Use only commands that the survey found on the user's system. Ask the user to tell
you when they finish, and then measure again.

## Step 4 — Report

1. Run `df` again on each filesystem that you changed.
2. Report **before → after** for each filesystem.
3. Say how much each approved action freed, if you can separate the amounts.
4. List what the user skipped. Also list each command that you handed over and
   that the user did not confirm yet.
5. If space is still short, offer the next round of options from Step 2. Ask
   again, and never assume an approval.

## What this skill never does

- It never deletes anything under `/nix/store` by hand, because `rm` there
  corrupts the store. Only Nix's own commands can change the store:
  `nix-collect-garbage`, `nix store gc`, and `nix store optimise`.
- It never deletes source code or version-control directories.
- It never deletes anything outside `$HOME`, the surveyed roots, and the paths that
  the user named.
- It never follows a symlink when it deletes.
- It never removes a GC root unless it names the target of the root and asks first.
- It never changes declarative configuration, such as `nix.gc`,
  `boot.loader.*.configurationLimit`, or the journald limits. It *can* suggest such
  a change for the user to make in their flake.
- It never runs a cleanup on a timer, because it is interactive by design. For
  periodic GC, a host uses its declarative configuration (NixOS
  `nix.gc.automatic`).
