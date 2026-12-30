---
name: spacecraft-brand-guidelines
description: >-
  Applies the Spacecraft Software brand — the Steelbore palette family
  (Standard §11) and the §12 FOSS-licensed typography — to any artifact that
  should carry the house look: slide decks, diagrams, SVGs, dashboards,
  marketing pages, READMEs, or UI mockups. Triggers on brand colors, house
  style, visual formatting, "make this on-brand", token roles (canvas,
  surface, foreground, accent, structure, status), light or dark brand
  variants, or the Share Tech Mono / Inconsolata pairing. This skill names
  tokens and their roles; it never carries values — every hex, contrast
  ratio, and restricted pairing is read from `steelbore-color-palette`'s
  `assets/steelbore.toml`, the single source (§11.4). Do NOT use it to
  generate editor or terminal themes (use `spacecraft-theme-factory`), to
  author documents (use `spacecraft-document-format`), or to pick an
  accessible or color-blind variant (use `spacecraft-accessibility-support`).
license: GPL-3.0-or-later
maintainer: Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
website: https://Construct.SpacecraftSoftware.org/
metadata:
  version: "3.0.0"
  short-description: "Apply the Spacecraft brand: Steelbore palettes and FOSS typography"
---

# Spacecraft Software Brand Guidelines

**Maintainer:** Mohamed Hammad | **Contact:** [Mohamed.Hammad@SpacecraftSoftware.org](mailto:Mohamed.Hammad@SpacecraftSoftware.org)
**Copyright:** (C) 2026 Mohamed Hammad & Spacecraft Software | **License:** GPL-3.0-or-later
**Website:** [https://Construct.SpacecraftSoftware.org/](https://Construct.SpacecraftSoftware.org/)

> **Source of truth:** The Steelbore Standard — **§11** (Color Palettes) and
> **§12** (Typography). This skill tracks those two sections, not the document
> version: a release that touches neither leaves this skill current, so no
> version is pinned here to go stale. When §11 or §12 changes, this skill
> changes with it.
>
> **Values come from one place.** `steelbore-color-palette` is the canonical
> machine-readable mirror of §11 and the only place a hex, a contrast ratio,
> or a restricted pairing is read from. This skill carries **application
> rules** — which token goes where on a branded artifact — and names tokens
> only. If this skill and `steelbore-color-palette` ever disagree on a value,
> a palette, or a count, the palette skill governs and this skill must be
> fixed.

## Resolving `steelbore.toml`

Every pointer to the palette file in this skill resolves the same way:

1. Read the sibling skill's `../steelbore-color-palette/assets/steelbore.toml`
   first.
2. If this skill ships its own `assets/steelbore.toml` (the byte-identical
   copy that `construct skill build` vendors into release bundles), read it
   only when the sibling `steelbore-color-palette` skill is absent.
3. If neither is reachable, say so and ask the user to install or attach the
   `steelbore-color-palette` skill. **Never recall, approximate, or invent a
   hex value** — name the token and leave the value unresolved.

What to read, by key:

| Need | Key in `steelbore.toml` |
|------|-------------------------|
| A palette's named swatches | `[palettes.<slug>]` |
| A theme's eleven role tokens | `[themes.<slug>]` |
| Measured contrast for a pairing | `[themes.<slug>.contrast.vs-background]`, `.vs-surface`, `.vs-surface-alt` |
| Restricted pairings and surface rules | `[themes.<slug>.rules]` (including any `accent-restriction`) |
| Which palettes exist | `[meta] palette-family`; `[meta] fidelity-palettes` for the non-adoptable ones |
| Light/dark counterpart | `[resolution.pair]`, `[resolution.polarity]` |
| Color-blind sibling of a base | `[resolution.cvd]` |
| Font stack | `[typography]` |

## The palette family (§11)

§11 is a **family** of palettes. **Steelbore Modern** (`steelbore`) is the
default — use it unless the project declares an alternate in its `README.md`
(§11.4). The full list, with canvases and status, is the family table in
`steelbore-color-palette` and `[meta] palette-family` in the TOML; read it
there rather than from a copy here. In outline:

- **Dark alternates** — Classic (legacy six-role contract, §11.2), Blue,
  Magnetar, Biolume, Tokyo Night, Hanzo Steel, BlackPinkPanther, Green,
  Green Alt, and the CVD-native Umbra (`steelbore-umbra-cvd`).
- **NavyWhite** (`steelbore-navywhite`) — the family's light default.
- **Light palettes (§11.3.11, v2.21)** — one light counterpart per dark
  palette: `steelbore-dawn` for Modern and `<palette>-light` for the rest.
  Classic has none and pairs to NavyWhite. Hanzo Steel Light is a deliberate
  yellow canvas with a crimson accent.
- **Fidelity palettes (§11.5)** — `solarized-dark` and `solarized-light`
  reproduce an upstream theme verbatim. They are **non-conforming** and may
  never be adopted as a project's brand palette.

**A project uses one palette; never mix tokens across palettes.** Every
contrast guarantee is computed per palette, so a token borrowed from another
palette carries no guarantee. Classic's tokens (Molten Amber, Steel Blue,
Radium Green, Red Oxide, Liquid Coolant) are valid only inside
`steelbore-classic`.

