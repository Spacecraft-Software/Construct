---
name: steelbore-color-palette
description: >
  The single source for the Steelbore palette family (§11, last amended v2.21)
  — twenty-four palettes, ten of them light, their hex tokens, WCAG contrast
  matrices, the §11.1 role-token contract, every §11.1.1 variant (high
  contrast, mono, the -cvd color-vision-deficiency siblings), and the §11.6
  system-theme contract. Steelbore Modern is the default; eleven dark
  alternates and ten light palettes are opt-in, among them Hanzo Steel,
  Magnetar, Biolume, Tokyo Night and the CVD-native Umbra; Solarized Dark and
  Light are §11.5 fidelity palettes, not adoptable. ALWAYS consult whenever a
  color, hex, palette token, theme, contrast ratio, or brand hue is needed for
  ANY Spacecraft Software or Steelbore OS artifact (UI, TUI, editor/terminal
  themes, documents, SVGs, CSS). Triggers: "Void Navy", "Plasma Orange",
  "Erin", "Solarized", "brand colors", "high contrast", "color blind", "CVD",
  "system theme", "light mode", "SPACECRAFT_THEME", and any WCAG or EN 301 549
  question. Never restate a hex.
license: GPL-3.0-or-later
maintainer: Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
website: https://Construct.SpacecraftSoftware.org/
metadata:
  version: "2.0.0"
  short-description: "Steelbore palette tokens, contrast matrices, CVD and high-contrast variants"
---

# Steelbore Color Palette Family

