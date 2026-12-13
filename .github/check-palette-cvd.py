#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Palette gates: re-derived contrast ratios, and the §11.1.1 CVD siblings.

Why this exists
---------------
Standard §11 states its contrast ratios as measured facts, and from v2.18
§11.1.1 states colour-vision-deficiency (CVD) safety the same way: the
`-cvd` siblings keep every gated pair of role tokens at least a recorded
CIEDE2000 distance apart under simulated CVD, and keep their text legible
both before and after simulation. Neither claim had a gate. A hex edited in
the TOML with a stale ratio beside it is a false accessibility claim, and a
sibling nudged off its values loses the property its clause exists to
guarantee — silently, because nothing recomputes.

Part 1 re-derives every declared ratio in the WHOLE family with the WCAG 2.2
relative-luminance formula and fails on any disagreement beyond rounding
(declared values carry two decimals; the tolerance is 0.01).

Part 2 gates every theme listed in `[meta] cvd-set` or (v2.19) `[meta]
cvd-native`, with the parameters in the TOML's `[cvd]` table:

  * text roles (foreground, accent, structure, success, error, warning and
    the `extended` info / diff-* roles) >= 4.5:1 on the canvas and both
    surfaces; a `-high-contrast` sibling >= 7:1 on its canvas;
  * focus and border >= 3:1 (non-text) on all three backgrounds;
  * ANSI slots 1-15 >= 4.5:1 on the canvas (slot 0 is exempt, and on a light
    canvas so are the "white" slots 7 and 15, which play the fill role there);
  * perceived contrast — the WCAG ratio re-derived from the SIMULATED pair —
    >= 4.5:1 on the canvas and >= 3:1 on both surfaces, under every gated
    simulation: a protanope sees the simulated red, not the authored one;
  * CIEDE2000 >= `min-delta-e00` for every gated pair, under normal vision
    and protanopia, deuteranopia and tritanopia at severity 1.0 and 0.6.
    Achromatopsia is reported, never gated: with no hue at all, only the
    §18.2.1 [OK]/[WARN]/[ERROR]/[INFO] tags can carry a four-way status;
  * a sibling names its base (`rules.cvd-sibling-of`), keeps the base's canvas
    and surfaces, and `[resolution.cvd]` maps the base to it;
  * a CVD-native theme (`rules.cvd-native = true`) names no base, its palette
    is in `[meta] palette-family`, and `[resolution.cvd]` maps it to itself.

Part 3 keeps the WezTerm schemes in `assets/wezterm/` byte-identical to what
this file renders from the TOML (`--write-wezterm` regenerates them): one per
gated theme and, from v2.21, one per other theme that carries an `ansi` table.

The simulation is Machado, Oliveira & Fernandes, "A Physiologically-based
Model for Simulation of Color Vision Deficiency", IEEE TVCG 15(6) 2009,
pp. 1291-1298, matrices from the authors' Table 1. Cone responses are linear
in photon flux, so the matrix is applied to LINEAR sRGB (decode -> matrix ->
clamp -> re-encode to 8 bits, the value a display would show). CIEDE2000 is
the CIE/ISO 11664-6 formula, implemented per Sharma, Wu & Dalal (2005). This
file and `tools/steelbore-cvd/` (Rust) implement the same arithmetic; the
Rust tool is the design and search instrument, this file is the CI gate, and
`--export` hands the Rust tool its input so no hex is ever retyped.

Usage:
    check-palette-cvd.py [ROOT]                  # gate (CI)
    check-palette-cvd.py [ROOT] --export         # flat input for steelbore-cvd
    check-palette-cvd.py [ROOT] --write-wezterm  # regenerate assets/wezterm/
