#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
"""Two palette gates in one file: re-derived ratios, and CVD floors.

Why this exists
---------------
Standard §11 states contrast ratios as measured facts — 362 of them at v3.5.0,
more since — and §11.3.10/§11.3.11 state CVD-safety as a measured fact: no two
role tokens of a CVD-optimized palette fall below a recorded CIEDE2000 distance
under simulated dichromacy. Neither claim had a gate. A hex edited in the TOML
with a stale ratio beside it is a false accessibility claim, and a palette
that drifts off its lightness ladder loses the property its section exists to
guarantee — silently, in both cases, because nothing recomputes.

Part 1 re-derives every declared ratio with the WCAG 2.2 relative-luminance
formula and fails on any disagreement beyond rounding (declared values carry
two decimals, so a correct declaration is within 0.005 of the recomputation;
the tolerance is 0.01). This runs over the WHOLE family, not just the new
palettes: the v2.08 entry recorded "all 362 contrast ratios re-derived: zero
mismatches" as a one-time human act, and this step is that act made permanent.

Part 2 enforces the CVD floors. Themes whose `rules` table carries
`cvd-optimized = true` (v2.18: steelbore-umbra, steelbore-albedo, and their
high-contrast siblings) must hold:

  * every foreground token >= 4.5:1 on all three of their backgrounds;
  * the -high-contrast sibling: every foreground >= 7:1 on the canvas, and
    >= 4.5:1 on both surfaces — so the sibling is strictly safer, the property
    §11.1.1 states for Modern's sibling;
  * the sibling keeps the same canvas (high contrast lifts foregrounds,
    never abandons the background);
  * every distinct pair of foreground tokens stays >= the theme's declared
    `cvd-floor` CIEDE2000 apart, simulated as protanopia, deuteranopia and
    tritanopia.

The simulation is Machado, Oliveira & Fernandes, "A Physiologically-based
Model for Simulation of Color Vision Deficiency", IEEE TVCG 15(6) 2009,
pp. 1291-1298 — the severity-1.0 matrices transcribed from the authors' own
reference table (inf.ufrgs.br/~oliveira/pubs_files/CVD_Simulation). Cone
responses are linear in retinal photon flux, so the matrix is applied to
LINEAR RGB: sRGB decode -> matrix -> re-encode, the same decode the WCAG
formula uses. Applying the matrix to gamma-encoded bytes is deterministic,
repeatable, and wrong — mid-tones land a third of a stop off.

Why a floor per theme rather than one constant: the dark canvas reaches 10.5+
everywhere, but a light canvas holds every AA text token below roughly L* 40,
and the high-contrast sibling must lift its low tokens INTO that compressed
range — so §11.3.11 records 10.0 for the base and 8.0 for the sibling, both
measured, both enforced here. The floors live in the TOML so the contract
travels with the values; this file reads them and refuses their absence.

Usage:
    check-palette-cvd.py [ROOT]
"""

from __future__ import annotations

import itertools
import os
import pathlib
import sys
import tomllib

TOML_REL = os.path.join("steelbore-color-palette", "assets", "steelbore.toml")
TOLERANCE = 0.01

FG_ROLES = ["foreground", "accent", "structure", "success", "error",
            "warning", "focus", "border"]
SIMS = ("protanopia", "deuteranopia", "tritanopia")

# Machado et al. (2009) Table 1, severity 1.0 (dichromacy), sRGB. Rows in
# order; applied to linear-light RGB.
MACHADO_1_0 = {
    "protanopia": (
        (0.152286, 1.052583, -0.204868),
        (0.114503, 0.786281, 0.099216),
        (-0.003882, -0.048116, 1.051998),
    ),
    "deuteranopia": (
        (0.367322, 0.860646, -0.227968),
        (0.280085, 0.672501, 0.047413),
        (-0.011820, 0.042940, 0.968881),
    ),
    "tritanopia": (
        (1.255528, -0.076749, -0.178779),
        (-0.078411, 0.930809, 0.147602),
        (0.004733, 0.691367, 0.303900),
    ),
}


# ---------------------------------------------------------------------------
# Colour math: WCAG 2.2 relative luminance, sRGB <-> linear, CIELAB, CIEDE2000
# ---------------------------------------------------------------------------

def hex_to_rgb01(value: str) -> tuple[float, float, float]:
    h = value.lstrip("#")
    return tuple(int(h[i:i + 2], 16) / 255.0 for i in (0, 2, 4))  # type: ignore[return-value]


def srgb_to_linear(c: float) -> float:
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def linear_to_srgb(c: float) -> float:
    return 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055


def rel_lum(value: str) -> float:
    r, g, b = (srgb_to_linear(c) for c in hex_to_rgb01(value))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(fg: str, bg: str) -> float:
    l1, l2 = rel_lum(fg), rel_lum(bg)
    if l1 < l2:
        l1, l2 = l2, l1
    return (l1 + 0.05) / (l2 + 0.05)


