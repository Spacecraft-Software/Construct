# AGENTS.md — Grok skills

Scoped agent context for `grok-skills/`, split out of the repository-root
[`AGENTS.md`](../AGENTS.md), which still governs everything here. Paths are
relative to the repository root.

Grok uses a **flat** bundle format — `SKILL.md` and any `assets/` / `references/`
live at the **root** of the `.zip`, not inside a `<skill-name>/` directory.
Grok-specific skills therefore live under `grok-skills/` with their own
catalog (`grok-skills/README.md`) and their bundles ship **inside**
`grok-skills/`, not at the repo root.

Source layout is the same as cross-platform skills:

```
grok-skills/<name>/
├── SKILL.md
├── assets/        (optional)
└── references/    (optional)
```

Bundle layout is **flat** (different from root skills):

```
grok-skills/<name>.zip
├── SKILL.md
├── assets/...
└── references/...
```

Build from inside the skill directory so the paths land at the zip root:

```sh
cd grok-skills/<name>
rm -f ../<name>.zip ../<name>.skill
zip -qr  ../<name>.zip   SKILL.md [assets] [references]
zip -qrD ../<name>.skill SKILL.md [assets] [references]
```

Verify the zip top level is `SKILL.md` (not `<name>/SKILL.md`) before
committing — a nested layout will break Grok's loader.

`construct skill build --target grok` produces flat Grok bundles for **every**
root skill (frontmatter reduced to `name` + `description`, `LICENSE` at the zip
root) plus the Grok-native skills here, under `dist/grok/` — see *Distribution targets* in
[`../construct-cli/AGENTS.md`](../construct-cli/AGENTS.md). Its `gfm-markdown` output is content-identical to the committed
`grok-skills/gfm-markdown.zip`; the committed bundles here are still rebuilt by
the recipe above.

The same workflow contract applies as for root skills: rebuild both bundles
whenever any file inside a Grok skill changes, stage the directory and both
bundles in the same commit, never use `git add -A`. The
`grok-skills/README.md` catalog table must stay in sync with the
subdirectory listing.

**Installing a third-party Grok skill on a Home-Manager host.** `~/.grok/skills`
is module-managed. While it is a whole-directory store link, `npx skills add`
cannot write a leaf into it: the store is mounted read-only, so the install
fails with `EROFS` — or with `ENOENT`, which looks like a missing directory and
is not, when it runs in the window during a rebuild where the old generation has
been garbage-collected and the new link is not yet in place. Set
`spacecraft.construct.perSkillLinks.enable = true` and the directory becomes
real, leaving every name this module does not carry free for an imperative
install to own. The alternative is to vendor the skill into `grok-skills/` and
let the flake ship it, which is the right answer when the skill should be
declarative on every host rather than installed on one.

Frontmatter is also minimal for Grok — just `name` and `description`. No
`license`, `maintainer`, `website` fields (Grok's loader does not consume
them). A Grok skill still carries its own `LICENSE`, because Standard §5.6
license carriage is about the *bundle*, not the frontmatter — and because the
flat layout puts it at the zip root rather than under `<name>/`, the recipe
above passes a bare `LICENSE`. The repo-root `LICENSE` remains the canonical
GPL-3.0-or-later text as a regular file, with `LICENSES/GPL-3.0-or-later.txt`
a symlink back to it (§4.3, v1.38 direction), and every skill copy is
byte-identical to it.