"""

from __future__ import annotations

import math
import pathlib
import sys
import tomllib

TOML_REL = pathlib.Path("steelbore-color-palette", "assets", "steelbore.toml")
WEZ_REL = pathlib.Path("steelbore-color-palette", "assets", "wezterm")
TOLERANCE = 0.01

TEXT_ROLES = ("foreground", "accent", "structure", "success", "error",
              "warning", "info", "diff-add", "diff-remove", "diff-change")
NONTEXT_ROLES = ("focus", "border")
BACKGROUNDS = ("background", "surface", "surface-alt")

# Machado et al. (2009), Table 1 — severity 1.0 (dichromacy) and 0.6.
MACHADO = {
    "protanopia": ((0.152286, 1.052583, -0.204868),
                   (0.114503, 0.786281, 0.099216),
                   (-0.003882, -0.048116, 1.051998)),
    "deuteranopia": ((0.367322, 0.860646, -0.227968),
                     (0.280085, 0.672501, 0.047413),
                     (-0.011820, 0.042940, 0.968881)),
    "tritanopia": ((1.255528, -0.076749, -0.178779),
                   (-0.078411, 0.930809, 0.147602),
                   (0.004733, 0.691367, 0.303900)),
    "protanomaly": ((0.385450, 0.769005, -0.154455),
                    (0.100526, 0.829802, 0.069673),
                    (-0.007442, -0.022190, 1.029632)),
    "deuteranomaly": ((0.498864, 0.674741, -0.173604),
                      (0.205199, 0.754872, 0.039929),
                      (-0.011131, 0.030969, 0.980162)),
    "tritanomaly": ((1.104996, -0.046633, -0.058363),
                    (-0.032137, 0.971635, 0.060503),
                    (0.001336, 0.317922, 0.680742)),
}

Rgb = tuple[int, int, int]


# ---------------------------------------------------------------------------
# Colour math — kept arithmetically identical to tools/steelbore-cvd/src/color.rs
# ---------------------------------------------------------------------------

def parse_hex(value: str) -> Rgb:
    h = value.strip().lstrip("#")
    if len(h) != 6:
        raise ValueError(f"not a #RRGGBB colour: {value!r}")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16))


def _lin(c: int) -> float:
    v = c / 255.0
    return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4


def _enc(v: float) -> int:
    v = min(1.0, max(0.0, v))
    s = 12.92 * v if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055
    return int(min(255.0, max(0.0, math.floor(s * 255.0 + 0.5))))


def linear(c: Rgb) -> tuple[float, float, float]:
    return (_lin(c[0]), _lin(c[1]), _lin(c[2]))


def luminance(c: Rgb) -> float:
    r, g, b = linear(c)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a: Rgb, b: Rgb) -> float:
    la, lb = luminance(a), luminance(b)
    hi, lo = (la, lb) if la > lb else (lb, la)
    return (hi + 0.05) / (lo + 0.05)


def simulate(c: Rgb, sim: str) -> Rgb:
    if sim == "normal":
        return c
    lr = linear(c)
    if sim == "achromatopsia":
        y = 0.2126 * lr[0] + 0.7152 * lr[1] + 0.0722 * lr[2]
        return (_enc(y), _enc(y), _enc(y))
    m = MACHADO[sim]
    return tuple(_enc(row[0] * lr[0] + row[1] * lr[1] + row[2] * lr[2])
                 for row in m)  # type: ignore[return-value]


def lab(c: Rgb) -> tuple[float, float, float]:
    r, g, b = linear(c)
    x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047
    y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b
    z = (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883

    def f(t: float) -> float:
        return math.copysign(abs(t) ** (1 / 3), t) if t > 216 / 24389 \
            else (24389 / 27 * t + 16) / 116

    fx, fy, fz = f(x), f(y), f(z)
    return (116 * fy - 16, 500 * (fx - fy), 200 * (fy - fz))


def de2000(ca: Rgb, cb: Rgb) -> float:
    """CIEDE2000 (CIE/ISO 11664-6), Sharma, Wu & Dalal (2005), kL=kC=kH=1."""
    l1, a1, b1 = lab(ca)
    l2, a2, b2 = lab(cb)
    c1, c2 = math.hypot(a1, b1), math.hypot(a2, b2)
    cbar = (c1 + c2) / 2
    g = 0.5 * (1 - math.sqrt(cbar ** 7 / (cbar ** 7 + 25 ** 7)))
    a1p, a2p = (1 + g) * a1, (1 + g) * a2
    c1p, c2p = math.hypot(a1p, b1), math.hypot(a2p, b2)

    def hp(bb: float, ap: float) -> float:
        if bb == 0 and ap == 0:
            return 0.0
        h = math.degrees(math.atan2(bb, ap))
        return h + 360 if h < 0 else h

    h1p, h2p = hp(b1, a1p), hp(b2, a2p)
    dlp, dcp = l2 - l1, c2p - c1p
    if c1p * c2p == 0:
        dhp = 0.0
    elif abs(h2p - h1p) <= 180:
        dhp = h2p - h1p
    elif h2p - h1p > 180:
        dhp = h2p - h1p - 360
    else:
        dhp = h2p - h1p + 360
    dhp_big = 2 * math.sqrt(c1p * c2p) * math.sin(math.radians(dhp) / 2)
    lbarp, cbarp = (l1 + l2) / 2, (c1p + c2p) / 2
    if c1p * c2p == 0:
        hbarp = h1p + h2p
    elif abs(h1p - h2p) <= 180:
        hbarp = (h1p + h2p) / 2
    elif h1p + h2p < 360:
        hbarp = (h1p + h2p + 360) / 2
    else:
        hbarp = (h1p + h2p - 360) / 2
    t = (1 - 0.17 * math.cos(math.radians(hbarp - 30))
         + 0.24 * math.cos(math.radians(2 * hbarp))
         + 0.32 * math.cos(math.radians(3 * hbarp + 6))
         - 0.20 * math.cos(math.radians(4 * hbarp - 63)))
    dtheta = 30 * math.exp(-(((hbarp - 275) / 25) ** 2))
    rc = 2 * math.sqrt(cbarp ** 7 / (cbarp ** 7 + 25 ** 7))
    sl = 1 + 0.015 * (lbarp - 50) ** 2 / math.sqrt(20 + (lbarp - 50) ** 2)
    sc = 1 + 0.045 * cbarp
    sh = 1 + 0.015 * cbarp * t
    rt = -math.sin(math.radians(2 * dtheta)) * rc
    return math.sqrt((dlp / sl) ** 2 + (dcp / sc) ** 2 + (dhp_big / sh) ** 2
                     + rt * (dcp / sc) * (dhp_big / sh))


# ---------------------------------------------------------------------------
# Part 1 — every declared ratio re-derived
# ---------------------------------------------------------------------------

def check_ratios(data: dict) -> list[str]:
    problems: list[str] = []
    checked = 0
    for slug, theme in data["themes"].items():
        tables = theme.get("contrast")
        if not isinstance(tables, dict):
            continue
        for table, bg_key in (("vs-background", "background"),
                              ("vs-surface", "surface"),
                              ("vs-surface-alt", "surface-alt")):
            declared = tables.get(table)
            bg = theme.get(bg_key)
            if not isinstance(declared, dict) or not isinstance(bg, str):
                continue
            for role, value in declared.items():
                token = theme.get(role)
                if not (isinstance(token, str) and token.startswith("#")):
                    continue
                want = float(str(value).split(":")[0])
                got = contrast(parse_hex(token), parse_hex(bg))
                checked += 1
                if abs(want - got) > TOLERANCE:
                    problems.append(f"{slug}: {role} vs {bg_key} declares "
                                    f"{want:.2f}:1, re-derives {got:.2f}:1")
    print(f"ratio re-derivation: {checked} declared ratios checked")
    return problems


# ---------------------------------------------------------------------------
# Part 2 — the CVD siblings
# ---------------------------------------------------------------------------

def flatten(theme: dict) -> dict[str, str]:
    """Role -> hex for one CVD theme: §11.1 roles, `extended`, and ANSI."""
    flat = {k: v for k, v in theme.items() if isinstance(v, str)}
    flat.update(theme.get("extended", {}))
    for key, value in theme.get("ansi", {}).items():
        flat["ansi-" + key.removeprefix("color")] = value
    return flat


def gated_pairs(spec: list[str]) -> list[tuple[str, str]]:
    def role(name: str) -> str:
        return "ansi-" + name.removeprefix("color") if name.startswith("color") else name
    return [(role(a), role(b)) for a, b in (p.split("/") for p in spec)]


def check_theme(slug: str, theme: dict, cvd: dict) -> tuple[list[str], list[str]]:
    problems: list[str] = []
    notes: list[str] = []
    flat = flatten(theme)
    is_hc = slug.endswith("-high-contrast")
    light = theme.get("rules", {}).get("high-contrast-direction") == "darken"
    text_cr = float(cvd["text-contrast"])
    hc_cr = float(cvd["high-contrast-canvas-contrast"])
    nontext_cr = float(cvd["non-text-contrast"])
    p_canvas = float(cvd["perceived-canvas-contrast"])
    p_surface = float(cvd["perceived-surface-contrast"])
    min_de = float(cvd["min-delta-e00"])

    try:
        col = {k: parse_hex(v) for k, v in flat.items()}
    except ValueError as exc:
        return [f"{slug}: {exc}"], notes
    missing = [r for r in (*BACKGROUNDS, *TEXT_ROLES, *NONTEXT_ROLES)
               if r not in col]
    missing += [f"ansi-{i}" for i in range(16) if f"ansi-{i}" not in col]
    if missing:
        return [f"{slug}: missing {', '.join(missing)}"], notes

    for bg in BACKGROUNDS:
        for r in TEXT_ROLES:
            floor = hc_cr if (is_hc and bg == "background") else text_cr
            cr = contrast(col[r], col[bg])
            if cr < floor:
                problems.append(f"{slug}: {r} on {bg} = {cr:.2f}:1 < {floor}:1")
        for r in NONTEXT_ROLES:
            cr = contrast(col[r], col[bg])
            if cr < nontext_cr:
                problems.append(f"{slug}: non-text {r} on {bg} = {cr:.2f}:1 "
                                f"< {nontext_cr}:1")
    for i in range(1, 16):
        if light and i in (7, 15):
            continue
        cr = contrast(col[f"ansi-{i}"], col["background"])
        if cr < text_cr:
            problems.append(f"{slug}: ansi color{i} on background = "
                            f"{cr:.2f}:1 < {text_cr}:1")

    gated = [s for s in cvd["gated-simulations"]]
    perceived_min = (math.inf, "")
    for sim in gated:
        for bg in BACKGROUNDS:
            sbg = simulate(col[bg], sim)
            floor = p_canvas if bg == "background" else p_surface
            for r in TEXT_ROLES:
                cr = contrast(simulate(col[r], sim), sbg)
                if cr < perceived_min[0]:
                    perceived_min = (cr, f"{sim} {r} on {bg}")
                if cr < floor:
                    problems.append(f"{slug}: {sim}: perceived contrast {r} "
                                    f"on {bg} = {cr:.2f}:1 < {floor}:1")
    notes.append(f"lowest perceived contrast {perceived_min[0]:.2f}:1 "
                 f"({perceived_min[1]})")

    pairs = gated_pairs(cvd["gated-pairs"])
    for sim in [*gated, *cvd.get("reported-only", [])]:
        worst = (math.inf, "")
        for a, b in pairs:
            d = de2000(simulate(col[a], sim), simulate(col[b], sim))
            if d < worst[0]:
                worst = (d, f"{a}/{b}")
            if sim in gated and d < min_de:
                problems.append(f"{slug}: {sim}: CIEDE2000 {a}/{b} = "
                                f"{d:.1f} < {min_de}")
        tag = "" if sim in gated else "  (reported, not gated)"
        notes.append(f"{sim:<14} worst CIEDE2000 {worst[0]:5.1f}  {worst[1]}{tag}")
    return problems, notes


def gated_slugs(data: dict) -> list[str]:
    """Every theme the CVD gate covers: siblings, then CVD-native themes."""
    meta = data["meta"]
    return [*meta.get("cvd-set", []), *meta.get("cvd-native", [])]


def report(slug: str, theme: dict, cvd: dict) -> list[str]:
    found, notes = check_theme(slug, theme, cvd)
    print(f"{'[OK]' if not found else '[ERROR]'} {slug}")
    for note in notes:
        print(f"       {note}")
    return found


def check_native(data: dict, cvd: dict) -> list[str]:
    problems: list[str] = []
    themes = data["themes"]
    native = data["meta"].get("cvd-native", [])
    family = data["meta"].get("palette-family", [])
    mapping = data["resolution"].get("cvd", {})
    for slug, theme in themes.items():
        if theme.get("rules", {}).get("cvd-native") and slug not in native:
            problems.append(f"{slug}: declares cvd-native but is not in "
                            "[meta] cvd-native")
    for slug in native:
        theme = themes.get(slug)
        if not isinstance(theme, dict):
            problems.append(f"{slug}: listed in [meta] cvd-native but not defined")
            continue
        rules = theme.get("rules", {})
        if rules.get("cvd-native") is not True:
            problems.append(f"{slug}: listed in [meta] cvd-native but its rules "
                            "do not set cvd-native = true")
        if "cvd-sibling-of" in rules:
            problems.append(f"{slug}: a CVD-native theme is no one's sibling — "
                            "drop rules.cvd-sibling-of")
        stem = slug.removesuffix("-high-contrast")
        if stem not in family:
            problems.append(f"{slug}: {stem} is not in [meta] palette-family")
        if mapping.get(stem) != stem:
            problems.append(f"{slug}: [resolution.cvd] must map {stem} to "
                            "itself (CVD-native)")
        problems += report(slug, theme, cvd)
    return problems


def check_cvd(data: dict) -> list[str]:
    problems: list[str] = []
    themes = data["themes"]
    cvd = data.get("cvd")
    cvd_set = data["meta"].get("cvd-set", [])
    mapping = data["resolution"].get("cvd", {})
    if not isinstance(cvd, dict):
        return ["steelbore.toml has no [cvd] table (§11.1.1 CVD method)"]
    if not cvd_set:
        return ["[meta] cvd-set is empty — §11.1.1 (v2.18) defines CVD siblings"]

    for slug, theme in themes.items():
        if "cvd-sibling-of" in theme.get("rules", {}) and slug not in cvd_set:
            problems.append(f"{slug}: declares cvd-sibling-of but is not in "
                            "[meta] cvd-set")

    for slug in cvd_set:
        theme = themes.get(slug)
        if not isinstance(theme, dict):
            problems.append(f"{slug}: listed in [meta] cvd-set but not defined")
            continue
        base = theme.get("rules", {}).get("cvd-sibling-of")
        if base not in themes:
            problems.append(f"{slug}: rules.cvd-sibling-of names no theme ({base!r})")
            continue
        for bg in BACKGROUNDS:
            if theme.get(bg, "").upper() != themes[base].get(bg, "").upper():
                problems.append(f"{slug}: {bg} differs from {base} — a sibling "
                                "keeps its base's canvas and surfaces")
        stem = slug.removesuffix("-high-contrast")
        if mapping.get(base) != stem:
            problems.append(f"{slug}: [resolution.cvd] does not map {base} "
                            f"to {stem}")
        problems += report(slug, theme, cvd)
    problems += check_native(data, cvd)
    print(f"cvd gate: {len(cvd_set)} siblings and "
          f"{len(data['meta'].get('cvd-native', []))} CVD-native themes checked, "
          f"CIEDE2000 floor {cvd['min-delta-e00']}")
    return problems


# ---------------------------------------------------------------------------
# Part 3 — WezTerm schemes, and the flat export for the Rust tool
# ---------------------------------------------------------------------------

def render_wezterm(slug: str, theme: dict) -> str:
    flat = flatten(theme)
    display = theme.get("rules", {}).get("display-name", slug)
    ansi = ", ".join(f'"{flat[f"ansi-{i}"]}"' for i in range(8))
    brights = ", ".join(f'"{flat[f"ansi-{i}"]}"' for i in range(8, 16))
    return "\n".join([
        "# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>",
        "# SPDX-License-Identifier: GPL-3.0-or-later",
        "# Generated by steelbore-cvd from steelbore-color-palette — do not hand-edit.",
        f"# Install: ~/.config/wezterm/colors/{slug}.toml, then config.color_scheme = \"{display}\"",
        "[colors]",
        f'foreground = "{flat["foreground"]}"',
        f'background = "{flat["background"]}"',
        f'cursor_bg = "{flat["accent"]}"',
        f'cursor_fg = "{flat["background"]}"',
        f'cursor_border = "{flat["accent"]}"',
        f'selection_fg = "{flat["foreground"]}"',
        f'selection_bg = "{flat["surface"]}"',
        f'scrollbar_thumb = "{flat["surface"]}"',
        f'split = "{flat["border"]}"',
        f'compose_cursor = "{flat["warning"]}"',
        f"ansi = [{ansi}]",
        f"brights = [{brights}]",
        "",
        "[metadata]",
        f'name = "{display}"',
        'author = "Spacecraft Software"',
        'origin_url = "https://Construct.SpacecraftSoftware.org/"',
        "",
    ])


def check_wezterm(root: pathlib.Path, data: dict, write: bool) -> list[str]:
    problems: list[str] = []
    # Every gated theme, then (v2.21) every other theme that binds a 16-colour
    # `ansi` table — the light palettes ship terminal schemes too.
    slugs = gated_slugs(data)
    slugs += [s for s, t in data["themes"].items()
              if s not in slugs and isinstance(t, dict) and "ansi" in t]
    for slug in slugs:
        theme = data["themes"].get(slug)
        if not isinstance(theme, dict):
            continue
        path = root / WEZ_REL / f"{slug}.toml"
        want = render_wezterm(slug, theme)
        if write:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(want, encoding="utf-8")
            print(f"wrote {path.relative_to(root)}")
        elif not path.is_file() or path.read_text(encoding="utf-8") != want:
            problems.append(f"{WEZ_REL / (slug + '.toml')} drifts from "
                            "steelbore.toml — run with --write-wezterm")
    return problems


def export_flat(data: dict) -> str:
    out = ["# Generated by .github/check-palette-cvd.py --export from steelbore.toml.",
           "# Input for tools/steelbore-cvd; do not edit — edit steelbore.toml.", ""]
    for slug in gated_slugs(data):
        theme = data["themes"][slug]
        rules = theme.get("rules", {})
        out.append(f"[{slug}]")
        out.append(f'display-name = "{rules.get("display-name", slug)}"')
        out.append('polarity = "{}"'.format(
            "light" if rules.get("high-contrast-direction") == "darken" else "dark"))
        if slug.endswith("-high-contrast"):
            out.append('contrast = "aaa"')
        for key, value in flatten(theme).items():
            out.append(f'{key} = "{value}"')
        out.append("")
    return "\n".join(out)


def main(argv: list[str]) -> int:
    flags = {a for a in argv if a.startswith("--")}
    args = [a for a in argv if not a.startswith("--")]
    root = pathlib.Path(args[0] if args else ".")
    with (root / TOML_REL).open("rb") as fh:
        data = tomllib.load(fh)

    if "--export" in flags:
        sys.stdout.write(export_flat(data))
        return 0

    problems = check_ratios(data) + check_cvd(data)
    problems += check_wezterm(root, data, "--write-wezterm" in flags)
    if problems:
        print("palette gate failures:", file=sys.stderr)
        for p in problems:
            print(f"  [ERROR] {p}", file=sys.stderr)
        print("\nStandard §11: ratios are measurements, and the §11.1.1 CVD "
              "siblings carry measured guarantees. Re-derive with the WCAG 2.2 "
              "formula and re-run the Machado (2009) simulation (or "
              "tools/steelbore-cvd) before committing a palette change.",
              file=sys.stderr)
        return 1
    print("palette gate OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
