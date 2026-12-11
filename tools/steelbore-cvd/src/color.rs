// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later
//! Colour math: sRGB <-> linear, WCAG 2.2 contrast, CIELAB (D65), CIEDE2000,
//! OKLab/OKLCH, and colour-vision-deficiency simulation (Machado, Oliveira &
//! Fernandes 2009, applied in linear RGB).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub fn parse(s: &str) -> Option<Rgb> {
        let h = s.trim().trim_start_matches('#');
        if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let v = u32::from_str_radix(h, 16).ok()?;
        Some(Rgb {
            r: (v >> 16) as u8,
            g: (v >> 8) as u8,
            b: v as u8,
        })
    }
    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
    pub fn linear(self) -> [f64; 3] {
        [lin(self.r), lin(self.g), lin(self.b)]
    }
    pub fn from_linear(l: [f64; 3]) -> Rgb {
        Rgb {
            r: enc(l[0]),
            g: enc(l[1]),
            b: enc(l[2]),
        }
    }
}

fn lin(c: u8) -> f64 {
    let c = f64::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn enc(l: f64) -> u8 {
    let l = l.clamp(0.0, 1.0);
    let c = if l <= 0.003_130_8 {
        12.92 * l
    } else {
        1.055 * l.powf(1.0 / 2.4) - 0.055
    };
    (c * 255.0).round().clamp(0.0, 255.0) as u8
}

/// WCAG 2.x relative luminance.
pub fn luminance(c: Rgb) -> f64 {
    let [r, g, b] = c.linear();
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// WCAG 2.x contrast ratio, always >= 1.
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

// ---------------------------------------------------------------- CVD --------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sim {
    Normal,
    Protanopia,
    Deuteranopia,
    Tritanopia,
    Protanomaly,
    Deuteranomaly,
    Tritanomaly,
    Achromatopsia,
}

impl Sim {
    pub const ALL: [Sim; 8] = [
        Sim::Normal,
        Sim::Protanopia,
        Sim::Deuteranopia,
        Sim::Tritanopia,
        Sim::Protanomaly,
        Sim::Deuteranomaly,
        Sim::Tritanomaly,
        Sim::Achromatopsia,
    ];
    /// Simulations that gate a palette (achromatopsia is reported, not gated:
    /// with no hue at all, only lightness and the non-colour cue can carry a
    /// four-way status distinction — §18.2's text tags are what serve it).
    pub const GATED: [Sim; 7] = [
        Sim::Normal,
        Sim::Protanopia,
        Sim::Deuteranopia,
        Sim::Tritanopia,
        Sim::Protanomaly,
        Sim::Deuteranomaly,
        Sim::Tritanomaly,
    ];
    pub fn slug(self) -> &'static str {
        match self {
            Sim::Normal => "normal",
            Sim::Protanopia => "protanopia",
            Sim::Deuteranopia => "deuteranopia",
            Sim::Tritanopia => "tritanopia",
            Sim::Protanomaly => "protanomaly",
            Sim::Deuteranomaly => "deuteranomaly",
            Sim::Tritanomaly => "tritanomaly",
            Sim::Achromatopsia => "achromatopsia",
        }
    }
    fn matrix(self) -> Option<[[f64; 3]; 3]> {
        // Machado et al. 2009, Table 1 — severity 1.0 (dichromacy) and 0.6.
        Some(match self {
            Sim::Normal | Sim::Achromatopsia => return None,
            Sim::Protanopia => [
                [0.152286, 1.052583, -0.204868],
                [0.114503, 0.786281, 0.099216],
                [-0.003882, -0.048116, 1.051998],
            ],
            Sim::Deuteranopia => [
                [0.367322, 0.860646, -0.227968],
                [0.280085, 0.672501, 0.047413],
                [-0.011820, 0.042940, 0.968881],
            ],
            Sim::Tritanopia => [
                [1.255528, -0.076749, -0.178779],
                [-0.078411, 0.930809, 0.147602],
                [0.004733, 0.691367, 0.303900],
            ],
            Sim::Protanomaly => [
                [0.385450, 0.769005, -0.154455],
                [0.100526, 0.829802, 0.069673],
                [-0.007442, -0.022190, 1.029632],
            ],
            Sim::Deuteranomaly => [
                [0.498864, 0.674741, -0.173604],
                [0.205199, 0.754872, 0.039929],
                [-0.011131, 0.030969, 0.980162],
            ],
            Sim::Tritanomaly => [
                [1.104996, -0.046633, -0.058363],
                [-0.032137, 0.971635, 0.060503],
                [0.001336, 0.317922, 0.680742],
            ],
        })
    }
    pub fn apply(self, c: Rgb) -> Rgb {
        let l = c.linear();
        match self {
            Sim::Normal => c,
            Sim::Achromatopsia => {
                let y = 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
                Rgb::from_linear([y, y, y])
            }
            _ => {
                let m = self.matrix().expect("matrix sims");
                let mut o = [0.0; 3];
                for (i, row) in m.iter().enumerate() {
                    o[i] = row[0] * l[0] + row[1] * l[1] + row[2] * l[2];
                }
                Rgb::from_linear(o)
            }
        }
    }
}

// ---------------------------------------------------------------- Lab --------

