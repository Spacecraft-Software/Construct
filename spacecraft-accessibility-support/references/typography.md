# Low-vision typography — Atkinson Hyperlegible

Read [`../SKILL.md`](../SKILL.md) first for the activation contract.

**Status: recommended, not required.** Standard §18 sets no typeface rule, and
§12 still names Share Tech Mono (headings) and Inconsolata (body and code) as
the default fonts. Atkinson Hyperlegible is this skill's recommended
**accessible-mode** typeface. It never replaces the §12 fonts in the default
experience, and a project that ships accessible mode without it is not
non-compliant.

## Why this family

It was developed specifically to make text more legible for readers with low
vision and to improve reading comprehension. At its core it is a traditional
grotesque sans-serif, but it departs from that tradition where doing so helps:
distinctive, sometimes unexpected letterforms keep easily confused characters
apart (`I` `l` `1`, `O` `0`, `B` `8`).

**Background.** The Braille Institute hired Applied Design Works to create a
new brand identity for its 2019 centennial. The designers found no existing
typeface that met their legibility, readability and branding goals, so they
drew one. They were wary of fonts in which every character looks dramatically
different, since those can be harder for some people to read; the aim is to be
distinct and still read smoothly. The name honors the institute's founder,
J. Robert Atkinson, and the circular shapes in the design refer to Braille dots.

**Later versions.** Next refines the original with new weights, improved
kerning, refined curves, added symbols and wider language support. Mono is the
monospaced version, aimed at developers with low vision.

It is a legibility aid, not a conformance claim: no WCAG success criterion is
met by choosing a font. Contrast, text resizing and spacing still have to pass
on their own.

## The family

| Family name | Use for | Weights | License |
|-------------|---------|---------|---------|
| **Atkinson Hyperlegible Next** | Headings, body, UI labels | 200–800, upright and italic, static or variable | OFL-1.1 |
| **Atkinson Hyperlegible Mono** | Code, logs, tables, terminals | 200–800, upright and italic, static or variable | OFL-1.1 |
| Atkinson Hyperlegible (2020 original) | Only where already installed | 400 and 700, upright and italic | OFL-1.1 |

Prefer Next and Mono for new work. All three are on Google Fonts, and OFL is on
§12's list of acceptable licenses. The nixpkgs attributes are
`atkinson-hyperlegible-next` and `atkinson-hyperlegible-mono`.

Sources: [Next](https://github.com/googlefonts/atkinson-hyperlegible-next),
[Mono](https://github.com/googlefonts/atkinson-hyperlegible-next-mono),
[original](https://github.com/googlefonts/atkinson-hyperlegible). Design
background:
[Google Fonts](https://fonts.google.com/specimen/Atkinson+Hyperlegible/about).

## Coverage: always declare a fallback

The family covers **Latin only** (checked against the upstream Next and Mono
files, 2026-12-25). It has no Arabic, Hebrew or Cyrillic, only stray Greek
symbols, and incomplete Vietnamese. Mono also has no box-drawing, block,
Braille-pattern or Powerline glyphs.

- End every font stack with a generic family, so missing glyphs come from a
  system font instead of rendering as empty boxes.
- For a localized interface, choose a legible font for each other script. Do
  not present Atkinson Hyperlegible as serving those readers.
- In a TUI, expect borders and Powerline symbols to come from the terminal's
  fallback font. Check that they still align.

## When to apply it

1. **The user's own font choice wins.** If the user set a font in the
   application or the platform, keep it, in accessible mode too.
2. Otherwise, **accessible mode** (§18.1) selects this family.
3. Otherwise, the §12 defaults apply, unchanged.

Do not add a separate toggle such as `--hyperlegible`: §18.1 is one switch. A
general font setting that lists this family among its choices is fine.

Use Regular (400) or heavier for text; avoid ExtraLight and Light. Replacing
the font changes text widths, so check for clipping and truncation.

## Per surface

### CLI and TUI

An application cannot choose the terminal's font. Never try to change it.
Recommend Atkinson Hyperlegible Mono in the manual's accessibility section
(§8), and let the user set it in their terminal emulator.

### Web and HTML documents

§9.1 forbids fetching fonts from a third-party host, so never link the Google
Fonts CDN. Declare `local()` first; bundle the file only when every reader must
see this font.

```css
@font-face {
  font-family: "A11y Sans";
  src: local("Atkinson Hyperlegible Next Regular"),
       local("AtkinsonHyperlegibleNext-Regular"),
       url("fonts/AtkinsonHyperlegibleNext-Regular.woff2") format("woff2");
  font-weight: 400;
}
@font-face {
  font-family: "A11y Sans";
  src: local("Atkinson Hyperlegible Next Bold"),
       local("AtkinsonHyperlegibleNext-Bold"),
       url("fonts/AtkinsonHyperlegibleNext-Bold.woff2") format("woff2");
  font-weight: 700;
}

/* The application sets data-accessible when §18.1 resolves to enabled, and
   data-user-font when the user has chosen a font, which must win. */
:root[data-accessible="true"]:not([data-user-font]) body {
  font-family: "A11y Sans", sans-serif;
}
```

Drop the `url()` entries when nothing is bundled. Declare Mono the same way,
ending its stack in `monospace`.

### GUI toolkits

Ask the toolkit for the family by name, with a generic fallback, or register a
bundled copy as an application font (Flutter: `fonts:` in `pubspec.yaml`; Qt:
`QFontDatabase::addApplicationFont`). Never install a font system-wide on the
user's behalf.

## Bundling the files

- Ship upstream's `OFL.txt` text as `LICENSES/OFL-1.1.txt` and record the font
  files' copyright and license in `REUSE.toml` or a `.license` sidecar per file
  (§4.3).
- Keep the files unmodified. If you subset or convert them, first read the
  copyright lines of that release's `OFL.txt` for a Reserved Font Name, which a
  modified version may not use.
- Credit the Braille Institute in `CREDITS.md` where §15.3 applies.
