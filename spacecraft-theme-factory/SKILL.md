---
name: spacecraft-theme-factory
description: >-
  Generates Spacecraft Software-compliant themes for IDEs, editors, terminal
  emulators, and GUI toolkits (VS Code, JetBrains, Helix, Zed, Neovim,
  WezTerm, Kitty, Alacritty, Foot, GTK 4 CSS, Qt QSS/QPalette, QML,
  Material). Use it to extend Spacecraft Software support to a new platform,
  or to emit or audit a theme set: the default `steelbore` theme, the
  §11.6.1 registered set, the high-contrast, color-blind (-cvd) and light
  siblings, and `steelbore-mono`. Every hex, contrast ratio, ANSI table, and
  registration list is read from `steelbore-color-palette`'s
  `assets/steelbore.toml`; this skill holds the emission rules and never
  carries a value. Do NOT use it for branded artifacts such as decks or
  pages (use `spacecraft-brand-guidelines`) or to wire accessible-mode
  toggles (use `spacecraft-accessibility-support`).
license: GPL-3.0-or-later
maintainer: Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
website: https://Construct.SpacecraftSoftware.org/
metadata:
  version: "3.0.0"
  short-description: "Generate Spacecraft-compliant themes for editors and terminals"
---

# Spacecraft Software Theme Factory

