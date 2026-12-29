# Progress tracking and tracking documents

When you implement features or write code from a Product Requirements Document
(PRD) or a project plan, track and report progress continuously. This shows
drift early and keeps everyone agreed on the state of each milestone.

These sections were §17.1 to §17.3 and §17.5 of The Steelbore Standard until
v2.24. They are now rules of this skill, not of the Standard. Each
heading keeps its number, so an older reference such as "§17.5" still resolves.
The other section numbers below (§2, §19 to §21) point into the Standard.

## §17.1 — Progress Reporting Format

A progress report is a title line followed by a block of labeled rows, one row per tracked track. Every row carries its own 20-cell bar, its own percentage, and a short description of what the track is, so each figure is legible on its own line rather than compressed into a shared summary line, and a reader who does not know the plan can still tell what each bar measures.

**Format template:**
```
Project: Operator

M0:   [████████████████████] 100%   Foundation: not needed
M1:   [████████████████░░░░]  80%   Daily-driver shell
M2:   [████░░░░░░░░░░░░░░░░]  20%   Plugin system
MVP:  [██████████████░░░░░░]  70%   Operator v0.1
TODO: [██████████████░░░░░░]  68%   34/50 tasks
PLAN: [████████████░░░░░░░░]  60%   PLAN.md, phases 1–3
PRD:  [██████████░░░░░░░░░░]  50%   PRD.md, M0–M2
```

**The title line names the project.** The block opens with `Project:`, one space, and the project's registered name (§2.1) — the name a reader would look up in `PROJECTS.md`, not a repository path or an internal nickname. Where the plan covers only part of a project, the scope follows the name after an em dash: `Project: Construct — gemini build target`. One blank line separates the title from the rows. A turn that reports on more than one project emits one titled block per project, never one block mixing their rows.

**Every row carries a description.** After the percentage, each row names its track in a few words: one line, at most 40 characters, sentence case, no trailing full stop. It says what the track *is*, not how it is going — the bar and the percentage already say that. What the description holds depends on the row:

- **Milestone rows** (`M0`…`Mn`) carry the milestone's name or goal as the plan states it: `Daily-driver shell`, `Plugin system`.
- **`MVP`** carries the deliverable the minimum viable product is: the release or artifact a user would receive, such as `Operator v0.1`.
- **`TODO`** carries its count as `<done>/<total> tasks`, which is the denominator its percentage is a fraction of, stated rather than implied.
- **`PLAN` and `PRD`** name the artifact and the part of it the figure covers: `PRD.md, M0–M2`.

**A milestone the work no longer needs reports 100%.** The block exists so a reader can see at a glance how much is done and how much remains, and nothing remains of a milestone nobody has to build — shown at 0%, it would read as the largest piece of outstanding work in the block, which is the opposite of the truth. Its description says why it is complete — `Foundation: not needed`, `Sync: dropped` — and that description is what keeps the 100% honest: without it the row would claim the milestone was built. The row stays in the block rather than being removed, so the milestone numbering the plan defines is still visible. A description never stands in for a missing row or justifies a fabricated one: the rule below on applicable rows is unchanged.

**Percentages have a denominator.** Where the project maintains a requirement set (§20), each figure is the fraction of that milestone's baselined `mandatory` and `expected` requirements whose status is `verified` (§20.3), read from the traceability matrix (§21.3) rather than estimated. Where no requirement set exists — Category D work, or a project below the §19.3 threshold — the figure is the maintainer's estimate and is understood as one. Withdrawn requirements leave the denominator, so a milestone whose requirements have all been withdrawn has nothing left open and reports 100%, as above. A percentage that cannot name what it is a fraction of is an impression, and impressions are what §17 exists to replace.

**100% means everything required is done — and only that.** A figure counts required work alone: requirements whose priority is `mandatory` or `expected` (§20.3), and tracking-document items not marked optional (§17.5). Optional work never enters the denominator, so finishing it cannot raise a bar and leaving it undone cannot hold one below 100%. A milestone whose required work is done reports 100% with optional items still open; its description MAY note them (`Plugin system, +2 optional`).

**Row order** is fixed: milestone rows `M0`…`Mn` in ascending order, then `MVP`, then `TODO`, then `PLAN`, then `PRD`.

**Only applicable rows are emitted.** The milestone rows match the milestones the plan actually defines — there is no fixed count, and `M0`–`M2` in the template above is an illustration, not a required set. `TODO`, `PLAN`, and `PRD` each appear only when the task is driven by such an artifact. `MVP` is always present. A row is never padded in at 0% to fill out the block: a fabricated track reports progress against nothing and misrepresents the work.

## §17.2 — Progress Bar Style

Every bar is a static, 20-cell, high-visibility Unicode bar. Legacy ASCII characters — `#`, `-`, `=` — are forbidden in any bar.

A single cell style applies to every row — milestones, `MVP`, `TODO`, `PLAN`, and `PRD` alike: filled cells are `█` (U+2588), empty cells are `░` (U+2591), and the brackets are tight, with no space inside either bracket.