**Light and dark brand variants.** When an artifact needs both a light and a
dark rendering (a site that follows the system color scheme, a deck with a
print version), render the declared palette and its counterpart from
`[resolution.pair]`. Each rendering switches the **whole** set at once —
canvas included — and never combines tokens from both (§11.6.2). Never
hardcode the pairing; read it.

## Variants are siblings, never the brand

Every conforming palette ships variants that keep its canvas and identity
(§11.1.1). A branded artifact uses the base palette; the variants exist for
the reader's needs, and selecting one is not this skill's call —
`spacecraft-accessibility-support` owns the activation contract.

- **`<slug>-high-contrast`** — lifts only the tokens below 7:1 on the canvas.
- **`<base>-cvd` / `<base>-cvd-high-contrast`** — color-vision-deficiency
  siblings, listed in `[meta] cvd-set`, that move only the tokens that
  collapse under simulated CVD. Umbra and Umbra CVD Light are **CVD-native**
  (`[meta] cvd-native`) and are their own reading.
- **`steelbore-mono`** — palette-independent 4-bit ANSI, for `NO_COLOR`.

Lifted and CVD hexes are accessibility-derived, **not brand colors**. Never
use a variant hex outside its variant, and never lift or shift a token by eye.

## Steelbore Modern — role map

The default palette's tokens and roles. Values and the measured matrix are in
`steelbore-color-palette`.

| Token          | Class      | Theme role(s)                  |
|----------------|------------|--------------------------------|
| Void Navy      | Canvas     | `background`                   |
| Quantum Blue   | Surface    | `surface` — elevated panels / cards |
| Deep Matrix    | Surface    | `surface-alt` — code blocks / terminal wells |
| Platinum Mist  | Foreground | `foreground` — body text       |
| Plasma Orange  | Foreground | `accent` — primary accent / active readout |
| Pulse Violet   | Foreground | `structure`, `border` — links / borders |
| Acid Lime      | Foreground | `success`, `focus`             |
| Mars Red       | Foreground | `error`                        |
| Plasma Magenta | Foreground | `warning`                      |

For any other palette, take the same eleven role tokens from
`[themes.<slug>]`; the role column above is the same for every conforming
palette except Classic.

### Rules that hold for every conforming palette

- **The palette's canvas is the background of every surface** — Void Navy
  under Modern. Within a palette the canvas is non-negotiable; a declared
  alternate uses *its* canvas instead.
- **Surface tokens are fills placed on the canvas, never text colors.**
  Where a surface's edge matters, draw it with the `structure` token
  (`surface-boundary-border` in `[themes.<slug>.rules]`).
