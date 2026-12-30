<!--
SPDX-License-Identifier: GPL-3.0-or-later
Copyright (C) 2026 Mohamed Hammad & Spacecraft Software
-->

# §11 — Color Palettes (full text)

Split out of `SKILL.md` for on-demand loading; this is the normative §11
text, unaltered. The skill body carries the gating rules and points here
for the palettes themselves, their role tokens, and the contrast work.

Machine-readable values live in the `steelbore-color-palette` skill's
`assets/steelbore.toml` — §11.4 requires values be read from there, never
retyped into application code.

---

## §11 — Spacecraft Software Color Palettes (WCAG-Compliant)

Spacecraft Software ships a **palette family**. Every palette declares exactly
one **canvas**, a full set of §11.1 role tokens, and a verified contrast
matrix.

**`Steelbore Modern` is the default and canonical palette.** Every artifact
uses Modern unless its project explicitly declares an alternate under §11.4.

| Theme slug | Palette | Canvas | Polarity | Status |
|---|---|---|---|---|
| `steelbore` | Steelbore Modern | Void Navy | Dark | **Default** — all artifacts unless declared |
| `steelbore-classic` | Steelbore Classic | Void Navy | Dark | Legacy contract (§11.2) |
| `steelbore-blue` | Steelbore Blue | Orbit Navy | Dark | Alternate (§11.3) |
| `steelbore-magnetar` | Steelbore Magnetar | Core Black | Dark | Alternate (§11.3) |
| `steelbore-biolume` | Steelbore Biolume | Circuit Navy | Dark | Alternate (§11.3) |
| `steelbore-navywhite` | Steelbore NavyWhite | Pearl Silver | **Light** | Alternate (§11.3) — the family light default |
| `tokyonight` | Tokyo Night | Night | Dark | Alternate (§11.3) |
| `steelbore-hanzosteel` | Steelbore Hanzo Steel | Sumi Black | Dark | Alternate (§11.3) |
| `steelbore-blackpinkpanther` | Steelbore BlackPinkPanther | Runway Black | Dark | Alternate (§11.3) — slug reused at v2.08 |
| `steelbore-green` | Steelbore Green | Vampire Black | Dark | Alternate (§11.3) |
| `steelbore-greenalt` | Steelbore Green Alt | Vampire Black | Dark | Alternate (§11.3) |
| `steelbore-umbra-cvd` | Steelbore Umbra | Umbral Black | Dark | Alternate (§11.3) — CVD-native (v2.19) |
| `steelbore-dawn` | Steelbore Dawn | Dawn Haze | **Light** | Light palette (§11.3.11, v2.21) |
| `steelbore-blue-light` | Steelbore Blue Light | Arctic Haze | **Light** | Light palette (§11.3.11, v2.21) |
| `steelbore-magnetar-light` | Steelbore Magnetar Light | Magnetar Haze | **Light** | Light palette (§11.3.11, v2.21) |
| `steelbore-biolume-light` | Steelbore Biolume Light | Biolume Haze | **Light** | Light palette (§11.3.11, v2.21) |
| `tokyonight-light` | Tokyo Night Light | Tokyo Day Haze | **Light** | Light palette (§11.3.11, v2.21) |
| `steelbore-blackpinkpanther-light` | BlackPinkPanther Light | Panther Blush | **Light** | Light palette (§11.3.11, v2.21) |
| `steelbore-green-light` | Steelbore Green Light | Matrix Paper | **Light** | Light palette (§11.3.11, v2.21) |
| `steelbore-greenalt-light` | Steelbore Green Alt Light | Matrix Paper | **Light** | Light palette (§11.3.11, v2.21) |
| `steelbore-umbra-cvd-light` | Steelbore Umbra CVD Light | Umbra Dawn | **Light** | Light palette (§11.3.11, v2.21) — CVD-native |
| `steelbore-hanzosteel-light` | Hanzo Steel Light | Hanzo Yellow | **Light** | Light palette (§11.3.11, v2.21) |

**Polarity** is normative content: §11.6.2 pairs a dark palette with a light one
so an application can follow the platform's color-scheme preference.

### §11.0 — Steelbore Modern (canonical palette)

The permitted colors for Steelbore Modern (the **Steelbore 2** generation):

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
Steelbore Modern**, and Modern is the default, so Void Navy is the background
of every artifact that has not declared an alternate under §11.4. Within a
palette the canvas is non-negotiable: surface-class tokens are *fills placed
on* the canvas, never replacements for it. Mixing tokens across palettes is
forbidden (§11.4).

### §11.0.1 — The Surface Class

New in Steelbore 2. Surface tokens carry the following hard rules:

- Surface tokens are **never text colors**. Quantum Blue is 1.40:1 and Deep
  Matrix 1.14:1 against Void Navy — both are illegible as foregrounds anywhere.
- A surface's edge against the canvas (1.40:1 / 1.14:1) does not meet the 3:1
  non-text floor. Where the boundary is meaningful, it **must** be drawn — a
  Pulse Violet border (5.51:1 vs canvas) is the canonical edge.
- Surfaces never nest on each other without a measured boundary.

### §11.0.2 — Scope of the Contrast Guarantee

Every foreground token is verified with the WCAG relative-luminance formula
against all three backgrounds it may legally appear on. AA floors: **4.5:1**
normal text (1.4.3); **3:1** large text and non-text UI (1.4.3, 1.4.11).
EN 301 549 V4.1.1 clause 11 (11.1.4.3, 11.1.4.11) inherits the same criteria
for non-web software; the EAA has been enforceable since 2025-06-28.

| Foreground     | vs Void Navy | vs Quantum Blue | vs Deep Matrix |
|----------------|--------------|-----------------|----------------|
| Platinum Mist  | 15.09:1      | 10.78:1         | 13.27:1        |
| Plasma Orange  | 6.66:1       | 4.76:1          | 5.85:1         |
| Pulse Violet   | 5.51:1       | **3.93:1** †    | 4.84:1         |
| Acid Lime      | 16.75:1      | 11.97:1         | 14.73:1        |
| Mars Red       | 5.77:1       | **4.12:1** †    | 5.07:1         |
| Plasma Magenta | 6.41:1       | 4.58:1          | 5.63:1         |

† **Restricted pairings.** On Quantum Blue, Pulse Violet and Mars Red fall
below 4.5:1 and are limited to **large text (≥18.66 px bold / ≥24 px regular),
icons, and non-text UI** (≥3:1). Normal-size error prose on a surface is set in
Platinum Mist carrying the mandatory `[ERROR]` tag (§18.2), with Mars Red as
border or icon accent only.

The guarantee covers the eighteen pairings in the matrix above **only**, and
only for Steelbore Modern. **Every palette carries its own verified matrix** —
§11.2 for Classic, §11.3 for the alternates — measured the same way against
that palette's own canvas and surfaces. Foreground tokens paired with *each
other* mostly fail the 3:1 floor (Acid Lime on Platinum Mist is 1.11:1; Plasma
Orange on Mars Red is 1.15:1). Therefore:

- Rendering palette-colored **text on a palette-colored fill** (chip, badge,
  filled button, selected row) is **forbidden** unless that specific pair is
  measured at ≥4.5:1 for text, or ≥3:1 for non-text boundaries.
- Color may never be the **sole** carrier of meaning — every colored status
  also carries a text tag or symbol (§18.2). `[OK]` `[WARN]` `[ERROR]` `[INFO]`.
- The visible **focus indicator** is Acid Lime (16.75:1) — comfortably above
  the 3:1 indicator floor, satisfying WCAG 2.2 §2.4.11 on every background.

For document/file generation → load the `spacecraft-document-format` skill.
For IDE/terminal themes → load the `spacecraft-theme-factory` skill.

### §11.1 — Steelbore Theme (Application Theming Standard)

When building a new Spacecraft Software application (GUI, TUI, or web), all palette
references **must** be accessed through a named theme called **`Steelbore`** rather than
referenced as bare hex literals. The `Steelbore` theme is the canonical color contract:

| Theme token   | Maps to palette token |
|---------------|-----------------------|
| `background`  | Void Navy             |
| `surface`     | Quantum Blue          |
| `surface-alt` | Deep Matrix           |
| `foreground`  | Platinum Mist         |
| `accent`      | Plasma Orange         |
| `structure`   | Pulse Violet          |
| `success`     | Acid Lime             |
| `error`       | Mars Red              |
| `warning`     | Plasma Magenta        |
| `focus`       | Acid Lime             |
| `border`      | Pulse Violet          |

**Rationale:** isolating palette references behind the `Steelbore` theme name makes it
trivial for end users to substitute a custom theme without touching application logic —
swap the theme, not every hex literal.

- The theme file/module **must** be named `steelbore` (snake_case) in the project's
  theme registry, configuration layer, or equivalent (e.g., `themes/steelbore.json`,
  `steelbore.toml`, a Rust `Theme::Steelbore` variant).
- Hard-coding palette hex values directly in UI logic is **forbidden** for new apps.
  Use theme tokens exclusively.
- Existing apps are encouraged but not required to migrate; new apps are required.
  Apps still shipping the v1.33 six-token palette remain compliant until their
  next minor release, after which the Steelbore 2 contract applies.

#### §11.1.1 — Accessibility Variants (additive siblings)

`steelbore` is and remains the **sole default theme**. The variants below are
**additive siblings** in the same registry, selected only by explicit user action
or by the §18.1 accessible-mode toggle. They never alter, replace, or take
precedence over `steelbore`, and the §11 canonical palette is unchanged.

| Variant | Selected by | Behavior |
|---------|-------------|----------|
| `steelbore` | **Default** — always, unless overridden | Canonical §11 palette, unchanged |
| `<palette>-high-contrast` | §18.1 accessible mode, or explicit selection | Every foreground role token lifted to ≥7:1 (WCAG AAA) on that palette's canvas |
| `steelbore-mono` | Explicit selection, or `NO_COLOR` | 4-bit ANSI only — defers to the user's terminal palette |
| `<palette>-cvd` | `cvd = true` (§11.6.4), or explicit selection | Tokens that collapse under simulated CVD replaced; same canvas (v2.18) |
| `<palette>-cvd-high-contrast` | `cvd = true` plus accessible mode or platform high contrast | The CVD sibling with every text role ≥7:1 on the canvas (v2.18) |

`steelbore-high-contrast` lifts **only the four tokens that need it**; tokens
already ≥7:1 carry over untouched:

| Theme token  | Base token     | Variant token           | Contrast vs Void Navy |
|--------------|----------------|-------------------------|-----------------------|
| `background` | Void Navy      | (unchanged)             | (canvas)              |
| `foreground` | Platinum Mist  | (unchanged)             | 15.09:1               |
| `accent`     | Plasma Orange  | **Plasma Orange Lift**  | 8.70:1                |
| `structure`  | Pulse Violet   | **Pulse Violet Lift**   | 9.19:1                |
| `success`    | Acid Lime      | (unchanged)             | 16.75:1               |
| `error`      | Mars Red       | **Mars Red Lift**       | 8.08:1                |
| `warning`    | Plasma Magenta | **Plasma Magenta Lift** | 8.66:1                |

Only `accent`, `structure`, `error`, and `warning` shift; the other tokens are
§11 values verbatim, with alias tokens following their bases (`focus` stays
Acid Lime; `border` follows `structure` to Pulse Violet Lift, keeping every
foreground-class role token ≥7:1). In the variant, all four lifted tokens also clear 4.5:1
on both surfaces (weakest pairing: `error` Mars Red Lift on Quantum Blue, 5.77:1),
so the §11.0.2 † restrictions do not apply under high contrast. **Void Navy
remains the background in every variant** — high contrast comes from lifting
foregrounds, never from abandoning the canvas. The lifted hexes are
accessibility-derived lifts of existing role tokens, not new brand colors, and
may not be used outside the variant.

##### Color-vision-deficiency siblings (v2.18)

A **color-vision-deficiency (CVD) sibling** is a third kind of additive sibling,
beside high contrast and mono. The §18.2.1 tags keep every palette *compliant* for a
color-blind reader but do not keep its color channel *informative*: under
simulation every palette has at least one role pair a protanope, deuteranope or
tritanope cannot tell apart, and Modern's `error` (Mars Red) falls below 4.5:1 once
a protanope sees it. CVD is a property of the person, not the project — a sibling
the user selects, never a new default, brand, or §11.4 palette.

- **Naming.** `<base>-cvd` is the CVD sibling of `<base>`; `<base>-cvd-high-contrast`
  its high-contrast reading, rendered when the user asked for both (§11.6.3 stage 2).
  A sibling keeps its base's canvas and both surfaces verbatim.
- **Coverage (v2.18, extended v2.20 and v2.21):** v2.18 covered `steelbore` and
  `steelbore-navywhite` (the dark and light defaults), so a §11.6.2 switch keeps
  the property; v2.20 adds `steelbore-blue`, `steelbore-magnetar`,
  `steelbore-biolume`, `tokyonight`, `steelbore-hanzosteel`,
  `steelbore-blackpinkpanther`, `steelbore-green` and `steelbore-greenalt` —
  twenty sibling themes; v2.21 adds siblings for the nine light palettes that
  are not CVD-native (§11.3.11) — thirty-eight in all. None exists for `steelbore-mono` (achromatic),
  `steelbore-classic` (legacy six-role contract, §11.2), the §11.5 fidelity
  palettes (verbatim, never adopted), or a CVD-native palette (its own CVD
  reading). A palette with no sibling falls through to its base plus the
  §18.2.1 tags.
- **Not brand colors.** Every hex a sibling introduces is accessibility-derived, like
  a lift, and may not be used outside it. Values live in `steelbore.toml`;
  `[meta] cvd-set` lists the siblings and `[resolution.cvd]` maps base → sibling.