**Column alignment is normative.** With one style shared by every row, alignment follows from four rules:

- On every row, the label and its colon are left-aligned in a six-character field, followed immediately by `[`.
- That places the first bar cell in column 8, so every bar occupies columns 8 through 27 and the closing bracket lands in column 28.
- The percentage is right-aligned in a five-character field immediately after the closing bracket, so its `%` sign lands in column 33 whether the value is one, two, or three digits. The separator never drops below one space — at exactly 100% the number consumes one of the two separator spaces — and the block stays aligned at every value.
- Three spaces follow the `%` sign, so every description begins in column 37 and the descriptions form their own aligned column. A description never wraps; one that does not fit in 40 characters is shortened, not continued on a second line.

The title line and the blank line after it sit outside this geometry; the rows below them start in column 1, unindented.

**Cell count.** The number of filled cells is the percentage scaled to twenty cells and rounded to the nearest cell. Two saturation rules override the rounding: a bar shows twenty filled cells **only** at exactly 100%, and zero filled cells **only** at exactly 0%. Rounding 99% up to a visually complete bar reports work as finished that is not, which is the drift this chapter exists to catch.

## §17.3 — Reporting Cadence

Progress must be reported:
- At the start of a coding task (initial estimate/baseline)
- At the completion of each logical component or milestone task
- When summarizing the work done at the end of a turn/message

## §17.5 — Tracking Documents (PRD, PLAN, TODO)

§17.1 asks every figure to name its denominator. This section fixes the shape of the documents that supply it, so a §17.1 block can be read straight off them — by a person counting ticks or by a script — rather than reconstructed from memory. It governs `PRD.md`, `PLAN.md`, and `TODO.md` wherever a project keeps them. Where a §20 requirement set exists it remains the obligation; these documents sequence the work against it (§20.1) and never restate it.

**Title.** The file opens with a level-1 heading naming the project and the document: `# Operator — Plan`. It supplies the §17.1 title line.

**MVP scope.** A `PLAN.md` or `PRD.md` that defines milestones states once, directly under the title, which milestones make up the MVP and what it delivers: `MVP: M0–M2 — Operator v0.1`. The §17.1 `MVP` row counts the required items in those milestones, and its description is the text after the dash.

**Milestones.** Each milestone is a level-2 heading, `## M1 — Daily-driver shell`, numbered as the plan defines it. The text after the em dash is that milestone's §17.1 description, verbatim, so it obeys the same 40-character limit. A `TODO.md` with no milestones is a flat list and feeds only the `TODO` row.

**Items.** Every item is a GitHub task-list item carrying a permanent identifier, unique within the file and never reused — `R-` in a PRD (or the §20.3 identifier where a requirement set exists), `P-` in a plan, `T-` in a TODO:

| Item | Meaning | Counted |
|------|---------|---------|
| `- [ ] P-003 History search` | Required, not done | In the total |
| `- [x] P-001 Prompt renders` | Required, done | In the total and in the done count |
| `- [ ] P-004 Themes (optional)` | Optional | Never |
| `- [ ] ~~P-005 Mouse support~~ (dropped)` | Removed from scope; keeps its identifier | Never |

An item is **required** unless it ends in `(optional)`. Required means `mandatory` or `expected` in the §20.3 sense; `optional` is the only priority left out. An item is ticked when the work is complete and checked — for a requirement-backed item, when its status is `verified` — never when it is merely started.

**Counting.** A milestone's figure is its ticked required items over its required items, rounded per §17.2. `PLAN` and `PRD` count every required item in their file, and `TODO` does the same, its description reading `<done>/<total> tasks`. Optional and dropped items never enter a count: finishing them cannot raise a bar, and leaving them undone cannot hold one below 100%. A description MAY note them — `34/50 tasks, +3 optional` — within its 40 characters.

**A milestone with nothing required reports 100%** (§17.1) only when its heading says why: `## M0 — Foundation: not needed`. A milestone with no items whose heading does not say so is an unwritten part of the plan, not a finished one, and is reported as an error rather than as 100%.

**Worked example:**

```
# Operator — Plan

MVP: M0–M2 — Operator v0.1

## M0 — Foundation: not needed

## M1 — Daily-driver shell

- [x] P-001 Prompt renders
- [x] P-002 Line editing
- [ ] P-003 History search
- [ ] P-004 Themes (optional)
- [ ] ~~P-005 Mouse support~~ (dropped)

## M2 — Plugin system

- [ ] P-006 Plugin loader
```

reads off as:

```
Project: Operator

M0:   [████████████████████] 100%   Foundation: not needed
M1:   [█████████████░░░░░░░]  67%   Daily-driver shell
M2:   [░░░░░░░░░░░░░░░░░░░░]   0%   Plugin system
MVP:  [██████████░░░░░░░░░░]  50%   Operator v0.1
PLAN: [██████████░░░░░░░░░░]  50%   PLAN.md, M0–M2
```

`M1` is two of three required items: `P-004` is optional and `P-005` was dropped, so neither counts. `MVP` and `PLAN` are two of four required items across `M0`–`M2`.
