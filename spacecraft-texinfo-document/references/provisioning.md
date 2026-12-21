<!-- distilled-from: spacecraft-missing-pkg sha256=f9f15b39a8c7214c390c5ad9925e574623c9f7ee677421bcc3a1f68ab4238fd0 -->
# Getting the Texinfo Toolchain on Any Host

This file lets the skill stand alone. It is a short, Texinfo-only version of
the `spacecraft-missing-pkg` rules, so a bundle uploaded without that skill
still knows how to get `texi2any`, `texi2pdf`, and `pandoc`. When
`spacecraft-missing-pkg` is loaded too, it wins on anything not covered here.

The tools:

| Tool | Package | Needed for |
|------|---------|------------|
| `texi2any` / `makeinfo` | `texinfo` | Info, HTML, plain text, DocBook, EPUB, and linting |
| `texi2pdf` / `texi2dvi` | `texinfo` plus a TeX distribution | PDF |
| `pandoc` | `pandoc` | Converting Markdown to and from Texinfo |

## Step 1 — Whose machine is this?

Decide once, before running anything:

| Mode | How to tell | What you may do |
|------|-------------|-----------------|
| **Local host** (default) | The user's own machine or a container that lives on it: Nix or Guix present, a personal login shell, a home under `/home/<user>` for a personal account (a generic cloud account such as `user`, `ubuntu` or `runner` does not count) | Ephemeral runs freely; anything durable only with consent |
| **Disposable sandbox** | A hosted VM thrown away after the session. Needs **all** of: a positive marker (`CLAUDE_CODE_REMOTE=true`, or the harness or user says so); no Nix or Guix; no local-container marker (distrobox, toolbox, a local devcontainer, Codespaces, a `$HOME` bind-mounted from the host); no personal login shell | Install with the sandbox's own manager, no consent needed |
| **No execution** | No shell or code tool at all (most web chat uploads) | Write the `.texi` and hand the user the build command |

A container signal alone (`/.dockerenv`, root, passwordless `sudo`) never
makes a session a sandbox: a container that persists on the user's machine is
a local host. If the evidence is partial or conflicting, treat it as **local
host**. That
mode has the strictest rules, so a wrong guess costs a consent prompt, not a
mutated machine.

Before provisioning on a local host, check the tool is really missing:
`command -v` in the agent's shell can miss `~/.nix-profile/bin`,
`/run/current-system/sw/bin`, `/opt/homebrew/bin`, or a project dev shell
(`nix develop`, `direnv`). A repo with a `flake.nix` or `shell.nix` may
already provide `texinfo` inside its dev shell.

## Step 2 — Local host: run it ephemerally

Take the first route that exists. These leave nothing behind and need no
consent.

```sh
# Guix (preferred):
guix shell texinfo -- texi2any --html doc/manual.texi
guix shell texinfo texlive -- texi2pdf doc/manual.texi

# Nix (flakes):
nix shell nixpkgs#texinfo -- texi2any --html doc/manual.texi
nix shell nixpkgs#texinfo nixpkgs#texliveSmall -- texi2pdf doc/manual.texi

# Nix (no flakes):
nix-shell -p texinfo texliveSmall --run 'texi2pdf doc/manual.texi'

# pandoc, for conversion:
nix shell nixpkgs#pandoc -- pandoc -f gfm -t texinfo README.md -o manual.texi
guix shell pandoc -- pandoc -f gfm -t texinfo README.md -o manual.texi
```

In nixpkgs, `texlive` is a set of packages, not one package: use
`texliveSmall` (or `texliveMedium` / `texliveFull` if a document needs more
TeX packages). Verify any package name before you use it (`nix search
nixpkgs texinfo`, `guix search texinfo`); never guess one.

Nushell runs these as written. Do not use `VAR=x cmd` syntax there; consult
`spacecraft-cli-shell` when it is loaded.

## Step 3 — Local host: when it is needed again and again

- **Only in this repo:** propose a dev shell with `texinfo` (and
  `texliveSmall` for PDF): a `flake.nix` `devShells.default`, a `shell.nix`, a
  `guix.scm`, or an `.envrc`. It is a repo change, so propose it and wait.
- **Permanently on this machine:** propose the edit to the host's own config
  (`home.packages` / `environment.systemPackages` on NixOS or Home Manager, or
  a Guix manifest). The user applies it; never run the rebuild yourself.
- **No Nix or Guix at all (for example macOS without Nix):** propose an
  imperative install as a last resort, with its removal command, and wait for
  a yes:

  ```sh
  brew install texinfo           # undo: brew uninstall texinfo
  brew install --cask basictex   # PDF only; undo: brew uninstall --cask basictex
  ```

  Homebrew's `texinfo` is keg-only on macOS, so it may not be on `PATH` after
  install; give the full path (`$(brew --prefix texinfo)/bin/texi2any`)
  rather than editing a shell rc file.

**Never, on the user's host:** `sudo`; `apt`, `dnf`, `pacman`, `zypper` or any
other system-distro manager; `nix-env -i`, `nix profile install`, or `guix
install`; a system rebuild; editing shell rc files; or piping an installer
into a shell (`curl … | sh`). If nothing on the host can supply the tool, say
so plainly.

## Step 4 — Disposable sandbox

The sandbox is thrown away, so its own manager is fine and needs no consent:

```sh
apt-get install -y texinfo           # Info, HTML, text
apt-get install -y texlive-base      # add for PDF
apt-get install -y pandoc            # add for conversion
```

Use `sudo` only when you are not already root and `sudo -n true` succeeds.
Do not prompt for a password or retry: install without `sudo`, or report
the gap. Anything that leaves the sandbox
(a commit, a push, a file the user keeps) still follows the local-host rules.
Never pipe an installer into a shell here either.

## Step 5 — No execution (web chat)

Nothing can be built or checked, so:

1. Write the complete `.texi` (and any `assets/` files it needs) for the user
   to save.
2. Say plainly that it has **not** been built or linted.
3. Hand over the build command for the user's own machine, Guix or Nix first,
   for example:

   ```sh
   nix shell nixpkgs#texinfo -- makeinfo --no-split manual.texi -o /dev/null
   nix shell nixpkgs#texinfo -- texi2any --html manual.texi
   ```

   If the user's host is unknown, assume Nix, say so in one line, and add the
   Guix form. Never suggest a system-distro manager.
4. Running it is the user's choice; the hand-off is the consent point.