def simulate(value: str, deficiency: str) -> tuple[float, float, float]:
    """sRGB hex -> simulated linear-light channels (not re-encoded).

    Returns linear values; callers feed them to Lab, which is defined on
    linear tristimulus values anyway, so no re-encode round-trip is needed.
    """
    m = MACHADO_1_0[deficiency]
    r, g, b = (srgb_to_linear(c) for c in hex_to_rgb01(value))
    out = []
    for row in m:
        v = row[0] * r + row[1] * g + row[2] * b
        out.append(min(1.0, max(0.0, v)))
    return (out[0], out[1], out[2])


_MAT_RGB2XYZ = (
    (0.4124564, 0.3575761, 0.1804375),
    (0.2126729, 0.7151522, 0.0721750),
    (0.0193339, 0.1191920, 0.9503041),
)
_WP = (0.95047, 1.00000, 1.08883)  # D65


def _lab_f(t: float) -> float:
    return t ** (1 / 3) if t > 216 / 24389 else (841 / 108) * t + 4 / 29


def linear_to_lab(rgb: tuple[float, float, float]) -> tuple[float, float, float]:
    x = sum(_MAT_RGB2XYZ[0][i] * rgb[i] for i in range(3)) / _WP[0]
    y = sum(_MAT_RGB2XYZ[1][i] * rgb[i] for i in range(3)) / _WP[1]
    z = sum(_MAT_RGB2XYZ[2][i] * rgb[i] for i in range(3)) / _WP[2]
    fx, fy, fz = _lab_f(x), _lab_f(y), _lab_f(z)
    return (116 * fy - 16, 500 * (fx - fy), 200 * (fy - fz))


def lab_of(value: str) -> tuple[float, float, float]:
    return linear_to_lab(tuple(srgb_to_linear(c) for c in hex_to_rgb01(value)))


def simulated_lab(value: str, deficiency: str) -> tuple[float, float, float]:
    return linear_to_lab(simulate(value, deficiency))


def ciede2000(lab1, lab2) -> float:
    """CIEDE2000, Sharma, Wu & Dalal (2005) formulation, kL = kC = kH = 1."""
    import math

    L1, a1, b1 = lab1
    L2, a2, b2 = lab2

    C1 = math.hypot(a1, b1)
    C2 = math.hypot(a2, b2)
    Cbar = (C1 + C2) / 2.0
    Cbar7 = Cbar ** 7
    G = 0.5 * (1 - (Cbar7 / (Cbar7 + 25 ** 7)) ** 0.5)
    a1p, a2p = (1 + G) * a1, (1 + G) * a2
    C1p = math.hypot(a1p, b1)
    C2p = math.hypot(a2p, b2)

    def hue(ap, b):
        if ap == 0 and b == 0:
            return 0.0
        return math.degrees(math.atan2(b, ap)) % 360.0

    h1p, h2p = hue(a1p, b1), hue(a2p, b2)
    dLp = L2 - L1
    dCp = C2p - C1p

    if C1p * C2p == 0:
        dhp = 0.0
    else:
        d = h2p - h1p
        if abs(d) <= 180:
            dhp = d
        elif d > 180:
            dhp = d - 360
        else:
            dhp = d + 360
    dHp = 2 * (C1p * C2p) ** 0.5 * math.sin(math.radians(dhp) / 2)

    Lbarp = (L1 + L2) / 2.0
    Cbarp = (C1p + C2p) / 2.0
    if C1p * C2p == 0:
        hbarp = h1p + h2p
    else:
        d = abs(h1p - h2p)
        s = h1p + h2p
        if d <= 180:
            hbarp = s / 2
        elif s < 360:
            hbarp = (s + 360) / 2
        else:
            hbarp = (s - 360) / 2

    T = (1 - 0.17 * math.cos(math.radians(hbarp - 30))
         + 0.24 * math.cos(math.radians(2 * hbarp))
         + 0.32 * math.cos(math.radians(3 * hbarp + 6))
         - 0.20 * math.cos(math.radians(4 * hbarp - 63)))
    dtheta = 30 * math.exp(-(((hbarp - 275) / 25) ** 2))
    RC = 2 * (Cbarp ** 7 / (Cbarp ** 7 + 25 ** 7)) ** 0.5
    SL = 1 + (0.015 * (Lbarp - 50) ** 2) / (20 + (Lbarp - 50) ** 2) ** 0.5
    SC = 1 + 0.045 * Cbarp
    SH = 1 + 0.015 * Cbarp * T
    RT = -math.sin(math.radians(2 * dtheta)) * RC

    return ((dLp / SL) ** 2
            + (dCp / SC) ** 2
            + (dHp / SH) ** 2
            + RT * (dCp / SC) * (dHp / SH)) ** 0.5


# ---------------------------------------------------------------------------
# The gates
# ---------------------------------------------------------------------------