- **Honor `[themes.<slug>.rules]` before you place a foreground on a
  surface.** Under Modern, Pulse Violet and Mars Red on Quantum Blue are
  large-text, icon, and non-text-UI only; normal-size error prose on a
  surface is the `foreground` token with the `[ERROR]` tag, and Mars Red is
  a border or icon accent only. Some palettes restrict the accent itself
  (`accent-restriction`: Blue's Electric Blue, Dawn's Dawn Plasma, Biolume
  Light's Biolume Lime Deep, and Green Light's Erin Deep on `surface-alt`) —
  such an accent is never body text.
- **Only measured pairs are guaranteed.** Foreground-on-foreground pairings
  mostly fail. Never put palette-colored text on a palette-colored fill
  unless that exact pair is in the TOML's contrast tables or you have
  measured it (≥4.5:1 text, ≥3:1 non-text), and state which pair was
  measured.
- **Color is never the only signal.** Every colored status also carries
  `[OK]` `[WARN]` `[ERROR]` `[INFO]` or a symbol (§18.2).

## Typography (§12)

Only FOSS-licensed fonts are permitted. Acceptable licenses: OFL, Apache 2.0,
Ubuntu Font License, CC0-1.0. The stack is also in `[typography]`.

| Context        | Font              | License | Source       |
|----------------|-------------------|---------|--------------|
| Headings       | Share Tech Mono   | OFL     | Google Fonts |
| Body / Code    | Inconsolata       | OFL     | Google Fonts |
| Fallback       | monospace (system)| N/A     | System       |

Never use proprietary fonts. Outfit, Inter, Roboto, and similar non-OFL fonts
are **not permitted**.

## Document creation (DOCX / ODT / PDF)

For full document styling rules, load the `spacecraft-document-format` skill.
Quick reference, by role so it holds for any declared palette (Modern tokens
in parentheses):

- **Page background:** `background` (Void Navy) — mandatory
- **Page size:** ISO A4 (210 × 297 mm)
- **Body text:** Inconsolata, 11 pt, `foreground` (Platinum Mist)
- **H1:** Share Tech Mono, 16 pt, bold, `accent` (Plasma Orange) — if the
  palette restricts its accent, H1 is large text and stays legal
- **H2:** Share Tech Mono, 14 pt, bold, `success` (Acid Lime)
- **H3:** Share Tech Mono, default size, italic, `structure` (Pulse Violet)
- **Links:** `structure` (unvisited), `accent` (visited)
- **Code blocks:** `surface-alt` fill (Deep Matrix), `foreground` text
- **Callout panels:** `surface` fill (Quantum Blue), `structure` border,
  `foreground` text

## UI / visual design

- **Named theme, not hex literals.** Bundle the colors into a named theme
  called `Steelbore` (`steelbore` in snake_case for files and modules) that
  binds the eleven §11.1 role tokens — `background`, `surface`,
  `surface-alt`, `foreground`, `accent`, `structure`, `success`, `error`,
  `warning`, `focus`, `border`. UI logic references roles, never hex
  (Standard §11.1).
- **Focus indicator:** the `focus` token (Acid Lime under Modern), which
  satisfies WCAG 2.2 §2.4.11 on every background of its palette.
- **Component systems (§13):** Material Design for Flutter, web, mobile, and
  cross-platform GUI; GNOME HIG (libadwaita) for GTK 4; KDE HIG (Qt Quick
  Controls / Fusion) for Qt 6. §13 chooses the widget vocabulary, §11
  supplies the colors, and the binding is always through the named
  `steelbore` theme rather than the component library's defaults.
- **System theme.** An app that registers more than one theme reads the
  slug from `SPACECRAFT_THEME` or `theme.toml`, never `STEELBORE_THEME`
  (§11.6). The registration lists are `[meta] registered-set` (MUST),
  `[meta] light-set` and `[meta] cvd-set` (SHOULD).
- **New pairings** must pass WCAG 2.2 Level AA before adoption, stating
  which pairing was measured (§13).
- For IDE and terminal themes, load `spacecraft-theme-factory`.

*— Built by Spacecraft Software —*
