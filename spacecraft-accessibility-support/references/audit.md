# Accessibility Audit — verification reference

Standard §18.4. An accessibility claim is **not satisfied by inspection**.
Every item below is something you run, not something you read.

## Gate 0 — Is this a registered game?

- [ ] Check the §18.5 registry (today: **Ironway**).

**If yes: stop.** §18 and §10 do not apply. There is nothing to audit, no gate
to pass, and no remediation entry to file. Report the project as exempt, not
as failing. Do not run gates 1–9.

**If no:** continue.

## Gate 1 — Activation (§18.1)

- [ ] `--accessible` turns it on; `--no-accessible` turns it off.
- [ ] `SPACECRAFT_A11Y=1` / `=0` respected.
- [ ] `[accessibility] enabled` respected from config.
- [ ] **Precedence holds**: `--no-accessible` beats `SPACECRAFT_A11Y=1`, which
      beats config, which beats hints.
- [ ] With nothing set anywhere, output is byte-identical to the pre-§18
      default. *(This is the constraint that protects the Steelbore default —
      test it explicitly, do not assume it.)*
- [ ] `--verbose` reports the resolved state **and its source**.
- [ ] Hints fire only on `TERM=dumb`, `NO_COLOR`, `GTK_MODULES=…gail:atk` —
      not on `$LANG`, terminal size, or absence of a TTY.

## Gate 2 — Always-on output rules (§18.2.1)

Verify in **default** mode, not just accessible mode:

- [ ] Every status line carries `[OK]` / `[ERROR]` / `[WARN]` / `[INFO]`.
- [ ] Piping through `cat` loses no information (nothing meaningful lives in
      color alone):
      ```sh
      your-tool build 2>&1 | cat
      ```
- [ ] Diagnostics go to `stderr`, results to `stdout`:
      ```sh
      your-tool build 2>/dev/null   # results only
      your-tool build 1>/dev/null   # diagnostics only
      ```
- [ ] `NO_COLOR=1` suppresses color; `FORCE_COLOR=1` restores it.
- [ ] No text is drawn on a palette-colored fill without a measured ratio.

## Gate 3 — Accessible-mode output (§18.2.2)

- [ ] No spinner, marquee, or blink survives `--accessible`.
- [ ] Progress is static, monotonic, and rewritten at most once per second.
- [ ] No ASCII art, banners, or box-drawing decoration.
- [ ] Informational art is replaced by a text description, not dropped.
- [ ] Every table has a `field: value` per-line fallback.
- [ ] Prompts state question, choices, and default before awaiting input.

## Gate 4 — TUI linear mode (§18.2.3)

- [ ] Linear mode reachable through the same toggle.
- [ ] Does **not** enter the alternate screen buffer.
- [ ] Appends lines; never repaints a region.
- [ ] Every interactive operation has a non-interactive CLI equivalent with
      `--json` output.
- [ ] That path is documented in the Texinfo manual (§8).

## Gate 5 — Listen to it

The decisive test. Reading output is not verification:

```sh
your-tool --accessible build 2>&1 | espeak-ng -s 160
```

- [ ] The sequence of events is followable by ear alone.
- [ ] No glyph is pronounced as noise (`⠋`, `▰`, box-drawing characters).
- [ ] Errors are comprehensible as sentences, not as punctuation salad.

Provision `espeak-ng` ephemerally per `spacecraft-missing-pkg`.

## Gate 6 — GUI with a real screen reader (§18.3)

Emulators do not count. Use the real thing for the platform:

| Platform | Screen reader |
|----------|---------------|
| Linux | Orca |
| Windows | NVDA |
| macOS | VoiceOver |

- [ ] Every interactive element announces a **name** and a **role**.
- [ ] No element announces as bare "button" / "unlabeled".
- [ ] Decorative elements are skipped, not read.
- [ ] State changes are announced, not merely repainted.
- [ ] Custom-drawn surfaces publish nodes (AccessKit / `QAccessibleInterface`).
- [ ] System reduced-motion and high-contrast preferences take effect
      **without** the §18.1 toggle.

## Gate 7 — Keyboard (§10)

- [ ] Every primary task completable with no pointing device.
- [ ] Focus order linear; focused element visibly indicated.
- [ ] Bindings remappable through config.
- [ ] `Insert`, `CapsLock`, `KP_Insert`, and `Ctrl`+`Option` are **not**
      captured — verify with a screen reader actually running, since the
      conflict only manifests then.