def check_ratios(data: dict) -> list[str]:
    """Part 1 — every declared ratio re-derived from its own hexes."""
    problems = []
    checked = 0
    for slug, theme in data["themes"].items():
        bg = theme.get("background")
        if not isinstance(bg, str) or not bg.startswith("#"):
            continue
        for table, bg_key in (("vs-background", "background"),
                              ("vs-surface", "surface"),
                              ("vs-surface-alt", "surface-alt")):
            declared = (theme.get("contrast") or {}).get(table)
            if not isinstance(declared, dict):
                continue
            bg_hex = theme[bg_key]
            for role, value in declared.items():
                token = theme.get(role)
                if not isinstance(token, str) or not token.startswith("#"):
                    continue
                if not isinstance(value, str) or ":" not in value:
                    continue
                want = float(value.split(":")[0])
                got = contrast(token, bg_hex)
                checked += 1
                if abs(want - got) > TOLERANCE:
                    problems.append(
                        f"{slug}: {role} vs {bg_key} declares {want:.2f}:1, "
                        f"re-derives {got:.2f}:1"
                    )
    print(f"ratio re-derivation: {checked} declared ratios checked")
    return problems


def distinct_fg(theme: dict) -> list[str]:
    roles, seen = [], {}
    for role in FG_ROLES:
        hx = theme.get(role)
        if isinstance(hx, str) and hx.upper() not in seen:
            seen[hx.upper()] = role
            roles.append(role)
    return roles


def check_cvd(data: dict) -> list[str]:
    """Part 2 — the floors recorded by CVD-optimized themes hold."""
    problems = []
    themes = data["themes"]
    flagged = 0

    for slug, theme in themes.items():
        rules = theme.get("rules")
        if not isinstance(rules, dict) or rules.get("cvd-optimized") is not True:
            continue
        flagged += 1

        floor = rules.get("cvd-floor")
        if not isinstance(floor, (int, float)):
            problems.append(f"{slug}: cvd-optimized without a cvd-floor")
            continue

        bg = theme.get("background")
        if not isinstance(bg, str) or not bg.startswith("#"):
            problems.append(f"{slug}: cvd-optimized theme has no canvas")
            continue

        bgs = {k: theme[k] for k in ("background", "surface", "surface-alt")
               if isinstance(theme.get(k), str) and theme[k].startswith("#")}

        # WCAG floors: 4.5:1 everywhere for a base theme; a -high-contrast
        # sibling must clear 7:1 on the canvas and 4.5:1 on both surfaces.
        is_hc = slug.endswith("-high-contrast")
        for role in FG_ROLES:
            token = theme.get(role)
            if not isinstance(token, str) or not token.startswith("#"):
                continue
            for bg_name, bg_hex in bgs.items():
                r = contrast(token, bg_hex)
                minimum = 7.0 if (is_hc and bg_name == "background") else 4.5
                if r < minimum:
                    problems.append(
                        f"{slug}: {role} on {bg_name} is {r:.2f}:1, "
                        f"floor {minimum}:1"
                    )

        # A sibling keeps its base's canvas; a base theme ships its sibling.
        if is_hc:
            base = themes.get(slug[: -len("-high-contrast")])
            if not isinstance(base, dict):
                problems.append(f"{slug}: no base theme to lift from")
            elif base.get("background") != bg:
                problems.append(
                    f"{slug}: canvas must match its base — high contrast "
                    "lifts foregrounds, never abandons the background"
                )
        else:
            sibling = themes.get(slug + "-high-contrast")
            if not isinstance(sibling, dict):
                problems.append(
                    f"{slug}: cvd-optimized theme ships no "
                    f"{slug}-high-contrast sibling"
                )
            elif sibling.get("background") != bg:
                problems.append(f"{slug}-high-contrast: canvas drifted")

        # The floor itself: pairwise CIEDE2000 in each simulated space.
        roles = distinct_fg(theme)
        worst = None
        for deficiency in SIMS:
            labs = {r: simulated_lab(theme[r], deficiency) for r in roles}
            for a, b in itertools.combinations(roles, 2):
                d = ciede2000(labs[a], labs[b])
                if worst is None or d < worst[0]:
                    worst = (d, deficiency, a, b)
        if worst is not None:
            d, deficiency, a, b = worst
            print(f"cvd floor: {slug} worst pair {d:.2f} "
                  f"({deficiency}: {a} vs {b}, floor {floor})")
            if d < float(floor):
                problems.append(
                    f"{slug}: {a} vs {b} under {deficiency} is "
                    f"{d:.2f} CIEDE2000, floor {floor}"
                )

    print(f"cvd floors: {flagged} CVD-optimized themes checked")
    if flagged == 0:
        problems.append(
            "no theme carries cvd-optimized = true — §11.3.10/§11.3.11 "
            "should have marked steelbore-umbra and steelbore-albedo"
        )
    return problems


def main(argv: list[str]) -> int:
    root = argv[0] if argv else "."
    toml_path = pathlib.Path(root) / TOML_REL
    with toml_path.open("rb") as fh:
        data = tomllib.load(fh)

    problems = check_ratios(data) + check_cvd(data)

    if problems:
        print("palette CVD gate failures:", file=sys.stderr)
        for p in problems:
            print(f"  {p}", file=sys.stderr)
        print(
            "\nStandard §11: ratios are measurements, and §11.3.10/§11.3.11 "
            "are measured properties. Re-derive from the hexes with the WCAG "
            "2.2 relative-luminance formula, and re-run the Machado (2009) "
            "simulation before committing a palette change.",
            file=sys.stderr,
        )
        return 1

    print("palette CVD gate OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