- **CVD-native palettes (v2.19).** A palette whose *own* role tokens pass the
  method below needs no sibling: it is listed in `[meta] cvd-native` with its
  `-high-contrast` sibling, gated exactly like `cvd-set`, and mapped to itself in
  `[resolution.cvd]`, so `cvd = true` keeps it. Otherwise an ordinary §11.3
  alternate — declarable under §11.4, registered under §11.6.1. Steelbore Umbra
  (§11.3.10) is the first.
- **Roles beyond the eleven.** A sibling also binds `info`, the diff trio
  (`diff-add`, `diff-remove`, `diff-change`) and the sixteen ANSI slots; ANSI red,
  green and blue alias `error`, `success` and `accent`.

**Method (normative; CI-gated on every theme in `cvd-set` and `cvd-native`):**

| Concern | Rule |
|---|---|
| **Simulation** | Machado, Oliveira & Fernandes (2009) in **linear** sRGB (decode, matrix, clamp, re-encode to 8 bits). Protan/deutan/tritan at severity 1.0 and 0.6, plus normal vision. Achromatopsia **reported, never gated** |
| **Separability** | CIEDE2000 (CIE/ISO 11664-6) ≥12 between every gated pair, under normal vision and every gated simulation. 12 is the **maintainer's chosen design threshold**, not a WCAG number — WCAG defines no color-difference criterion |
| **Gated pairs** | Every pair of `success`/`warning`/`error`/`info`; `accent` vs `error`/`warning`/`success`; `structure` vs `success`/`warning`/`error`; the three diff pairs; ANSI (1,2), (2,3), (1,3), (1,5), (4,6) and their brights |
| **Contrast** | WCAG 2.2: text roles ≥4.5:1 on canvas and both surfaces, ≥7:1 on the canvas for `-cvd-high-contrast` or a CVD-native `-high-contrast`; `focus`/`border` ≥3:1; ANSI 1–15 ≥4.5:1 on canvas (slot 0 exempt; on a light canvas also fill slots 7, 15) |
| **Perceived contrast** | The WCAG ratio of the *simulated* pair, every gated simulation: ≥4.5:1 on canvas, ≥3:1 on surfaces |