pub fn lab(c: Rgb) -> [f64; 3] {
    let [r, g, b] = c.linear();
    let x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047;
    let y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
    let z = (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883;
    let f = |t: f64| {
        if t > 216.0 / 24389.0 {
            t.cbrt()
        } else {
            (24389.0 / 27.0 * t + 16.0) / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// CIEDE2000 colour difference (Sharma, Wu & Dalal 2005 formulation).
pub fn de2000(a: Rgb, b: Rgb) -> f64 {
    let [l1, a1, b1] = lab(a);
    let [l2, a2, b2] = lab(b);
    let c1 = (a1 * a1 + b1 * b1).sqrt();
    let c2 = (a2 * a2 + b2 * b2).sqrt();
    let cbar = (c1 + c2) / 2.0;
    let g = 0.5 * (1.0 - (cbar.powi(7) / (cbar.powi(7) + 25f64.powi(7))).sqrt());
    let a1p = (1.0 + g) * a1;
    let a2p = (1.0 + g) * a2;
    let c1p = (a1p * a1p + b1 * b1).sqrt();
    let c2p = (a2p * a2p + b2 * b2).sqrt();
    let hp = |bb: f64, ap: f64| {
        if bb == 0.0 && ap == 0.0 {
            0.0
        } else {
            let h = bb.atan2(ap).to_degrees();
            if h < 0.0 { h + 360.0 } else { h }
        }
    };
    let h1p = hp(b1, a1p);
    let h2p = hp(b2, a2p);
    let dlp = l2 - l1;
    let dcp = c2p - c1p;
    let dhp = if c1p * c2p == 0.0 {
        0.0
    } else if (h2p - h1p).abs() <= 180.0 {
        h2p - h1p
    } else if h2p - h1p > 180.0 {
        h2p - h1p - 360.0
    } else {
        h2p - h1p + 360.0
    };
    let dhp_big = 2.0 * (c1p * c2p).sqrt() * (dhp.to_radians() / 2.0).sin();
    let lbarp = (l1 + l2) / 2.0;
    let cbarp = (c1p + c2p) / 2.0;
    let hbarp = if c1p * c2p == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= 180.0 {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 360.0 {
        (h1p + h2p + 360.0) / 2.0
    } else {
        (h1p + h2p - 360.0) / 2.0
    };
    let t = 1.0 - 0.17 * (hbarp - 30.0).to_radians().cos()
        + 0.24 * (2.0 * hbarp).to_radians().cos()
        + 0.32 * (3.0 * hbarp + 6.0).to_radians().cos()
        - 0.20 * (4.0 * hbarp - 63.0).to_radians().cos();
    let dtheta = 30.0 * (-((hbarp - 275.0) / 25.0).powi(2)).exp();
    let rc = 2.0 * (cbarp.powi(7) / (cbarp.powi(7) + 25f64.powi(7))).sqrt();
    let sl = 1.0 + 0.015 * (lbarp - 50.0).powi(2) / (20.0 + (lbarp - 50.0).powi(2)).sqrt();
    let sc = 1.0 + 0.045 * cbarp;
    let sh = 1.0 + 0.015 * cbarp * t;
    let rt = -(2.0 * dtheta.to_radians()).sin() * rc;
    ((dlp / sl).powi(2)
        + (dcp / sc).powi(2)
        + (dhp_big / sh).powi(2)
        + rt * (dcp / sc) * (dhp_big / sh))
        .sqrt()
}

// -------------------------------------------------------------- OKLCH --------

/// OKLCH -> sRGB; `None` when out of gamut.
pub fn oklch(l: f64, c: f64, h_deg: f64) -> Option<Rgb> {
    let h = h_deg.to_radians();
    let (a, b) = (c * h.cos(), c * h.sin());
    let l_ = l + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = l - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = l - 0.0894841775 * a - 1.2914855480 * b;
    let (l3, m3, s3) = (l_.powi(3), m_.powi(3), s_.powi(3));
    let r = 4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3;
    let g = -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3;
    let bl = -0.0041960863 * l3 - 0.7034186147 * m3 + 1.7076147010 * s3;
    let eps = 1e-4;
    if [r, g, bl].iter().any(|v| *v < -eps || *v > 1.0 + eps) {
        return None;
    }
    Some(Rgb::from_linear([r, g, bl]))
}

pub fn to_oklch(c: Rgb) -> (f64, f64, f64) {
    let [r, g, b] = c.linear();
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    let ll = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s;
    let aa = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
    let bb = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;
    let h = bb.atan2(aa).to_degrees();
    (
        ll,
        (aa * aa + bb * bb).sqrt(),
        if h < 0.0 { h + 360.0 } else { h },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wcag_known() {
        // Values published in steelbore.toml.
        let vn = Rgb::parse("#000027").unwrap();
        assert!((contrast(Rgb::parse("#D9DEE5").unwrap(), vn) - 15.09).abs() < 0.01);
        assert!((contrast(Rgb::parse("#FF5E00").unwrap(), vn) - 6.66).abs() < 0.01);
    }
    #[test]
    fn de2000_sharma_pair1() {
        // Sharma et al. test pair 1 is in Lab; check identity and symmetry instead.
        let a = Rgb::parse("#FF5E00").unwrap();
        let b = Rgb::parse("#FF3B3B").unwrap();
        assert!(de2000(a, a) < 1e-9);
        assert!((de2000(a, b) - de2000(b, a)).abs() < 1e-9);
    }
    #[test]
    fn oklch_roundtrip() {
        let c = Rgb::parse("#8A6CFF").unwrap();
        let (l, ch, h) = to_oklch(c);
        assert_eq!(oklch(l, ch, h).unwrap(), c);
    }
    #[test]
    fn sims_fix_greys() {
        let g = Rgb::parse("#808080").unwrap();
        for s in Sim::ALL {
            let o = s.apply(g);
            assert!(
                (i32::from(o.r) - 128).abs() <= 2 && (i32::from(o.b) - 128).abs() <= 2,
                "{s:?}"
            );
        }
    }
}