**Maintainer:** Mohamed Hammad | **Contact:** [Mohamed.Hammad@SpacecraftSoftware.org](mailto:Mohamed.Hammad@SpacecraftSoftware.org)
**Copyright:** (C) 2026 Mohamed Hammad & Spacecraft Software | **License:** GPL-3.0-or-later
**Website:** [https://Construct.SpacecraftSoftware.org/](https://Construct.SpacecraftSoftware.org/)

> **Source of truth:** The Steelbore Standard — §11 (Color Palettes) and §12
> (Typography), tracked as sections rather than pinned to a document version,
> which would go stale on any unrelated release.
>
> **Values come from one place.** `steelbore-color-palette` is the canonical
> machine-readable mirror of §11. Every hex, contrast ratio, restricted
> pairing, ANSI table, and registration list a theme needs is read from its
> `assets/steelbore.toml` — never from this skill, from memory, or from a
> previously generated theme. This skill carries the **emission rules**; it
> names tokens and TOML keys only. If this skill and
> `steelbore-color-palette` ever disagree, the palette skill governs and this
> skill must be fixed. `spacecraft-brand-guidelines` covers branded
> artifacts; a theme may not introduce colors, fonts, or names that neither
> source defines.

## Resolving `steelbore.toml`

Read the sibling skill's `../steelbore-color-palette/assets/steelbore.toml`.
If it is not reachable, say so and ask the user to install or attach the
`steelbore-color-palette` skill. **Never recall, approximate, or invent a hex
value** — a theme with a guessed value is not emitted.

Parse the TOML; never retype it. The keys a theme generator reads:

| Need | Key |
|------|-----|
| The eleven role tokens of a theme | `[themes.<slug>]` — `background`, `surface`, `surface-alt`, `foreground`, `accent`, `structure`, `success`, `error`, `warning`, `focus`, `border` |
| Measured contrast for every role | `[themes.<slug>.contrast.vs-background]`, `.vs-surface`, `.vs-surface-alt` |
| Restricted pairings | `[themes.<slug>.rules]` — including `accent-restriction` and `surface-boundary-border` |
| Extra roles (info, diff colors) | `[themes.<slug>.extended]` — `info`, `diff-add`, `diff-remove`, `diff-change` |
| A 16-color terminal palette | `[themes.<slug>.ansi]` — `color0` to `color15` |
| What MUST be emitted | `[meta] registered-set` |
| What SHOULD be emitted | `[meta] light-set`, `[meta] cvd-set` (`[meta] cvd-native` lists the CVD-native Umbra themes: the dark pair is in the MUST set, the light pair in `light-set`) |
| Default theme, light/dark defaults, mono | `[meta] default-theme`, `default-dark-theme`, `default-light-theme`, `mono-theme` |
| Light/dark counterpart | `[resolution.pair]`, `[resolution.polarity]` |
| Color-blind sibling of a base | `[resolution.cvd]` |
| Theme-selection variable and files | `[resolution]` — `env-var`, `system-file` |
| Fonts | `[typography]` |

## The family at a glance (§11)

§11 is a family of palettes, each with variants. The authoritative lists are
the `[meta]` arrays above; the family table in `steelbore-color-palette` names
every palette, its canvas and its status.

- **Steelbore Modern** (`steelbore`) is the default and what you emit as the
  default unless the requester names another palette.
- **Conforming palettes** each have a `<slug>-high-contrast` sibling. The dark
  alternates and NavyWhite form the MUST-register set; Classic is outside it
  (legacy six-role contract, §11.2, with an `info` token that is not one of
  the eleven roles) — emit Classic only for a platform whose schema fits that
  contract.
- **Light palettes (§11.3.11)** — `steelbore-dawn` and `<palette>-light`,
  one per dark palette, each with `-high-contrast`. SHOULD-register.
- **CVD siblings (§11.1.1)** — `<base>-cvd` and `<base>-cvd-high-contrast`
  for every conforming base that needs one. SHOULD-register. Umbra and Umbra
  CVD Light are CVD-native and have none.
- **`steelbore-mono`** — palette-independent 4-bit ANSI that defers hue to
  the user's terminal palette. Always emitted with the set.
- **Fidelity palettes (§11.5)** — `solarized-dark`, `solarized-light`.
  Registered verbatim but **non-conforming**: never a default, never a
  `[resolution.pair]` target for system light/dark switching, no variants.

Never mix tokens across palettes (§11.4). Variant hexes (lifts, CVD moves)
are accessibility-derived: use each only in its own theme.

## Steelbore Modern — role map

The default theme's tokens. Hexes and contrast are in `[themes.steelbore]`.

| Theme token   | Palette token  | Typical platform keys |
|---------------|----------------|-----------------------|
| `background`  | Void Navy      | editor/window/terminal background |
| `surface`     | Quantum Blue   | panels, sidebars, popups, cards |
| `surface-alt` | Deep Matrix    | code wells, terminal panel, inactive tabs |
| `foreground`  | Platinum Mist  | default text, terminal foreground |
| `accent`      | Plasma Orange  | primary accent, active item, cursor |
| `structure`   | Pulse Violet   | links, keywords, headings in markup |
| `success`     | Acid Lime      | success, added, strings where green fits |
| `error`       | Mars Red       | errors, deleted |
| `warning`     | Plasma Magenta | warnings |
| `focus`       | Acid Lime      | focus ring |
| `border`      | Pulse Violet   | borders, separators, surface edges |

Every conforming palette except Classic binds the same eleven roles, so map
roles, not names, and the mapping is reused across the whole set.

## Theme generation workflow

1. **Select the target platform** and find its native theme format and its
   theme registry.
2. **Name the theme `Steelbore`** (`steelbore` in snake_case for files and
   modules), and each sibling by its slug (`steelbore-high-contrast`,
   `steelbore-dawn`, `steelbore-blue-cvd`, ...).
3. **Avoid hardcoding.** Put the colors in a named theme or config structure
   so users can add or swap themes without touching application logic.
4. **Map roles to the platform's keys.** Read the eleven role tokens from
   `[themes.<slug>]` and map them by role (table above). Map the `extended`
   roles, where a theme has them, to the platform's own info and diff keys;
   otherwise derive nothing — leave the platform default or reuse the role
   the TOML names. Never invent new color names or shift a hex.
5. **Map the terminal palette.** For a terminal or an editor's integrated
   terminal, use `[themes.<slug>.ansi]` where the theme has one (every light,
   CVD, and CVD-native theme). For a theme without one, build the 16 colors
   from its role tokens (red/green/yellow/blue ← `error`/`success`/`warning`/
   `accent` or `structure`) and measure every slot you place on the canvas.
   For WezTerm, copy the prebuilt schemes from `steelbore-color-palette`'s
   `assets/wezterm/` — one per theme with an `ansi` table — rather than
   re-deriving them.
6. **Apply §12 typography** — Share Tech Mono for headings, Inconsolata for
   body and code, `monospace` fallback (`[typography]`) — wherever the
   platform supports font selection.
7. **Emit the set, not one theme**, whenever the platform supports more than
   one theme:
   - **MUST:** every slug in `[meta] registered-set` (the conforming dark
     palettes and NavyWhite, each with `-high-contrast`, plus
     `steelbore-mono`). Loop over the array; never write the list out by
     hand.
   - **SHOULD:** every slug in `[meta] light-set` and `[meta] cvd-set`.
   - **Default:** `[meta] default-theme` (`steelbore`) stays the selected
     theme. Emitting is not defaulting; the platform's theme-selection key
     must name the default.
   - **Light/dark following:** where the platform can follow the system
     color scheme, pair each theme with its `[resolution.pair]` counterpart —
     since v2.21 each dark palette pairs to its own light palette (Modern to
     `steelbore-dawn`), and Classic pairs to NavyWhite. Read the pairing;
     never hardcode it. If the platform knows only one light and one dark
     theme, use `[meta] default-light-theme` and `default-dark-theme`.
   - **Environment:** where the emitted config or its launcher reads a theme
     from the environment, the variable is `[resolution] env-var`
     (**`SPACECRAFT_THEME`**), carrying a slug — never `STEELBORE_THEME`,
     which is already a boolean shell flag (§11.6).
8. **Keep each palette's canvas** in all its variants. A `-high-contrast`
   sibling lifts only the tokens below 7:1 and keeps the canvas and surfaces;
   on a light canvas (NavyWhite, the light palettes) it *darkens* the
   foregrounds. A `-cvd` sibling keeps the canvas and surfaces too and takes
   its own lifts — never the non-CVD lifts.
9. **Verify** every pair the theme places — foreground on the canvas, and
   on each surface for anything drawn on a surface — against the theme's
   `contrast` tables, and measure any pair the tables do not list (≥4.5:1
   text, ≥3:1 non-text).
10. **Emit the platform's native format** (JSON, XML, TOML, ini, CSS, QSS,
    Lua) with every hex copied verbatim from the TOML.