**The v2.18 siblings** (token names; ratios vs each sibling's canvas — values in `steelbore.toml`):

| Role | `steelbore-cvd` | `-cvd-high-contrast` | `steelbore-navywhite-cvd` | `-cvd-high-contrast` |
|---|---|---|---|---|
| `foreground` | Platinum Mist 15.09:1 | Platinum Mist 15.09:1 | Lunar Navy 14.09:1 | Lunar Navy 14.09:1 |
| `accent` | **Spectra Sky** 8.56:1 | **Spectra Sky** 8.56:1 | **Lunar Indigo** 10.41:1 | **Lunar Indigo Lift** 7.47:1 |
| `structure` | Pulse Violet Lift 9.19:1 | **Periwinkle Vector** 7.10:1 | Lunar Navy Soft 12.36:1 | **Abyssal Violet** 14.83:1 |
| `success` | **Aurora Teal** 15.46:1 | **Aurora Teal** 15.46:1 | **Lagoon Deep** 5.90:1 | **Lagoon Lift** 10.61:1 |
| `error` | **Signal Coral** 7.73:1 | **Signal Coral Lift** 7.92:1 | **Garnet Deep** 5.42:1 | **Garnet Lift** 7.02:1 |
| `warning` | **Solar Amber** 13.26:1 | **Corona Yellow** 15.93:1 | **Umber Deep** 8.61:1 | **Umber Lift** 8.41:1 |
| `focus` | Acid Lime 16.75:1 | Acid Lime 16.75:1 | Lunar Indigo 10.41:1 | Lunar Indigo Lift 7.47:1 |
| `border`, `info` | follow `structure` | follow `structure` | `border` → `structure`; `info` → `accent` | as base |

- **Why the dark accent leaves Plasma Orange:** it drops to 3.34:1 on Quantum Blue
  under protanopia, and orange vs any red `error` stays under the bar for deutan and
  tritan. The sibling uses a sky blue and moves `warning` off Plasma Magenta, which
  collapses into Pulse Violet under protanopia.
- **Why the light accent leaves Cerulean Deep:** it collides with any CVD-safe
  `success` under tritanopia; the light sibling uses Lunar Indigo and a lightness ladder.
- **What it does not fix:** achromatopsia (worst pairs ΔE00 ≈1). Simulation is a
  model, not a person — §18.2.1's tags stay mandatory in every theme.

**The v2.20 siblings** (token names; the roles that move against the base theme;
worst gated ΔE00 `-cvd` / `-cvd-high-contrast` — values in `steelbore.toml`,
every new hex a named swatch in its base palette):

| Base | `-cvd` changes | `-cvd-high-contrast` changes | Worst ΔE00 |
|------|----------------|------------------------------|------------|
| `steelbore-blue` | accent Ion Blue, success Nebula Teal | accent Azure Bright, structure Azure Hue, success Aurora Moss, error Ember Rose, warning Solar Amber Lift | 12.8 / 13.0 |
| `steelbore-magnetar` | success Mint Pulse | accent Magenta Lift, success Mint Pulse Lift, error Ember Glow | 13.1 / 12.4 |
| `steelbore-biolume` | error Ember Coral, warning Solar Sand | success Biolume Teal Lift, error Ember Coral Lift, warning Solar Sand Lift | 12.2 / 13.0 |
| `tokyonight` | success Bamboo Green, error Sakura Rose, warning Lantern Bronze | accent Tokyo Blue Lift, success Bamboo Lift, error Sakura Lift, warning Lantern Bronze Lift | 13.0 / 12.2 |
| `steelbore-hanzosteel` | accent Pale Gold, structure Citron Steel, success Jade Signal, error Crimson Glint, warning Tsuba Bronze | accent Pale Gold Lift, structure Antique Gold, success Jade Edge, error Crimson Glint Lift, warning Forged Gold | 13.0 / 13.0 |
| `steelbore-blackpinkpanther` | accent Spotlight Pink, structure Flamingo Flash, success Mint Glow, error Peach Ember | accent Spotlight Lift, structure Flamingo Flash Lift, error Runway Coral, warning Marquee Amber, focus Hot Pink Lift | 13.1 / 13.0 |
| `steelbore-green` | structure Lucky Jade, success Chartreuse Code, error Signal Rose | structure Lucky Mint, success Cascade Lift, error Signal Mauve, warning Solar Amber Bright | 13.0 / 13.0 |
| `steelbore-greenalt` | accent Erin Prime, structure Moss Code, error Rain Rose, warning Rain Sand | accent Erin Prime Lift, structure Rain Sage, success Cascade Code, error Rain Rose Lift, warning Rain Sand Lift | 13.0 / 13.0 |

- **Hanzo Steel's accent turns pale.** Its accent, structure and warning are all
  golds that merge under protanopia and deuteranopia; the `-cvd` accent lifts to
  Pale Gold, structure moves toward citron, warning drops to a bronze — the
  largest identity change in the set.
- **Blue loses its restriction.** The `-cvd` accent, Ion Blue, clears 4.5:1 on all
  three backgrounds, so the sibling has none of Electric Blue's † pairings.
- **Green and Green Alt** move `structure` off the green axis `success` holds
  (the two merge under tritanopia).


### §11.2 — Steelbore Classic Color Palette

The original six-token palette, **preserved as a named family member** — not
retired. (It was briefly retired at v1.34; v1.35 reinstates it.) Shares Void
Navy with Modern, keeps its **legacy six-role contract**, and defines **no
surface class**, so §11.0.1 does not apply and every foreground is measured
against Void Navy alone.

| Role         | Token          | vs Void Navy |
|--------------|----------------|--------------|
| `background` | Void Navy      | (canvas)     |
| `foreground` | Molten Amber   | 7.64:1       |
| `accent`     | Steel Blue     | 4.77:1       |
| `success`    | Radium Green   | 14.87:1      |
| `error`      | Red Oxide      | 6.74:1       |
| `info`       | Liquid Coolant | 14.74:1      |

`steelbore-classic-high-contrast` lifts `accent` → Steel Blue Lift (8.73:1) and
`error` → Red Oxide Lift (8.41:1); the other four are already ≥7:1. Classic's
token-on-token failures are severe — Molten Amber on Red Oxide 1.13:1,
Radium Green on Liquid Coolant 1.01:1.

### §11.3 — Alternate Palettes

Ten alternates, each anchored on two colors that never change, each verified
against its own canvas and surfaces. Full role tables and three-background
matrices live in the `steelbore-color-palette` skill's
`assets/steelbore.toml`; every token clears 4.5:1 on all three of its
backgrounds unless marked †.

| Palette | Slug | Canvas | Accent anchor | Note |
|---------|------|--------|---------------|------|
| Steelbore Blue | `steelbore-blue` | Orbit Navy | Electric Blue | Electric Blue is **†restricted** (3.91:1) — large text, icons, non-text UI only |
| Steelbore Magnetar | `steelbore-magnetar` | Core Black | Plasma Magenta | No restricted pairings. Renamed from BlackPinkPanther at v2.08 — the palette is violet, not pink |
| Steelbore Biolume | `steelbore-biolume` | Circuit Navy | Solar Lime | `surface-alt` (Ambient Black) is darker than the canvas — permitted. Renamed from MatrixGreen at v2.08 |
| Steelbore NavyWhite | `steelbore-navywhite` | Pearl Silver | Lunar Navy (foreground) | **Light canvas**; high contrast *darkens*. Lighter source tints are non-text fills only |
| Tokyo Night | `tokyonight` | Night | Tokyo Blue | Verbatim from the upstream editor theme; no restricted pairings. `surface` is the Storm background Storm, `surface-alt` the Night `bg_dark` Night Deep (darker than the canvas — permitted) |

#### §11.3.5 — Tokyo Night

Registered verbatim from [enkia/tokyo-night-vscode-theme](https://github.com/enkia/tokyo-night-vscode-theme).
It needed **no Spacecraft-derived substitutes** — every role token clears 4.5:1
on all three backgrounds — so it is a conforming alternate, not a §11.5 fidelity
palette: `foreground` Starlight 10.59:1, `accent` Tokyo Blue 6.79:1, `structure`
Neon Purple 7.39:1, `success` Signal Green 9.35:1, `error` Sakura Red 6.46:1,
`warning` Lantern Yellow 8.55:1, `focus` Ice Cyan 9.96:1 (vs canvas).

`tokyonight-high-contrast` lifts the two tokens below 7:1 on the canvas —
`accent` → Tokyo Blue Lift (8.44:1) and `error` → Sakura Lift (8.22:1); the other six
carry over verbatim. The upstream comment tone Comment Slate (upstream) (2.76:1) clears neither
the 4.5:1 text floor nor the 3:1 non-text floor and is **not bindable to a role
token**; boundaries are drawn in `structure` per §11.0.1.

#### §11.3.6 — Steelbore Hanzo Steel

Anchored on **Sumi Black** and **Hanzo Gold**, with colors drawn from the poster
art for *Kill Bill Vol. 1*. The name is the standard's own — a palette name is
published prose, and a film title is a trademark this project has no license to
use as a label. Sumi Black is the family's **only pure-black canvas**; every
other member, light or dark, tints its ground.

Role tokens vs canvas: `foreground` Bone White 18.49:1, `accent` Hanzo Gold
14.77:1, `structure` Tempered Gold 11.79:1, `success` Mint Signal 13.02:1,
`error` Crimson Edge 5.77:1, `warning` Gold Leaf 14.01:1, `focus` Hanzo Gold
14.77:1, `border` Tempered Gold 11.79:1. Surfaces are Scabbard Slate (1.19:1)
and Ink Well (1.06:1). **No restricted pairings** — every foreground clears
4.5:1 on all three backgrounds, weakest `error` on `surface` at 4.85:1.

**Crimson Edge is a deepened hue, and the section says so.** The poster's red
measures 4.03:1 on Sumi Black and 3.39:1 on Scabbard Slate — under the 4.5:1
text floor on the canvas, and under it on the surface by enough that error prose
would have been unreadable at normal size. It is deepened for the same reason
§11.3.4 deepens NavyWhite's status hues: a conforming alternate is not a §11.5
fidelity palette, so nothing obliges it to reproduce a source value that misses
the floor. Shipping the verbatim red would have bought fidelity to a poster with
an `error` token no application could set in body text.

Three golds carry three distinct roles — `accent`, `warning`, `structure` —
separated by luminance rather than hue. That is legible but not sufficient
alone, which is precisely what §18.2.1 exists for: every colored status in this
palette carries its `[WARN]` or `[ERROR]` tag.

`steelbore-hanzosteel-high-contrast` lifts `error` alone, to Ember Lift
(9.58:1); every other token already clears 7:1 on the canvas and carries over
verbatim.

#### §11.3.7 — Steelbore BlackPinkPanther

**This slug changed meaning at v2.08.** Until v2.07 it named the violet palette
now called Steelbore Magnetar (§11.3.2). A consumer pinned to it renders
different colors with no error — the break is deliberate and documented here
rather than hidden.

Anchored on **Runway Black** and **Hot Pink**: black, white
and hot pink after the Victoria's Secret *main* brand, neon and cool rather than
the softer sub-brand pink. Role tokens vs canvas: `foreground` Runway White
21.00:1, `accent` Hot Pink 5.36:1, `structure`/`border` Flamingo Pink 6.71:1,
`success` Mint Signal 13.02:1, `error` Ember Red 7.57:1, `warning` Solar Amber
13.65:1. **No restricted pairings** — weakest is `accent` on `surface` at
4.72:1. Glowing Pink is the pressed state, not a role token.

**The surfaces are pink-tinted rather than neutral black, deliberately.** In the
storefronts this palette is drawn from, backlit pink is the dominant *field* and
glossy black is the frame around it — so a near-black panel would invert the
relationship the palette exists to capture. Backlit Rose is the
boldest surface that still keeps Hot Pink above the text floor on it; one step
pinker and `accent` falls to 4.47:1 and the palette acquires its first
restricted pairing.

`steelbore-blackpinkpanther-high-contrast` lifts `accent` to Hot Pink Lift
(7.65:1) and `structure`/`border` to Flamingo Lift (8.31:1).

#### §11.3.8 — Steelbore Green

Anchored on **Vampire Black** and **Erin**. The Matrix
palette, and the one place in the family where the brand hue is the *body text*:
**Erin carries `foreground`, not `accent`**, because green-on-black terminal
text is the thing being reproduced. Steelbore Classic sets the precedent for a
non-neutral foreground (Molten Amber). **Rain Head** — the bright
leading glyph of the digital rain — carries `accent` and `focus`.

Role tokens vs canvas: `foreground` Erin 14.94:1, `accent` Rain Head 19.42:1,
`structure`/`border` Lucky Green 6.09:1, `success` Cascade Green 6.79:1, `error`
Ember Red 7.35:1, `warning` Solar Amber 13.26:1. No restricted pairings;
weakest is `structure` on `surface` at 5.47:1.

**Cascade Green is a deepened hue.** Islam Green measures 4.80:1 on
the canvas and 4.31:1 on the surface — under the text floor where it matters —
so it ships deepened, for the same reason §11.3.4 deepens NavyWhite's status
hues. Dark Green (Traditional), Australia Green and Islam
Green are carried as **non-role fills**: none reaches the text floor, and the
section says so rather than letting an implementor discover it.

`steelbore-green-high-contrast` lifts `structure`/`border` to Lucky Lift
(7.87:1) and `success` to Cascade Lift (7.65:1).

#### §11.3.9 — Steelbore Green Alt

The same colors as §11.3.8 with the two brightest roles swapped: `foreground`
is **Rain Wash**, a near-white with a green cast, and **Erin** becomes
`accent` and `focus`. Long prose then reads in a neutral rather than in
saturated green, and the Matrix green draws the eye instead of carrying every
paragraph.

Canvas, surfaces, status tones, non-role fills and both high-contrast lifts are
identical to Steelbore Green. `foreground` Rain Wash 17.51:1, `accent` Erin
14.94:1. A project declares one or the other, never both (§11.4).

#### §11.3.10 — Steelbore Umbra

**Added at v2.19 as the family's first CVD-native palette.** Its own role tokens
pass the §11.1.1 CVD method, so it has no `-cvd` sibling and `cvd = true` resolves
to Umbra itself (§11.6.3 stage 2). Retuned from the GLM Umbra proposal, which fell
short of the bar twice — `success`/`error` at ΔE00 10.5 under protanopia and
`success`/`accent` at 10.8 under tritanopia; the retune keeps the canvas, accent
and `structure` and moves the two statuses apart in lightness as well as hue.

Anchored on **Umbral Black** and **Corona Sky**.

| Role token | Token | vs canvas |
|---|---|---|
| `background` | Umbral Black | (canvas) |
| `surface` | Penumbra Slate | 1.17:1 |
| `surface-alt` | Eclipse Black | 1.02:1 |
| `foreground` | Coronal White | 18.39:1 |
| `accent` | Corona Sky | 14.09:1 |
| `structure` | Penumbra Blue | 6.23:1 |
| `success` | Aurora Jade | 8.52:1 |
| `error` | Sunspot Red | 6.84:1 |
| `warning` | Solar Amber | 13.08:1 |
| `focus` | Aurora Jade | 8.52:1 |
| `border` | Penumbra Blue | 6.23:1 |

No restricted pairings; worst gated pair ΔE00 13.8 (`success`/`info`, tritanopia).
Like a CVD sibling it binds `info` (= `structure`), the diff trio and the sixteen
ANSI slots (red/green/yellow/blue alias `error`/`success`/`warning`/`accent`).
`steelbore-umbra-cvd-high-contrast` lifts `structure`/`border` to Penumbra Blue Lift
(7.13:1) and `error` to Sunspot Red Lift (7.26:1); it is itself CVD-native
(worst case 13.0).

#### §11.3.11 — Light palettes (v2.21)

**Added at v2.21: a light counterpart for every dark §11.1 palette.** Before
v2.21 NavyWhite (§11.3.4) was the family's only light canvas, so a light
preference always left the declared palette. Each dark palette now has its own
light palette — `steelbore-dawn` for Modern, `<palette>-light` for the others —
which keeps the dark palette's hues, deepened to read on a light canvas, with its
own `-high-contrast` reading (`high-contrast-direction = "darken"`).

| Slug | Canvas | Foreground (vs canvas) | Accent (vs canvas) |
|---|---|---|---|
| `steelbore-dawn` | Dawn Haze | Dawn Ink (14.44:1) | Dawn Plasma (3.48:1) † |
| `steelbore-blue-light` | Arctic Haze | Arctic Ink (14.53:1) | Electric Blue Deep (5.27:1) |
| `steelbore-magnetar-light` | Magnetar Haze | Magnetar Ink (14.48:1) | Magnetar Flare (5.31:1) |
| `steelbore-biolume-light` | Biolume Haze | Biolume Ink (14.47:1) | Biolume Lime Deep (3.55:1) † |
| `tokyonight-light` | Tokyo Day Haze | Tokyo Day Ink (14.48:1) | Tokyo Day Blue (5.26:1) |
| `steelbore-blackpinkpanther-light` | Panther Blush | Panther Ink (14.58:1) | Panther Pink Deep (5.29:1) |
| `steelbore-green-light` | Matrix Paper | Erin Ink (12.05:1) | Erin Deep (4.55:1) † |
| `steelbore-greenalt-light` | Matrix Paper | Rain Ink (14.25:1) | Rain Jade (5.37:1) |
| `steelbore-umbra-cvd-light` | Umbra Dawn | Umbra Ink (14.44:1) | Umbra Slate (6.39:1) |
| `steelbore-hanzosteel-light` | Hanzo Yellow | Hanzo Ink (16.20:1) | Hanzo Crimson (8.56:1) |

- **Status: RECOMMENDED.** The twenty light themes are listed in `[meta]
  light-set` and SHOULD be registered (§11.6.1); they are not in the
  must-register set, and a project still adopts one palette under §11.4.
- **Pairing.** `[resolution.pair]` maps each dark palette to its own light
  palette and back (§11.6.2). Classic has no light palette and pairs to
  NavyWhite; NavyWhite pairs to Modern.
- **†Restricted accents.** Three accents keep their hue at ≥3:1 but not 4.5:1
  and are therefore large-text, icon and non-text-UI only, under the same
  `accent-restriction` rule as Steelbore Blue's Electric Blue: Dawn Plasma
  (Dawn) and Biolume Lime Deep (Biolume Light) on every background, and Erin
  Deep (Green Light) on `surface-alt` only — it is AA on the canvas and
  `surface`. Every other role is AA on all three backgrounds; the
  `-high-contrast` readings reach 7:1 on the canvas with AA accents.
- **Hanzo Steel Light is not a deepened copy.** It is deliberately a yellow
  canvas — Hanzo Ink on Hanzo Yellow, `surface` Hanzo Paper, `surface-alt` Hanzo
  Gold Leaf — with a crimson accent (Hanzo Crimson).
- **ANSI.** Every light theme binds `info` (= `structure`), the diff trio and the
  sixteen ANSI slots: 1/2/3 alias `error`/`success`/`warning`; slot 4 is the
  accent when it is blue, otherwise `structure` or a blue of its own; slot 7 is
  `surface-alt` and slot 15 `surface` — the light fills, exempt from the 4.5:1
  slot floor. Slots 1–6 and 8–14 reach 4.5:1 on the canvas.
- **CVD.** Nine light palettes have `-cvd` / `-cvd-high-contrast` siblings
  (§11.1.1) — they use AA accents and keep slot 4 on the accent, as the dark
  siblings do. `steelbore-umbra-cvd-light` is CVD-native like Umbra (§11.3.10):
  its own tokens pass the gate (worst gated pair ΔE00 ≈ 12.5), so it has no
  sibling and maps to itself under `cvd = true`.

### §11.4 — Palette Selection

- **Modern is the default.** An artifact that declares nothing uses
  `steelbore`; no declaration is needed to be compliant.
- **One palette per project**, declared in `README.md` beside the §5.2
  posture section. That palette is the project's **default** (§11.6.3), not the
  only theme it may render — §11.6.1 requires registering the family. Tokens are
  never **combined in one interface** — the contrast guarantees are computed
  per-palette and do not survive mixing. Replacing one palette's tokens with
  another's, whole-surface and at once, is not combining; §11.6.2 governs it.
- **Every palette ships its `<slug>-high-contrast` sibling** as the §18.1
  accessible-mode target. `steelbore-mono` is palette-independent.
- **A project may declare a light/dark pair.** `steelbore` is the family's dark
  default and `steelbore-navywhite` its light one (§11.3.4 is the only
  light-canvas member), or declare `light = none` with a stated reason to ship
  dark-only. §11.6.2 defines how the pair is used.
- **The canvas is mandatory within its palette.** Substituting a different
  background for a declared palette is non-compliant. The rule binds whichever
  palette is *in force*: when §11.6.2 switches, the new canvas comes with it.
- **Values are read, never retyped** — from `assets/steelbore.toml`. An
  OS-supplied theme registry (§11.6.4) is advisory, never authoritative.
- **Fidelity palettes are not adoptable.** The §11.5 palettes are registered for
  interoperability only; a project may not declare one, and they ship no
  high-contrast sibling.
- **Palettes have reference names** (§11.4.1) alongside their slugs. The slug
  stays the machine identifier.

#### §11.4.1 — Reference Names

Additive. The slug remains the machine identifier used by theme lookups and
`steelbore.toml` keys; the reference name is for prose and conversation. Both
ship in the canonical file, the reference name as each palette's `reference` key.

| Slug | Reference name |
|------|----------------|
| `steelbore` | `steelbore-color-palette` |
| `steelbore-classic` | `steelboreclassic-color-palette` |
| `steelbore-blue` | `blue-color-palette` |
| `steelbore-magnetar` | `magnetar-color-palette` |
| `steelbore-biolume` | `biolume-color-palette` |
| `steelbore-navywhite` | `navywhite-color-palette` |
| `tokyonight` | `tokyonight-color-palette` |
| `steelbore-hanzosteel` | `hanzosteel-color-palette` |
| `steelbore-blackpinkpanther` | `blackpinkpanther-color-palette` |
| `steelbore-green` | `green-color-palette` |
| `steelbore-greenalt` | `greenalt-color-palette` |
| `steelbore-umbra-cvd` | `umbra-color-palette` |
| `steelbore-dawn` | `dawn-color-palette` |
| `steelbore-blue-light` | `bluelight-color-palette` |
| `steelbore-magnetar-light` | `magnetarlight-color-palette` |
| `steelbore-biolume-light` | `biolumelight-color-palette` |
| `tokyonight-light` | `tokyonightlight-color-palette` |
| `steelbore-blackpinkpanther-light` | `blackpinkpantherlight-color-palette` |
| `steelbore-green-light` | `greenlight-color-palette` |
| `steelbore-greenalt-light` | `greenaltlight-color-palette` |
| `steelbore-umbra-cvd-light` | `umbralight-color-palette` |
| `steelbore-hanzosteel-light` | `hanzosteellight-color-palette` |
| `solarized-dark` | `solarizeddark-color-palette` |
| `solarized-light` | `solarizedlight-color-palette` |

### §11.5 — Fidelity Palettes (registered, non-conforming)

A **fidelity palette** reproduces a widely used external theme **exactly**, so
Spacecraft Software tooling can meet a user who already works in it. Values are
copied verbatim; no token is substituted, deepened, or lifted to make a number
pass. The consequence is stated plainly: **a fidelity palette is not required to
satisfy §11's contrast guarantee, and neither registered one does.** The ratios
below are *the measurement, not a target*.

| Palette | Slug | Canvas | Body text | Worst pairings |
|---------|------|--------|-----------|----------------|
| Solarized Dark | `solarized-dark` | `base03` base03 | `base0` 4.75:1 | 12 below 4.5:1; `structure`/`border` 2.97:1 and `error` 2.81:1 below 3:1 on `base02` |
| Solarized Light | `solarized-light` | `base3` base3 | `base00` **4.13:1 — under the AA floor** | `success` 2.97:1, `warning` 2.98:1, `focus` 2.93:1 below 3:1 — status cannot be signaled by color at all |

Rules:

- A project **MUST NOT** adopt a fidelity palette as its declared §11.4 palette.
  §13 (WCAG 2.2 AA) and §18 (accessible mode) are unaffected by this section.
- Offered as a *user-selectable* theme, a conforming palette stays the default
  and `steelbore-mono` (§11.1.1) stays the accessible-mode path.
- **No `-high-contrast` sibling.** Lifting the tokens would change the values the
  palette exists to reproduce.
- Recorded in `steelbore.toml` under `meta.fidelity-palettes`, with
  `conformance = "non-conforming"` in each theme's `rules` table.
- † marks a worst pairing of 3:1–4.5:1 (large text, icons, non-text UI only);
  ‡ marks below 3:1, which carries no legible use at any size.

Solarized (Ethan Schoonover, [ethanschoonover.com/solarized](https://ethanschoonover.com/solarized/))
defines one elevated tone per mode, so `surface-alt` shares `surface`.

### §11.6 — System Theme Declaration & Resolution

Added in v1.45. §11.1 says *how* to reference a color; §11.4 says *which* palette
is yours; §11.6 says **which member of the family renders on this machine, right
now** — and how an OS declares that.

**Scope.** Every application under the two §6.4 namespaces
(`github.com/Spacecraft-Software`, `github.com/UnbreakableMJ`), in **GUI, TUI and
CLI alike**. A CLI is not exempt: it already honors `NO_COLOR` (§18.2.1) and
already emits ANSI, so it already has a theme. Artifacts with no user-facing
output record §11.6 as N/A. **Games are not exempt** — §18.5 carves out §18 and
§10, never §11 — but a game satisfies §11.6 in its menus, HUD and settings
chrome, not in the world it simulates.

#### §11.6.1 — Shipping the family

A project **authors** against one palette and **registers** several. §11.4's
one-palette rule governs only the first.

| Obligation | Themes | Why |
|---|---|---|
| **MUST register** | The eleven conforming palettes — `steelbore`, `steelbore-blue`, `steelbore-magnetar`, `steelbore-biolume`, `steelbore-navywhite`, `tokyonight`, `steelbore-hanzosteel`, `steelbore-blackpinkpanther`, `steelbore-green`, `steelbore-greenalt`, `steelbore-umbra-cvd` — each with its `-high-contrast` sibling, plus `steelbore-mono`. **Twenty-three themes** | All bind the same eleven role tokens, so a layer that reads `steelbore.toml` registers them in a loop, and a declaration can always be answered |
| **SHOULD register** | The CVD siblings in `[meta] cvd-set` (§11.1.1) — thirty-eight since v2.21: a `<base>-cvd` and `<base>-cvd-high-contrast` for each of `steelbore`, `steelbore-navywhite` (v2.18), `steelbore-blue`, `steelbore-magnetar`, `steelbore-biolume`, `tokyonight`, `steelbore-hanzosteel`, `steelbore-blackpinkpanther`, `steelbore-green`, `steelbore-greenalt` (v2.20), and the nine light palettes that are not CVD-native (v2.21) | They make `cvd = true` answerable; an app that registers none still resolves — the CVD signal falls through (§11.6.3) and the §18.2.1 tags carry status |
| **SHOULD register** | The light palettes in `[meta] light-set` (§11.3.11, v2.21) — ten palettes, each with its `-high-contrast` reading: twenty themes. The v2.21 CVD siblings of the nine that are not CVD-native are in `[meta] cvd-set` above | They let a light preference stay inside the declared palette (§11.6.2); an app that registers none still resolves — an unregistered counterpart falls through (§11.6.3) |
| **MAY register** | `steelbore-classic`, `steelbore-classic-high-contrast` | Classic keeps the legacy six-role contract (§11.2), defines no surface class, and carries an `info` token that is not one of §11.1's eleven roles — registrable only by an app that implements that contract too |
| **MUST NOT register** | A §11.5 fidelity palette, except as an explicitly user-selectable extra | §11.5 bars adoption; this section is not a route around it |

Three of the twenty-three were already required (§11.4, §11.1.1), so this adds twenty —
all already written out in `steelbore.toml`.

**Registering is not defaulting.** The default stays the project's §11.4 palette
(§11.6.3 source 6).

#### §11.6.2 — Light and dark

Since v2.21 every dark palette has its own light palette (§11.3.11), and
`steelbore-navywhite` (§11.3.4) stays the family light default
(`default-light-theme`). Either way a platform light preference is answered by
rendering a **different palette**.

**Where each light palette applies.** A light preference renders the light
counterpart that `[resolution.pair]` gives the project's palette:
`steelbore-dawn` for Modern, including where the project declares no palette.
`steelbore-navywhite` applies in two cases: as the counterpart of Classic, which
has no light palette of its own, and as `[meta] default-light-theme` where a
platform has room for only one light theme for the whole family.

**Switching is not mixing.** §11.4 forbids *combining* tokens from two palettes;
a color-scheme switch combines nothing — the whole token set is replaced at once,
the new canvas comes with it unaltered, and no frame ever carries a token from
two palettes. Two hard rules:

- **The switch is atomic and whole-surface.** One panel light and another dark,
  or a canvas cached from the previous palette, is non-compliant. An app that
  cannot re-theme atomically MUST resolve once at startup and hold.
- **The canvas travels with the palette.** A light background under a dark
  palette is the non-compliance §11.4 already names; it is not a light mode.

| Platform preference | Family default | With a declared pair |
|---|---|---|
| Prefer dark | `steelbore` | The declared dark member |
| Prefer light | The palette's own light palette from `[resolution.pair]` (`steelbore-dawn` for Modern, v2.21) | The declared light counterpart |
| No preference | Source 5 does not fire | Source 5 does not fire |

- **A dark-only project declares it.** `light = none` plus a stated reason in
  `README.md` — a documented exception on the §14.2.1 footing, reported under
  `--verbose`. It does **not** get to ignore §18.
- **Solarized is not the pair it looks like.** §11.5 bars both from adoption, so
  neither is ever a source-5 target. Selected by a user at source 1 it stands as
  a preference, not conformance.
- Polarity and counterpart are recorded in `steelbore.toml` — read, never
  retyped (§11.4).

#### §11.6.3 — Resolution order

Two stages: a **base palette**, then a **variant overlay**. Keeping them apart is
what makes this composable — §18.1 and `NO_COLOR` choose a *sibling*, never a
palette, so an accessibility signal can never silently change the brand.

**Stage 1 — base palette**, highest first:

| Source | Form |
|---|---|
| **1. In-app selection** | `--theme=<slug>`, or `[theme] name = "<slug>"` in the project config |
| **2. Per-user declaration** | the `active` key of `$XDG_CONFIG_HOME/steelbore/theme.toml` (§11.6.4) |
| **3. Environment** | `SPACECRAFT_THEME=<slug>` — a slug, never a boolean |
| **4. System declaration** | the `active` key of `/etc/steelbore/theme.toml` (§11.6.4) |
| **5. Platform color scheme** | the platform light/dark preference, mapped through §11.6.2 |
| **6. Project default** | the project's declared §11.4 palette — `steelbore` where it declares none |

- **The per-user file outranks the variable.** The per-user declaration is a
  choice the user made and wrote down; the variable is usually exported by the OS
  from its own selection (§11.6.5), so it mostly repeats the system file. Ranking
  the variable higher would let a system-wide default override the user's choice,
  and would undo a theme-switching command that writes the per-user file in every
  session whose environment was exported before the switch. A one-off override
  belongs at source 1 (`--theme=<slug>`).
- **An unusable slug is skipped, never fatal.** A non-conforming or unregistered
  slug is discarded and resolution continues one source lower. A typo in `/etc`
  never leaves a machine without a working interface (§3.1, graceful degradation).
- **Fidelity slugs resolve only at source 1** (ignored at sources 2 through 5) —
  a declaration is adoption, and §11.5 bars it.
- **Source 5 is graphical only.** A terminal exposes no portable color-scheme
  query; probing for one is neither required nor relied upon. That is precisely
  why sources 2 and 4 exist.
- Resolved theme, deciding stage-1 source, and stage-2 overlay MUST be reported
  under `--verbose`.

**Stage 2 — variant overlay.** Chooses which sibling of the stage-1 palette
renders; never changes the palette. Two independent axes feed it — **color vision**
(the CVD declaration, §11.1.1) and **contrast** (accessible mode, platform high
contrast) — never merged into one switch.

| Signal | Renders | Note |
|---|---|---|
| **1. Pinned variant** | as named | The stage-1 source that decided (1, 2, or 3) named a `-high-contrast`/`-cvd`/`-cvd-high-contrast`/`-mono` slug; a source that lost stage 1 supplies no pin. An explicit pin outranks every inferred signal |
| **2. `NO_COLOR`** | `steelbore-mono` | Mono is the only variant that surrenders color outright, so it outranks high contrast |
| **3. CVD declared** | `<base>-cvd`, or `<base>-cvd-high-contrast` when signal 4 or 5 is also present | `cvd = true` (v2.18). CVD wins for color — never the non-CVD high-contrast sheet. A CVD-native base (v2.19) resolves to itself, or its `-high-contrast` with signal 4 or 5. A base with no registered CVD sibling falls through to signals 4–6 |
| **4. §18.1 accessible mode** | `<base>-high-contrast` | Resolved by §18.1, whose precedence this section neither restates nor modifies |
| **5. Platform high contrast** | `<base>-high-contrast` | Read from the platform independently of the §18.1 toggle (§18.3) |
| **6. None** | the stage-1 palette | The §11.1.1 default, unchanged |

- `NO_COLOR` is **a color instruction, not an accessibility instruction**. It
  selects mono whether or not it also enabled accessible mode as a §18.1
  source-4 hint, and `SPACECRAFT_A11Y=0` does not undo it.
- `steelbore-mono` is palette-independent, so the stage-1 palette does not
  render under it — but it is still resolved and still reported.
- `NO_COLOR` outranks CVD for the same reason it outranks high contrast: a CVD
  sibling is still color.
- CVD selects color only. Accessible mode's behavioral half (linear output,
  announcements, motion suppression) still follows §18.1, and declaring CVD never
  enables accessible mode.
- A CVD request that fell through, and why (no sibling, or not registered), is
  reported under `--verbose`.
- A declaration's `high-contrast` key enters at signal 5 and selects a **theme
  sibling only**. It MUST NOT be read as enabling accessible mode; §18.1 is the
  sole switch.

#### §11.6.4 — The system declaration

Steelbore OS MUST let a **running** application read the active theme. The
mechanism is a plain file, deliberately: it has to work for a CLI in a text
console — no session bus, no portal, no daemon.

| Path | Role |
|---|---|
| `$XDG_CONFIG_HOME/steelbore/theme.toml` | Per-user declaration (`$XDG_CONFIG_HOME` defaults to `~/.config`) |
| `/etc/steelbore/theme.toml` | System declaration, written by the OS configuration |

The two files enter stage 1 at different sources — the per-user `active` at
source 2, the system `active` at source 4, with `SPACECRAFT_THEME` between them.
Every other key is read from the highest-precedence file that supplies it — a
per-user file setting only `active` does not erase the system file's
`light`/`dark`. **Absence of a file is no declaration** at that file's source
(resolution moves to the next one); a
file saying `active = "steelbore"` **is** a declaration *of Modern*, and the
distinction matters because a system may need to pin Modern rather than inherit
whatever the default later becomes.

```toml
# /etc/steelbore/theme.toml -- The Steelbore Standard, section 11.6
[theme]
active              = "steelbore"            # required: a conforming slug
dark                = "steelbore"            # optional: the dark member
light               = "steelbore-navywhite"  # optional: the light member
follow-color-scheme = true                   # optional, default true
high-contrast       = false                  # optional, default false
cvd                 = false                  # optional, default false (v2.18)

[meta]
standard = "11.6"                            # the clause this file targets
source   = "bravais"                         # optional: what wrote it
```

- **The declaration carries slugs, never colors.** An OS declares *which* theme;
  values come from `steelbore.toml` via the application's own copy (§11.4). Same
  division §13 draws for component systems: the platform chooses the vocabulary,
  never the colors.
- An OS MAY install a resolved registry at `/etc/steelbore/themes.json`. It is
  **advisory** — an app MUST NOT require it, and the app's own `steelbore.toml`
  governs on disagreement.
- `follow-color-scheme = false` disables source 5 for that scope.
- `cvd = true` enters stage 2 at signal 3 (§11.6.3). A property of the person, so
  it normally lives in the per-user file; read like every key but `active`. Never
  inferred — not from an OS color filter, not from accessible mode (§18.6).
- An unparseable file, or one with unknown keys, is **ignored with a warning**
  and the next source decides. Never fatal. `[meta] standard` lets a reader
  recognize a later revision and fall back conservatively.
- The variable is **`SPACECRAFT_THEME`**, in the same umbrella-wide
  `SPACECRAFT_` namespace as §18.1's `SPACECRAFT_A11Y`, carrying a **slug**.
  `STEELBORE_THEME` is **not** a Standard interface and MUST NOT be given slug
  semantics — it is already a boolean shell flag, and overloading it would make
  `STEELBORE_THEME=true` resolve to a nonexistent theme and fall through
  silently.
- Per-role color environment variables (`SPACECRAFT_BACKGROUND` and the like) are
  **not** a Standard interface. A conforming app reads role values from
  `steelbore.toml`, not the environment.

#### §11.6.5 — Obligations on the declaring side

Steelbore OS — every flavor: NixOS (Bravais), GNU Guix System (Ginx), or any
successor — MUST:

- **Render §11.6.4's declaration from its own theme selection**, so the one word
  that themes the machine is the word applications read. Generated, never
  hand-maintained alongside the selection.
- **Export `SPACECRAFT_THEME`** into the session environment, reaching graphical
  sessions and system services — not login shells alone. It resolves at
  source 3, for a process that never reads a file.
- **Keep the platform color-scheme preference in agreement** with the declared
  palette's polarity. Declaring a light canvas while telling toolkits to prefer
  dark is internally inconsistent, and third-party apps read only the platform
  preference.
- **Validate the slug at configuration-evaluation time**, so an unknown theme
  fails the build rather than the boot.

An OS with a theme-switching command SHOULD also write the per-user declaration,
so a switch takes effect without a rebuild. Because the per-user file is source 2
and the exported variable source 3, the switch also wins in sessions whose
environment predates it.