## Gate 8 — Contrast (§11)

Measure the pairings **actually used**, not just foreground-on-background, and
record the ratios.

**First establish which palette the project declared** (§11.4). Modern is the
default; a project may declare `steelbore-classic`, `steelbore-blue`,
`steelbore-magnetar`, `steelbore-biolume`, `steelbore-navywhite`,
`tokyonight`, `steelbore-hanzosteel`, `steelbore-blackpinkpanther`,
`steelbore-green`, `steelbore-greenalt`, or `steelbore-umbra-cvd` in its `README.md`.
**Audit against that palette's own canvas and surfaces** — reference values for all twelve, plus every
`<slug>-high-contrast` sibling, are in `steelbore-color-palette`'s
`assets/steelbore.toml` — read the sibling skill's copy
(`../steelbore-color-palette/assets/steelbore.toml`) first. If this skill
ships its own `assets/steelbore.toml` (a vendored copy some distributions
include), read it only when the sibling `steelbore-color-palette` skill is
absent. If neither is reachable, say so and ask the
user for the `steelbore-color-palette` skill; never recall, approximate, or
invent a hex value, and do not record a ratio you could not compute from the
file. Two things to carry into the audit:

- **Restricted pairings are per-palette.** Modern: Pulse Violet (3.93:1) and
  Mars Red (4.12:1) on Quantum Blue. Blue: Electric Blue (3.91:1
  canvas, 3.21:1 on `surface-alt`) on *every* background. Both are large
  text / icons / non-text UI only. The other palettes have none.
- **NavyWhite is a light canvas**, so its high-contrast variant *darkens*
  foregrounds, and its lighter source tints (Cerulean Edge (tint), Success Green (tint),
  Crimson Pulse (tint), Amber Signal (tint)) are non-text fills only — flag any use as text.

Reference values for **Steelbore Modern** (the default, §11.0.2 matrix) —
each foreground against all three legal backgrounds, plus its high-contrast
lift:

| Token | vs Void Navy | vs Quantum Blue | vs Deep Matrix | High-contrast variant |
|-------|--------------|-----------------|----------------|-----------------------|
| Platinum Mist | 15.09:1 | 10.78:1 | 13.27:1 | Platinum Mist — 15.09:1 (verbatim) |
| Plasma Orange | 6.66:1 | 4.76:1 | 5.85:1 | Plasma Orange Lift — 8.70:1 |
| Pulse Violet | 5.51:1 | **3.93:1** † | 4.84:1 | Pulse Violet Lift — 9.19:1 |
| Acid Lime | 16.75:1 | 11.97:1 | 14.73:1 | Acid Lime — 16.75:1 (verbatim) |
| Mars Red | 5.77:1 | **4.12:1** † | 5.07:1 | Mars Red Lift — 8.08:1 |
| Plasma Magenta | 6.41:1 | 4.58:1 | 5.63:1 | Plasma Magenta Lift — 8.66:1 |

† On Quantum Blue fills, Pulse Violet and Mars Red are restricted to large
text, icons, and non-text UI (≥3:1); they miss the 4.5:1 normal-text floor.
In the high-contrast variant all four lifted tokens clear 4.5:1 on both
surfaces, so the restriction vanishes there.

Surface tokens (Quantum Blue 1.40:1, Deep Matrix 1.14:1 vs Void Navy) are
**never text colors**, and a meaningful surface boundary must be drawn —
Pulse Violet (5.51:1 vs canvas) is the canonical edge (§11.0.1).

- [ ] Every text pairing used measures ≥4.5:1 (AA), or ≥7:1 in the
      high-contrast variant.
- [ ] Every non-text UI boundary measures ≥3:1.
- [ ] No surface token is used as a text color, and the declared palette's
      restricted pairings are respected — under Modern, no normal-size Mars
      Red or Pulse Violet text on a Quantum Blue fill; under Blue, no
      normal-size Electric Blue text on any background.
- [ ] The audit was run against the **declared** palette's matrix, and the
      accessible-mode target is that palette's `<slug>-high-contrast`.
- [ ] The recorded claim states **which pairing** was measured (§13).

Contrast is deterministic — compute it rather than eyeballing it:

```python
def _lin(c: float) -> float:
    c /= 255
    return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4

def luminance(hex_color: str) -> float:
    h = hex_color.lstrip("#")
    r, g, b = (int(h[i:i + 2], 16) for i in (0, 2, 4))
    return 0.2126 * _lin(r) + 0.7152 * _lin(g) + 0.0722 * _lin(b)

def contrast(a: str, b: str) -> float:
    la, lb = luminance(a), luminance(b)
    hi, lo = max(la, lb), min(la, lb)
    return (hi + 0.05) / (lo + 0.05)
```

## Gate 8b — Color-vision deficiency (§11.1.1, §18.6)

- [ ] **Grayscale check:** render the interface with hue stripped; no
      unlabeled state disappears. Status keeps its §18.2.1 tag, diffs keep
      `+`/`-`, chart series keep markers or line styles, links keep an
      underline or sigil.
- [ ] If the application honors `cvd = true`, it resolves `<base>-cvd`, or
      `<base>-cvd-high-contrast` together with accessible mode or platform
      high contrast; a CVD-native base (`steelbore-umbra-cvd`) resolves to itself
      or its `-high-contrast` sibling; a base without a sibling falls through
      and `--verbose` says so; `NO_COLOR` still wins.
- [ ] `cvd = true` is never inferred from an OS color filter or from
      accessible mode, and accessible mode is never inferred from it.
- [ ] Every CVD sibling or CVD-native theme the application ships or customizes passes
      `python3 .github/check-palette-cvd.py` in the Construct repo (or
      `tools/steelbore-cvd check` on its `--export` output): CIEDE2000 ≥12
      between gated pairs under Machado (2009) protan/deutan/tritan at
      severity 1.0 and 0.6, WCAG contrast on all three backgrounds, and
      perceived contrast after simulation ≥4.5:1 on the canvas and ≥3:1 on
      the surfaces. A custom pair the gate does not cover is measured the
      same way and recorded.
- [ ] For a new color-heavy surface (charts, maps, dense status views),
      record whether it was tested with people who have CVD, and whether tritan
      results were cross-checked with Brettel, Viénot & Mollon (1997).

## Gate 8c — Typeface (only if the project ships or selects a font)

Using Atkinson Hyperlegible is recommended, never a pass condition. See
[`typography.md`](typography.md).

- [ ] The default experience still uses the §12 fonts.
- [ ] A font the user chose is kept in accessible mode.
- [ ] Every font stack ends in a generic family, and text in each shipped
      language renders without empty boxes.
- [ ] No font is fetched from a third-party host (§9.1).
- [ ] No text is clipped or truncated after the font changes.
- [ ] Bundled fonts ship their license text, and each file is covered by
      `REUSE.toml` or a `.license` sidecar (§4.3).

## Gate 9 — Remediation record (§18.4)

Registered games (Gate 0) are excluded — they owe no remediation entry,
because they owe no conformance. For any other project not yet conforming:

- [ ] A **dated remediation entry** exists in `PROJECTS.md` recording the
      current accessibility state and the intended remediation.
- [ ] The date is ISO 8601 / UTC per §14.

An absent entry is itself a compliance failure. A project may be unfinished;
it may not be *silently* unfinished.

## Reporting

Report audit results with the progress block of `spacecraft-tldr-summary` when the audit is part of an
implementation effort:

```
Project: Operator — accessibility audit

M0:   [████████████████████] 100%   Toggle and precedence
M1:   [████████████████████] 100%   Linear TUI mode
M2:   [██████████████░░░░░░]  70%   Screen-reader names
M3:   [░░░░░░░░░░░░░░░░░░░░]   0%   High-contrast theme
MVP:  [██████████████████░░]  90%   Accessible mode v1
PRD:  [██████████████░░░░░░]  70%   PRD.md, M0–M3
```

Open with a `Project:` title line naming the project, then a blank line.
One row per track, each with its own 20-cell bar: milestone rows first,
then `MVP`, then whichever of `TODO`/`PLAN`/`PRD` the audit is driven by.
Emit only the rows that apply — never pad the block with 0% rows for
tracks that do not exist. Every row uses `█`/`░` with tight brackets:
label in a six-character field, bar in columns 8–27, percentage
right-aligned in a five-character field after the closing bracket, then
three spaces and a description of the track (at most 40 characters)
starting in column 37.