## Output targets

- **IDEs / editors:** VS Code, JetBrains, Helix, Zed, Neovim.
- **Terminal emulators:** WezTerm (copy `assets/wezterm/` where a scheme
  exists), Kitty, Alacritty, Foot.
- **Material Design GUI applications.**
- **GTK 4 desktop applications** — emit `steelbore.css` as a token file of
  GTK `@define-color` declarations (`@define-color steelbore_accent ...`),
  loaded through a `GtkCssProvider` at `STYLE_PROVIDER_PRIORITY_APPLICATION`.
  Widget rules reference the tokens (`color: @steelbore_foreground;`) and
  never a hex literal. Emit each sibling as its own CSS file so accessible,
  CVD, or light mode is a provider swap. See `spacecraft-gtk-guidelines`.
- **Qt 6 desktop applications** — emit two coupled artifacts: a
  `steelbore.qss` stylesheet with the palette substituted into token
  placeholders, and a `QPalette` builder mapping tokens onto Qt's color roles
  (`Window` ← `background`, `Base` ← `surface-alt`, `AlternateBase` ←
  `surface`, `WindowText`/`Text` ← `foreground`, `Highlight` ← `accent`,
  `Link` ← `structure`, `Mid` ← `border`). QML targets take a generated
  `Theme.qml` singleton of `readonly property color` bindings instead of the
  QSS. See `spacecraft-qt-guidelines`.
- **Document formats** (DOCX, ODT, PDF): force the declared palette's
  `background` as the page background and ISO A4 (210 × 297 mm); apply text
  colors per `spacecraft-document-format`.

## Validation checklist

Before shipping any generated theme:

- Every hex equals the emitted theme's value in `[themes.<slug>]` (or its
  `extended` / `ansi` table) verbatim — no near-matches, and no token
  borrowed from a different palette (§11.4). Classic's tokens are valid only
  inside `steelbore-classic`; variant hexes only inside their variant.
- Every role binding passes WCAG 2.2 Level AA on the theme's canvas, per its
  `contrast.vs-background` table. Scope the claim: only the measured matrix
  is covered.
- No palette-colored text sits on a palette-colored fill without a measured
  ≥4.5:1 for that exact pair.
- Every entry in `[themes.<slug>.rules]` is honored. A `large-text-or-ui-only`
  pairing (Modern: `structure` and `error` on `surface`) is never mapped to
  normal-size text keys. An `accent-restriction` (Blue, Dawn, Biolume Light,
  and Green Light on `surface-alt`) keeps the accent off body-text and
  syntax-text keys — it may color the cursor, selection edge, active
  indicators, and icons.
- Surface tokens map only to background and fill keys, never to a text key.
- Where the platform supports multiple themes: every `[meta] registered-set`
  slug is emitted, `steelbore` is still the default, light/dark pairing
  follows `[resolution.pair]`, and the `light-set` and `cvd-set` themes are
  emitted or their omission is stated.
- Fidelity palettes, if emitted, are labeled non-conforming and are never the
  default or a light/dark pairing target.
- All fonts are FOSS-licensed and listed in §12.
- Output references `steelbore-color-palette` for values and
  `spacecraft-brand-guidelines` for brand context, and claims no `/themes`,
  `/scripts`, or `/templates` subdirectories (this skill ships as `SKILL.md`
  only).

*— Built by Spacecraft Software —*