**Maintainer:** Mohamed Hammad | **Contact:** [Mohamed.Hammad@SpacecraftSoftware.org](mailto:Mohamed.Hammad@SpacecraftSoftware.org)
**Copyright:** (C) 2026 Mohamed Hammad & Spacecraft Software | **License:** GPL-3.0-or-later
**Website:** [https://Construct.SpacecraftSoftware.org/](https://Construct.SpacecraftSoftware.org/)

> **Authority chain:** The Steelbore Standard **§11** — last amended in v2.21 —
> is the normative text; this skill is its canonical machine-readable mirror and
> the **only** place palette hexes should be read from. The version cited is the
> one in which §11 last *changed*, not the current document version: a release
> that does not touch §11 leaves this skill current. If this skill and the Standard ever
> disagree, the Standard governs — and this skill must be fixed. Consumer
> skills (`spacecraft-brand-guidelines`, `spacecraft-theme-factory`,
> `spacecraft-accessibility-support`, `spacecraft-document-format`) define
> *application* rules and defer here for *values*.

## The family (§11)

Twenty-four palettes — twenty-two conforming (ten of them the v2.21 light palettes, §11.3.11), two §11.5 fidelity. **Steelbore Modern is the default** — use it unless the project
has declared an alternate in its `README.md` (§11.4). A project uses **exactly
one** palette; tokens are never mixed across palettes, because every contrast
guarantee is computed per-palette.

| Theme slug | Palette | Canvas | Status |
|---|---|---|---|
| `steelbore` | Steelbore Modern | Void Navy | **Default** |
| `steelbore-classic` | Steelbore Classic | Void Navy | Legacy six-role contract (§11.2) |
| `steelbore-blue` | Steelbore Blue | Orbit Navy | Alternate (§11.3.1) |
| `steelbore-magnetar` | Steelbore Magnetar | Core Black | Alternate (§11.3.2) — **renamed from BlackPinkPanther at v2.08** |
| `steelbore-biolume` | Steelbore Biolume | Circuit Navy | Alternate (§11.3.3) — **renamed from MatrixGreen at v2.08** |
| `steelbore-navywhite` | Steelbore NavyWhite | Pearl Silver | Alternate (§11.3.4) — **light canvas** |
| `tokyonight` | Tokyo Night | Night | Alternate (§11.3.5) — upstream theme, verbatim, no restricted pairings |
| `steelbore-hanzosteel` | Steelbore Hanzo Steel | Sumi Black | Alternate (§11.3.6) — pure-black canvas, no restricted pairings |
| `steelbore-blackpinkpanther` | Steelbore BlackPinkPanther | Runway Black | Alternate (§11.3.7) — **slug reused at v2.08**; was the violet palette now called Magnetar |
| `steelbore-green` | Steelbore Green | Vampire Black | Alternate (§11.3.8) — Erin is the *foreground* |
| `steelbore-greenalt` | Steelbore Green Alt | Vampire Black | Alternate (§11.3.9) — same colours, neutral foreground |
| `steelbore-umbra-cvd` | Steelbore Umbra | Umbral Black | Alternate (§11.3.10) — **CVD-native** (v2.19): passes the §11.1.1 CVD gate on its own tokens |
| `steelbore-dawn` | Steelbore Dawn | Dawn Haze | **Light** (§11.3.11, v2.21) — light Modern; accent †restricted |
| `steelbore-blue-light` | Steelbore Blue Light | Arctic Haze | **Light** (§11.3.11) |
| `steelbore-magnetar-light` | Steelbore Magnetar Light | Magnetar Haze | **Light** (§11.3.11) |
| `steelbore-biolume-light` | Steelbore Biolume Light | Biolume Haze | **Light** (§11.3.11) — accent †restricted |
| `tokyonight-light` | Tokyo Night Light | Tokyo Day Haze | **Light** (§11.3.11) |
| `steelbore-hanzosteel-light` | Hanzo Steel Light | Hanzo Yellow | **Light** (§11.3.11) — a yellow canvas with a crimson accent, by design |
| `steelbore-blackpinkpanther-light` | BlackPinkPanther Light | Panther Blush | **Light** (§11.3.11) |
| `steelbore-green-light` | Steelbore Green Light | Matrix Paper | **Light** (§11.3.11) — accent †restricted on surface-alt only |
| `steelbore-greenalt-light` | Steelbore Green Alt Light | Matrix Paper | **Light** (§11.3.11) |
| `steelbore-umbra-cvd-light` | Steelbore Umbra CVD Light | Umbra Dawn | **Light** (§11.3.11) — **CVD-native** like its dark counterpart |
| `solarized-dark` | Solarized Dark | base03 | **Fidelity (§11.5) — non-conforming**, not adoptable |
| `solarized-light` | Solarized Light | base3 | **Fidelity (§11.5) — non-conforming**, not adoptable; body text 4.13:1 |

Each conforming palette has a `<slug>-high-contrast` sibling for §18.1
accessible mode. The §11.5 fidelity palettes have **none** — lifting their
tokens would change the values they exist to reproduce, so `steelbore-mono`
(palette-independent) is the accessible path for them.

**Reference names (§11.4.1)** are additive prose labels; the slug above stays
the machine identifier: `steelbore-color-palette`,
`steelboreclassic-color-palette`, `blue-color-palette`,
`magnetar-color-palette`, `biolume-color-palette`,
`navywhite-color-palette`, `tokyonight-color-palette`,
`hanzosteel-color-palette`, `blackpinkpanther-color-palette`,
`green-color-palette`, `greenalt-color-palette`, `umbra-color-palette`,
the v2.21 light palettes `dawn-color-palette`, `bluelight-color-palette`,
`magnetarlight-color-palette`, `biolumelight-color-palette`,
`tokyonightlight-color-palette`, `hanzosteellight-color-palette`,
`blackpinkpantherlight-color-palette`, `greenlight-color-palette`,
`greenaltlight-color-palette`, `umbralight-color-palette`,
`solarizeddark-color-palette`,
`solarizedlight-color-palette`. Each is carried
in the TOML as its palette's `reference` key.

**All values for every palette are in
[`assets/steelbore.toml`](assets/steelbore.toml) — read them there.** The
tables below cover Modern (the default); §11.2–§11.3 of the Standard and the
TOML carry the others.

## Canonical tokens — Steelbore Modern

The permitted colors for Steelbore Modern, the default palette:

| Token          | Class      | Role                            |
|----------------|------------|---------------------------------|
| Void Navy      | Canvas     | **Background — all surfaces**   |
| Quantum Blue   | Surface    | Elevated panels / cards         |
| Deep Matrix    | Surface    | Code blocks / terminal wells    |
| Platinum Mist  | Foreground | Body text / default readout     |
| Plasma Orange  | Foreground | Primary accent / active readout |
| Pulse Violet   | Foreground | Structure / links / borders     |
| Acid Lime      | Foreground | Success / safe status / focus   |
| Mars Red       | Foreground | Error status                    |
| Plasma Magenta | Foreground | Warning / attention             |

**Void Navy is the mandatory canvas for every surface under
Steelbore Modern** — and Modern is the default, so it is the background of
every artifact that has not declared an alternate (§11.4). Within a palette
the canvas is non-negotiable; a declared alternate uses *its* canvas instead
(NavyWhite's is light).

### Class rules

- **Canvas** — the palette's canvas underlies everything, and every variant
  of that palette keeps it (Void Navy for Modern and Classic).
- **Surface** — fills placed *on* Void Navy, never replacements for it, and
  **never text colors** (Quantum Blue 1.40:1, Deep Matrix 1.14:1 — illegible
  as foregrounds). A surface's edge against the canvas is below the 3:1
  non-text floor: where the boundary is meaningful, draw it — the canonical
  edge is a Pulse Violet border. Surfaces never nest without a measured
  boundary.
- **Foreground** — the six text/accent tokens, verified per the matrix below.

## Contrast matrix (WCAG 2.2 AA · EN 301 549 clause 11)

Measured with the WCAG relative-luminance formula. Floors: **4.5:1** normal
text (1.4.3); **3:1** large text and non-text UI (1.4.3, 1.4.11). EN 301 549
V4.1.1 clause 11 inherits the same criteria for non-web software.

| Foreground     | vs Void Navy | vs Quantum Blue | vs Deep Matrix |
|----------------|--------------|-----------------|----------------|
| Platinum Mist  | 15.09:1      | 10.78:1         | 13.27:1        |
| Plasma Orange  | 6.66:1       | 4.76:1          | 5.85:1         |
| Pulse Violet   | 5.51:1       | **3.93:1** †    | 4.84:1         |
| Acid Lime      | 16.75:1      | 11.97:1         | 14.73:1        |
| Mars Red       | 5.77:1       | **4.12:1** †    | 5.07:1         |
| Plasma Magenta | 6.41:1       | 4.58:1          | 5.63:1         |

† **Restricted pairings.** On Quantum Blue, Pulse Violet and Mars Red are
limited to large text (≥18.66 px bold / ≥24 px regular), icons, and non-text
UI. Normal-size error prose on a surface is Platinum Mist carrying the
`[ERROR]` tag (§18.2), with Mars Red as border or icon accent only.

**Scope of the guarantee.** The eighteen pairings above are the *only*
verified pairs. Foreground-on-foreground mostly fails the 3:1 floor (Acid
Lime on Platinum Mist 1.11:1; Plasma Orange on Mars Red 1.15:1). Never place
palette-colored text on a palette-colored fill without measuring that specific
pair (≥4.5:1 text, ≥3:1 non-text). Color is never the sole carrier of meaning
— every colored status also carries `[OK]` `[WARN]` `[ERROR]` `[INFO]` or a
symbol. The visible **focus indicator** is Acid Lime (WCAG 2.2 §2.4.11,
passes on every background).

## Theme contract (§11.1)

Applications reference role tokens through a named `Steelbore` theme
(`steelbore` in snake_case) — bare hex literals in UI logic are forbidden for
new apps:

| Theme token   | Palette token  |
|---------------|----------------|
| `background`  | Void Navy      |
| `surface`     | Quantum Blue   |
| `surface-alt` | Deep Matrix    |
| `foreground`  | Platinum Mist  |
| `accent`      | Plasma Orange  |
| `structure`   | Pulse Violet   |
| `success`     | Acid Lime      |
| `error`       | Mars Red       |
| `warning`     | Plasma Magenta |
| `focus`       | Acid Lime      |
| `border`      | Pulse Violet   |

## Accessibility variants (§11.1.1)

`steelbore` is the **sole default**; variants are additive siblings selected
only by explicit user action or the §18.1 toggle. Void Navy remains the
background in every variant.

**`steelbore-high-contrast`** — every foreground token ≥7:1 on Void Navy.
Lifts only the four tokens that need it; the lifted hexes are
accessibility-derived, not brand colors, and may not be used outside the
variant:

| Theme token | Base hex  | Variant hex   | vs Void Navy |
|-------------|-----------|---------------|--------------|
| `accent`    | Plasma Orange | **Plasma Orange Lift** | 8.70:1       |
| `structure` | Pulse Violet | **Pulse Violet Lift** | 9.19:1       |
| `error`     | Mars Red | **Mars Red Lift** | 8.08:1       |
| `warning`   | Plasma Magenta | **Plasma Magenta Lift** | 8.66:1       |

All other tokens carry over verbatim, and alias tokens follow their bases:
`focus` stays Acid Lime; `border` follows `structure` to Pulse Violet Lift
(see `assets/steelbore.toml`). In this variant every lifted token also
clears 4.5:1 on both surfaces (weakest: Mars Red Lift on Quantum Blue, 5.77:1), so
the † restrictions do not apply — the variant is strictly safer.

**`steelbore-mono`** — 4-bit ANSI only, selected explicitly or via `NO_COLOR`.
Maps roles to conventional ANSI slots (success→green, error→red,
warning→yellow, structure→blue, focus→reverse-video), deferring hue entirely
to the user's terminal palette.

### Light palettes (§11.3.11, v2.21)

Each dark §11.1 palette has a **light counterpart** — `steelbore-dawn` for
Modern, `<palette>-light` for the rest — with its own `-high-contrast`
reading, a 16-colour `ansi` table and a WezTerm scheme. They keep the dark
palette's hues, deepened to read on a light canvas; Hanzo Steel Light is the
deliberate exception (a yellow canvas, Hanzo Ink on Hanzo Yellow, with a
crimson accent). They are **RECOMMENDED** — listed in `[meta] light-set`,
SHOULD-register, not part of the must-register set — and every dark palette
pairs to its own light palette in `[resolution.pair]` and back. Classic has no
light palette and still pairs to NavyWhite.

- **†Restricted accents.** Dawn Plasma (Dawn), Biolume Lime Deep (Biolume
  Light) and Erin Deep (Green Light, on `surface-alt` only) keep their hue at
  ≥3:1 but not 4.5:1, so they are large-text, icon and non-text-UI only, under
  the same `accent-restriction` rule as Blue's Electric Blue. The
  `-high-contrast` readings and the CVD siblings use AA accents.
- **Light ANSI.** Slots 1/2/3 alias error/success/warning; slot 4 is the
  accent when it is blue, otherwise structure or a blue of its own; slot 7 is
  `surface-alt` and slot 15 `surface` — the light fills, exempt from the
  4.5:1 slot floor exactly as the CVD gate exempts them on a light canvas.

### Color-vision-deficiency siblings (v2.18, extended v2.20 and v2.21)

**`<base>-cvd`** and **`<base>-cvd-high-contrast`** are siblings for users with
color-vision deficiency (CVD) — selected by `cvd = true` in the theme
declaration or a pinned slug, never by default and never by `--accessible`.
Thirty-eight ship, listed in `[meta] cvd-set`: a `-cvd` / `-cvd-high-contrast`
pair for each of the nineteen conforming bases that need one — Modern and
NavyWhite (v2.18), then Blue, Magnetar, Biolume, Tokyo Night, Hanzo Steel,
BlackPinkPanther, Green and Green Alt (v2.20), then the nine light palettes
that are not CVD-native (v2.21; their siblings keep slot 4 on the accent, as
the dark siblings do). `[resolution.cvd]` maps each
base to its sibling; a base with no sibling falls through to its own themes.
None is defined for `steelbore-mono` (achromatic — hue carries nothing),
Classic (legacy six-role contract, §11.2), the §11.5 fidelity palettes
(recorded verbatim), or the CVD-native Umbra and Umbra CVD Light (each is its
own reading).

- **Same canvas and surfaces as the base**; only tokens that collapse under
  simulated CVD change. Dark: `accent` → Spectra Sky (Plasma Orange drops to
  3.34:1 on Quantum Blue under protanopia), `success` → Aurora Teal, `error` →
  Signal Coral, `warning` → Solar Amber, `structure` → Pulse Violet Lift.
  Light: `accent`/`focus`/`info` → Lunar Indigo, `success` → Lagoon Deep,
  `error` → Garnet Deep, `warning` → Umber Deep. The `-high-contrast` readings
  take their own lifts from the TOML — never the non-CVD lifts, which
  re-collapse the pairs the sibling separates.
- **v2.20 siblings.** Each keeps its base's canvas, surfaces and as many role
  tokens as the gate allows; every changed hex is a named swatch in its base's
  `[palettes.<base>]` table, commented "cvd siblings only" or "`<slug>` only".
  Notable moves: Blue's †restricted Electric Blue accent becomes Ion Blue,
  which passes AA as text; **Hanzo Steel's** accent, structure and warning
  were all golds that merge under CVD, so its `-cvd` accent lifts to Pale
  Gold, structure moves to Citron Steel and warning to Tsuba Bronze; Green
  and Green Alt move `structure` off the green axis that `success` occupies.
- **Extra roles.** Each sibling also binds `[themes.<slug>.extended]` (`info`,
  `diff-add`, `diff-remove`, `diff-change`) and `[themes.<slug>.ansi]`
  (`color0`–`color15`; red/green/blue alias error/success/accent).
- **Gate (§11.1.1; parameters in the TOML's `[cvd]` table):** Machado (2009)
  simulation in linear sRGB — protan/deutan/tritan at severity 1.0 and 0.6,
  plus normal vision; CIEDE2000 ≥12 between every gated pair (the maintainer's
  threshold, **not** a WCAG number); WCAG 2.2 text ≥4.5:1 on all three
  backgrounds (≥7:1 on the canvas for any gated `-high-contrast`), non-text ≥3:1; and
  **perceived** contrast after simulation ≥4.5:1 on the canvas, ≥3:1 on the
  surfaces. Achromatopsia is reported, never gated. The gate and the
  design/search tool are maintainer tooling in the Construct repository, not
  part of this bundle: the CI gate is
  [`.github/check-palette-cvd.py`](https://github.com/Spacecraft-Software/Construct/blob/main/.github/check-palette-cvd.py), and the
  design/search tool is [`tools/steelbore-cvd`](https://github.com/Spacecraft-Software/Construct/blob/main/tools/steelbore-cvd) (Rust),
  fed by `check-palette-cvd.py --export`. Every theme listed in `[meta] cvd-set`
  and `cvd-native` in `assets/steelbore.toml` has already passed the gate; the
  other themes are not gated.
- Hexes are accessibility-derived, not brand colors, and are never used outside
  their sibling. The §18.2.1 status tags stay mandatory in every theme.
- **CVD-native palettes (v2.19).** A palette whose *own* tokens pass the gate
  needs no sibling. It is listed in `[meta] cvd-native` (with its
  `-high-contrast` sibling), gated exactly like `cvd-set`, and mapped to
  itself in `[resolution.cvd]`, so `cvd = true` keeps it (with accessible mode,
  its `-high-contrast` sibling). It binds the same `extended` and `ansi`
  tables (red/green/yellow/blue alias error/success/warning/accent). It is an
  ordinary §11.3 alternate otherwise: declarable under §11.4 and in the
  must-register set. **Steelbore Umbra** is the first; since v2.20 its slugs
  carry the marker — `steelbore-umbra-cvd` and
  `steelbore-umbra-cvd-high-contrast` (renamed from v2.19's `steelbore-umbra`,
  a breaking slug change). Its light counterpart `steelbore-umbra-cvd-light`
  (v2.21) is CVD-native too.

## System theme resolution & declaration (§11.6)

Added in v1.45. §11 says *which colors*; §11.6 says **which member of the family
renders on this machine, right now**. Binds GUI, TUI and CLI alike — a CLI
already honors `NO_COLOR`, so it already has a theme.

**Register twenty-three, author against one.** `[meta] registered-set` in
`steelbore.toml` is the authoritative list: the eleven conforming palettes, each
with its `-high-contrast` sibling, plus `steelbore-mono`. Classic is **not** in
it — it binds the legacy six-role contract and carries an `info` token that is
not one of §11.1's eleven roles. The CVD siblings in `[meta] cvd-set` (v2.18)
and the light palettes in `[meta] light-set` (v2.21) are **SHOULD-register**. Registering is not defaulting: the default stays
the project's §11.4 palette.

**Two-stage resolution.** Stage 1 picks a base palette; stage 2 picks a variant
*of that palette*. An accessibility signal therefore chooses a sibling, never a
palette, and can never silently change the brand.

| Stage 1 — base palette | Stage 2 — variant overlay |
|---|---|
| 1. `--theme=<slug>` / `[theme] name` in config | 1. A pinned `-high-contrast`/`-cvd`/`-cvd-high-contrast`/`-mono` slug |
| 2. per-user `$XDG_CONFIG_HOME/steelbore/theme.toml` `active` | 2. `NO_COLOR` ⇒ `steelbore-mono` |
| 3. `SPACECRAFT_THEME=<slug>` (a slug, never a boolean) | 3. `cvd = true` ⇒ `<base>-cvd`, or `<base>-cvd-high-contrast` with 4 or 5; a CVD-native base stays itself (or its `-high-contrast`); otherwise falls through |
| 4. system `/etc/steelbore/theme.toml` `active` | 4. §18.1 accessible mode ⇒ `<base>-high-contrast` |
| 5. platform light/dark preference (GUI only) | 5. platform high contrast ⇒ `<base>-high-contrast` |
| 6. the project's §11.4 palette — `steelbore` if none | 6. the stage-1 palette itself |

An unusable slug is **skipped, never fatal** — resolution falls one source lower,
so a typo in `/etc` never leaves a machine without a working interface. Fidelity
slugs resolve at stage-1 source 1 only. Resolved theme, deciding source and
overlay are reported under `--verbose`, including a CVD request that fell
through. CVD wins for color; accessible mode still drives behavior. The per-user file outranks the variable
because it is the user's own choice, while the variable is usually the OS
re-exporting its system selection.

**Light and dark.** Since v2.21 each dark palette has its own light palette
(§11.3.11), and NavyWhite stays the family light default; either way a light
preference is answered by rendering a *different palette*. That is legal
because §11.4 forbids **combining** tokens, and a switch combines nothing: the
whole set is replaced at once and the canvas travels with the palette. The switch
must be **atomic and whole-surface** — an app that cannot do that resolves once
at startup and holds. Read polarity and counterparts from
`[resolution.polarity]` / `[resolution.pair]`; never hardcode the mapping.

**The declaration is a file**, so a CLI in a text console can read it —
the per-user `$XDG_CONFIG_HOME/steelbore/theme.toml` (source 2) and the system
`/etc/steelbore/theme.toml` (source 4); every key but `active` is merged from the
highest-precedence file that supplies it. It carries **slugs,
never colors**: the OS declares *which* theme, values come from this skill.
An absent file is *no declaration* at its source; `active = "steelbore"` is a
declaration *of Modern*. Paths and the variable name are in `[resolution]` —
`SPACECRAFT_THEME`, never `STEELBORE_THEME` (already a boolean shell flag).

## Steelbore Classic (§11.2)

The pre-v1.34 six-token palette, **preserved as a named family member** — it
was briefly retired at v1.34 and reinstated at v1.35. Shares Void Navy with
Modern, keeps its **legacy six-role contract** (`background`, `foreground`,
`accent`, `success`, `error`, `info`), and defines **no surface class**, so
§11.0.1 does not apply and every foreground is measured against Void Navy
alone.

| Role         | Token          | vs Void Navy |
|--------------|----------------|--------------|
| `background` | Void Navy      | (canvas)     |
| `foreground` | Molten Amber   | 7.64:1       |
| `accent`     | Steel Blue     | 4.77:1       |
| `success`    | Radium Green   | 14.87:1      |
| `error`      | Red Oxide      | 6.74:1       |
| `info`       | Liquid Coolant | 14.74:1      |

`steelbore-classic-high-contrast` lifts `accent` → Steel Blue Lift (8.73:1) and
`error` → Red Oxide Lift (8.41:1). Classic's token-on-token failures are severe —
Molten Amber on Red Oxide 1.13:1, Radium Green on Liquid Coolant 1.01:1.

## Alternate palettes (§11.3)

Ten alternates, each anchored on two fixed colors that never change. Full
role tables and three-background matrices are in
[`assets/steelbore.toml`](assets/steelbore.toml); anchors and headline
characteristics:

| Palette | Canvas anchor | Accent anchor | Notes |
|---------|---------------|---------------|-------|
| Blue | Orbit Navy | Electric Blue | Electric Blue is **†restricted** — 3.91:1, large text / icons / non-text UI only |
| Magnetar | Core Black | Plasma Magenta | No restricted pairings; accent shares a hex with Modern's `warning` |
| Biolume | Circuit Navy | Solar Lime | `surface-alt` is *darker* than canvas (Ambient Black); Lime Shadow is the pressed state, not a role token |
| NavyWhite | Pearl Silver | Lunar Navy | **Light canvas.** Accent/status hues are deepened for AA; high contrast *darkens*. Source tints (Cerulean Edge (tint), Success Green (tint), Crimson Pulse (tint), Amber Signal (tint)) are non-text fills only |
| Tokyo Night | Night | Tokyo Blue | Upstream theme registered verbatim; no restricted pairings. Comment Slate (upstream) is 2.76:1 and not bindable to a role token |
| Hanzo Steel | Sumi Black | Hanzo Gold | **Pure-black canvas** — the family's only one. No restricted pairings; high contrast lifts `error` alone. Crimson Edge is the source red deepened for AA |
| BlackPinkPanther | Runway Black | Hot Pink | **Slug reused at v2.08** — it named the violet palette now called Magnetar. Black/white/hot pink after the Victoria's Secret main brand. Surfaces are pink-tinted (Backlit Rose), not neutral black: backlit pink is the dominant field and glossy black the frame. Glowing Pink is the pressed state |
| Green | Vampire Black | Erin | **Erin is the `foreground`**, not the accent — body text is the green, as in the films' terminals (Classic sets the precedent). Rain Head carries `accent`/`focus`. Three source greens are non-role fills; none reaches the text floor |
| Green Alt | Vampire Black | Erin | Same colours as Green with the two brightest roles swapped: neutral Rain Wash foreground, Erin as accent. A project picks one, never both |
| Umbra | Umbral Black | Corona Sky | **CVD-native** (v2.19) — its own tokens pass the §11.1.1 CVD gate, so it has no `-cvd` sibling and `cvd = true` keeps it. Retuned from the GLM Umbra proposal. No restricted pairings; high contrast lifts `structure`/`border` and `error` |

## Typography companion (§12)

Colors ship with type: **Share Tech Mono** (headings) and **Inconsolata**
(body/code), both OFL; system `monospace` fallback. Never proprietary fonts.

## Shipped machine-readable artifacts

| File | What it is |
|------|------------|
| [`assets/steelbore.toml`](assets/steelbore.toml) | **The canonical contract for the whole family** — `[palettes.*]` for all twenty-four, `[themes.*]` (85 themes: twenty-two conforming palettes with their `-high-contrast` siblings, two §11.5 fidelity palettes, `steelbore-mono`, and the thirty-eight CVD siblings with their `extended`/`ansi` tables — the CVD-native Umbra themes and the light palettes carry those tables too), `[cvd]` (the §11.1.1 gate parameters), `[meta] cvd-set` / `cvd-native`, `[resolution.cvd]` with measured per-background contrast tables and per-palette rules, plus `[resolution]` / `[resolution.polarity]` / `[resolution.pair]` for §11.6 and `[typography]`. `[meta] registered-set` is the §11.6.1 must-register list; `[meta] light-set` the light palettes (SHOULD). Copy or parse it; never retype hexes. |
| [`assets/steelbore.scm`](assets/steelbore.scm) | **Generated** Guile mirror of `steelbore.toml` — module `(steelbore)`, exporting `steelbore-meta`, `steelbore-themes`, `steelbore-resolution`, and the `steelbore-theme-ref` / `steelbore-polarity` / `steelbore-counterpart` accessors (each raising on an unknown slug, per §11.6.5's evaluate-time validation). Exists because Guix evaluates system configuration in plain Guile and Guile has no TOML reader; Nix reads the TOML directly and needs no mirror. **Never edit it** — regenerate with [`.github/generate-steelbore-scm.py`](https://github.com/Spacecraft-Software/Construct/blob/main/.github/generate-steelbore-scm.py) (Construct repository, not in this bundle); CI fails on drift. |
| [`assets/wezterm/`](assets/wezterm/) | **Generated** WezTerm color schemes for every theme with an `ansi` table — the thirty-eight CVD siblings, the four CVD-native Umbra themes and the eighteen other light themes (`<slug>.toml`; install to `~/.config/wezterm/colors/`). Rendered from `steelbore.toml` by [`.github/check-palette-cvd.py`](https://github.com/Spacecraft-Software/Construct/blob/main/.github/check-palette-cvd.py) `--write-wezterm` (Construct repository, not in this bundle); CI fails on drift. |
| [`assets/spacecraft.css`](assets/spacecraft.css) | The canonical Spacecraft HTML theme for `texi2any --css-include`. The copies in `standard/` and `spacecraft-texinfo-document/assets/` are synced derivatives — edit this one first, keep all three byte-identical. |

## Where application rules live

| Applying colors to… | Load |
|---------------------|------|
| Documents (DOCX/ODT/PDF heading map, page setup) | `spacecraft-document-format` + `spacecraft-brand-guidelines` |
| IDE / terminal / editor themes | `spacecraft-theme-factory` |
| Accessible mode, toggles, screen readers | `spacecraft-accessibility-support` |
| Full Standard compliance audit | `spacecraft-steelbore-standard` |

*— Built by Spacecraft Software —*
