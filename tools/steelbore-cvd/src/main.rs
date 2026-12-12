// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later
//! steelbore-cvd — validate (and search) colour-vision-deficiency-safe
//! Steelbore themes.
//!
//! Commands:
//!   check   <themes.toml> [--json] [--min-de N]     gate every theme
//!   search  <themes.toml> <theme> <tok,tok..> [--iters N] [--seed N] [--min-cr N] [--target ΔE]
//!   wezterm <themes.toml> <theme>                   emit a WezTerm colour scheme
//!   sim     <themes.toml>                           JSON: every token under every simulation
//!   matrix  <themes.toml>                           WCAG contrast of every role on every background
//!
//! Exit codes: 0 pass, 1 gate failure, 2 usage / input error.

mod color;

use color::{Rgb, Sim, contrast, de2000, oklch, to_oklch};
use std::collections::BTreeMap;
use std::process::ExitCode;

type Theme = BTreeMap<String, String>;

/// `--no-ansi`: gate only the UI role tokens (used while tuning them).
static NO_ANSI: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn ansi_enabled() -> bool {
    !NO_ANSI.load(std::sync::atomic::Ordering::Relaxed)
}

/// Ordered list of (theme name, key/value map). Values are raw strings.
fn parse(src: &str) -> Result<Vec<(String, Theme)>, String> {
    let mut out: Vec<(String, Theme)> = Vec::new();
    for (n, raw) in src.lines().enumerate() {
        // Strip a comment: the first '#' outside a quoted string.
        let mut in_q = false;
        let cut = raw.char_indices().find(|&(_, ch)| {
            if ch == '"' {
                in_q = !in_q;
            }
            ch == '#' && !in_q
        });
        let line = cut.map_or(raw, |(i, _)| &raw[..i]).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push((name.trim().to_owned(), Theme::new()));
            continue;
        }
        let (k, v) = line
            .split_once('=')
            .ok_or(format!("line {}: expected key = value", n + 1))?;
        let theme = out
            .last_mut()
            .ok_or(format!("line {}: key outside a [theme] table", n + 1))?;
        theme
            .1
            .insert(k.trim().to_owned(), v.trim().trim_matches('"').to_owned());
    }
    Ok(out)
}

/// Resolve a token; a value of `@other` aliases another token (one level per
/// hop, at most four hops).
fn col(t: &Theme, k: &str) -> Option<Rgb> {
    let mut v = t.get(k)?;
    for _ in 0..4 {
        match v.strip_prefix('@') {
            Some(target) => v = t.get(target)?,
            None => return Rgb::parse(v),
        }
    }
    None
}

fn hexof(t: &Theme, k: &str) -> String {
    col(t, k).map(Rgb::hex).unwrap_or_default()
}

const TEXT_ROLES: [&str; 10] = [
    "foreground",
    "accent",
    "structure",
    "success",
    "error",
    "warning",
    "info",
    "diff-add",
    "diff-remove",
    "diff-change",
];
const NONTEXT_ROLES: [&str; 2] = ["focus", "border"];
const BACKGROUNDS: [&str; 3] = ["background", "surface", "surface-alt"];

/// Pairs that must stay distinguishable under every gated simulation.
fn gated_pairs() -> Vec<(&'static str, &'static str)> {
    let status = ["success", "warning", "error", "info"];
    let mut v = Vec::new();
    for i in 0..status.len() {
        for j in i + 1..status.len() {
            v.push((status[i], status[j]));
        }
    }
    v.extend([
        ("accent", "error"),
        ("accent", "warning"),
        ("accent", "success"),
    ]);
    // Structure (links, headings) must not read as a status.
    v.extend([
        ("structure", "success"),
        ("structure", "warning"),
        ("structure", "error"),
    ]);
    v.extend([
        ("diff-add", "diff-remove"),
        ("diff-add", "diff-change"),
        ("diff-remove", "diff-change"),
    ]);
    // ANSI: the slots CLI tools actually lean on for meaning.
    for (a, b) in [(1, 2), (2, 3), (1, 3), (1, 5), (4, 6)]
        .into_iter()
        .filter(|_| ansi_enabled())
    {
        v.push((ANSI[a], ANSI[b]));
        v.push((ANSI[a + 8], ANSI[b + 8]));
    }
    v
}

const ANSI: [&str; 16] = [
    "ansi-0", "ansi-1", "ansi-2", "ansi-3", "ansi-4", "ansi-5", "ansi-6", "ansi-7", "ansi-8",
    "ansi-9", "ansi-10", "ansi-11", "ansi-12", "ansi-13", "ansi-14", "ansi-15",
];

struct Report {
    failures: Vec<String>,
    worst_de: BTreeMap<&'static str, (f64, String)>,
    contrast_min: f64,
    perceived_min: (f64, String),
}

fn evaluate(t: &Theme, min_de: f64, min_cr: f64) -> Report {
    let mut failures = Vec::new();
    let mut contrast_min = f64::INFINITY;
    // Contrast: text roles on all three backgrounds.
    for bg in BACKGROUNDS {
        let Some(b) = col(t, bg) else {
            failures.push(format!("missing {bg}"));
            continue;
        };
        for r in TEXT_ROLES {
            let Some(f) = col(t, r) else {
                failures.push(format!("missing {r}"));
                continue;
            };
            let cr = contrast(f, b);
            contrast_min = contrast_min.min(cr);
            // A `-high-contrast` theme (key `contrast = "aaa"`) needs >= 7:1 on its canvas.
            let floor = if bg == "background" && t.get("contrast").is_some_and(|v| v == "aaa") {
                7.0
            } else {
                min_cr
            };
            if cr < floor {
                failures.push(format!("contrast {r} on {bg} = {cr:.2}:1 < {floor}:1"));
            }
        }
        for r in NONTEXT_ROLES {
            if let Some(f) = col(t, r) {
                let cr = contrast(f, b);
                if cr < 3.0 {
                    failures.push(format!("non-text {r} on {bg} = {cr:.2}:1 < 3:1"));
                }
            }
        }
    }
    // ANSI text slots vs background. Exempt: slot 0 ("black") always; on a
    // light canvas also the "white" slots 7 and 15, which play the reverse-
    // video / fill role there.
    let light = t.get("polarity").is_some_and(|p| p == "light");
    if let (true, Some(b)) = (ansi_enabled(), col(t, "background")) {
        for (i, k) in ANSI.iter().enumerate().skip(1) {
            if light && (i == 7 || i == 15) {
                continue;
            }
            if let Some(f) = col(t, k) {
                let cr = contrast(f, b);
                contrast_min = contrast_min.min(cr);
                if cr < min_cr {
                    failures.push(format!(
                        "contrast {k} on background = {cr:.2}:1 < {min_cr}:1"
                    ));
                }
            } else if i < 16 {
                failures.push(format!("missing {k}"));
            }
        }
    }
    // Perceived contrast: the same text roles, after simulation, on every
    // background. A dichromat sees the simulated pair, so the WCAG ratio is
    // re-derived from it. Gated on the canvas; surfaces at the large-text floor.
    let mut perceived_min = (f64::INFINITY, String::new());
    for s in Sim::GATED {
        for bg in BACKGROUNDS {
            let Some(b) = col(t, bg) else { continue };
            for r in TEXT_ROLES {
                let Some(f) = col(t, r) else { continue };
                let cr = contrast(s.apply(f), s.apply(b));
                if cr < perceived_min.0 {
                    perceived_min = (cr, format!("{} {r} on {bg}", s.slug()));
                }
                let floor = if bg == "background" { min_cr } else { 3.0 };
                if cr < floor {
                    failures.push(format!(
                        "{}: perceived contrast {r} on {bg} = {cr:.2}:1 < {floor}:1",
                        s.slug()
                    ));
                }
            }
        }
    }
    let mut worst_de: BTreeMap<&'static str, (f64, String)> = BTreeMap::new();
    for s in Sim::ALL {
        let mut worst = (f64::INFINITY, String::new());
        for (a, b) in gated_pairs() {
            let (Some(ca), Some(cb)) = (col(t, a), col(t, b)) else {
                continue;
            };
            let d = de2000(s.apply(ca), s.apply(cb));
            if d < worst.0 {
                worst = (d, format!("{a}/{b}"));
            }
            if Sim::GATED.contains(&s) && d < min_de {
                failures.push(format!("{}: ΔE00 {a}/{b} = {d:.1} < {min_de}", s.slug()));
            }
        }
        worst_de.insert(s.slug(), worst);
    }
    Report {
        failures,
        worst_de,
        contrast_min,
        perceived_min,
    }
}

fn cmd_check(themes: &[(String, Theme)], json: bool, min_de: f64, min_cr: f64) -> ExitCode {
    let mut all_ok = true;
    let mut js = Vec::new();
    for (name, t) in themes {
        let r = evaluate(t, min_de, min_cr);
        all_ok &= r.failures.is_empty();
        if json {
            let worst: Vec<String> = r
                .worst_de
                .iter()
                .map(|(s, (d, p))| format!("\"{s}\":{{\"de\":{d:.2},\"pair\":\"{p}\"}}"))
                .collect();
            let fails: Vec<String> = r
                .failures
                .iter()
                .map(|f| format!("\"{}\"", f.replace('"', "'")))
                .collect();
            js.push(format!(
                "\"{name}\":{{\"pass\":{},\"contrast_min\":{:.2},\"perceived_min\":{{\"cr\":{:.2},\"where\":\"{}\"}},\"worst_de\":{{{}}},\"failures\":[{}]}}",
                r.failures.is_empty(),
                r.contrast_min,
                r.perceived_min.0,
                r.perceived_min.1,
                worst.join(","),
                fails.join(",")
            ));
        } else {
            println!(
                "== {name}: {}",
                if r.failures.is_empty() {
                    "[OK] pass"
                } else {
                    "[ERROR] fail"
                }
            );
            println!("   lowest text contrast: {:.2}:1", r.contrast_min);
            println!(
                "   lowest perceived contrast: {:.2}:1 ({})",
                r.perceived_min.0, r.perceived_min.1
            );
            for (s, (d, p)) in &r.worst_de {
                let tag = if *s == "achromatopsia" {
                    " (reported, not gated)"
                } else {
                    ""
                };
                println!("   {s:<14} worst ΔE00 {d:>5.1}  {p}{tag}");
            }
            for f in &r.failures {
                println!("   [ERROR] {f}");
            }
        }
    }
    if json {
        println!("{{{}}}", js.join(","));
    }
    if all_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

/// Minimum gated ΔE over every pair touching the theme, or -inf if a hard
/// constraint fails: WCAG contrast, non-text contrast, a missing token, or
/// perceived contrast after simulation. A candidate that reads only under
/// normal vision is never an improvement, however well it separates.
fn score(t: &Theme, min_cr: f64) -> f64 {
    let r = evaluate(t, 0.0, min_cr);
    if r.failures.iter().any(|f| {
        f.starts_with("contrast")
            || f.starts_with("non-text")
            || f.starts_with("missing")
            || f.contains(": perceived contrast ")
    }) {
        return f64::NEG_INFINITY;
    }
    Sim::GATED
        .iter()
        .map(|s| r.worst_de[s.slug()].0)
        .fold(f64::INFINITY, f64::min)
}

struct XorShift(u64);
impl XorShift {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Hill-climb the free tokens in OKLCH. Each free token may move at most
/// `max_dh` degrees of hue from its starting value (faithfulness leash).
///
/// With `target > 0` the objective is `min(score, target) * 100` minus the
/// summed CIEDE2000 drift of the free tokens from their starting colours:
/// separation past the target earns nothing, so the search settles on the
/// candidate that reaches the gate with the smallest change to the palette's
/// identity. `target <= 0` maximises the raw score, as before.
#[allow(clippy::too_many_arguments)]
fn cmd_search(
    themes: &mut [(String, Theme)],
    name: &str,
    free: &[String],
    iters: u32,
    seed: u64,
    min_cr: f64,
    max_dh: f64,
    leash: f64,
    min_c: f64,
    target: f64,
) -> ExitCode {
    let Some((_, t)) = themes.iter_mut().find(|(n, _)| n == name) else {
        eprintln!("[ERROR] no theme {name}");
        return ExitCode::from(2);
    };
    let start: BTreeMap<String, (f64, f64, f64)> = free
        .iter()
        .filter_map(|k| col(t, k).map(|c| (k.clone(), to_oklch(c))))
        .collect();
    if start.len() != free.len() {
        eprintln!("[ERROR] a free token is missing from {name}");
        return ExitCode::from(2);
    }
    let mut rng = XorShift(seed.max(1));
    let origins: BTreeMap<String, Rgb> = start
        .iter()
        .map(|(k, v)| (k.clone(), oklch(v.0, v.1, v.2).expect("start in gamut")))
        .collect();
    let objective = |t: &Theme| -> f64 {
        let s = score(t, min_cr);
        if target <= 0.0 || !s.is_finite() {
            return s;
        }
        let drift: f64 = origins
            .iter()
            .map(|(k, o)| col(t, k).map_or(f64::INFINITY, |c| de2000(c, *o)))
            .sum();
        s.min(target) * 100.0 - drift
    };
    let mut best = objective(t);
    eprintln!("[INFO] start objective {best:.2}");
    for i in 0..iters {
        let k = &free[(rng.next() * free.len() as f64) as usize % free.len()];
        let cur = to_oklch(col(t, k).unwrap());
        let temp = 1.0 - f64::from(i) / f64::from(iters);
        let l = (cur.0 + (rng.next() - 0.5) * 0.08 * temp.max(0.1)).clamp(0.2, 0.98);
        let c = (cur.1 + (rng.next() - 0.5) * 0.08 * temp.max(0.1)).clamp(0.0, 0.37);
        let mut h = cur.2 + (rng.next() - 0.5) * 40.0 * temp.max(0.1);
        let h0 = start[k].2;
        let mut dh = (h - h0 + 540.0) % 360.0 - 180.0;
        dh = dh.clamp(-max_dh, max_dh);
        h = (h0 + dh + 360.0) % 360.0;
        let Some(cand) = oklch(l, c.max(min_c), h) else {
            continue;
        };
        let origin = oklch(start[k].0, start[k].1, start[k].2).expect("start in gamut");
        if de2000(cand, origin) > leash {
            continue;
        }
        let old = t.insert(k.clone(), cand.hex()).unwrap();
        let s = objective(t);
        if s >= best {
            best = s;
        } else {
            t.insert(k.clone(), old);
        }
    }
    eprintln!(
        "[INFO] final objective {best:.2}, gate score {:.2}",
        score(t, min_cr)
    );
    for k in free {
        println!("{k} = \"{}\"", t[k]);
    }
    ExitCode::SUCCESS
}

fn cmd_wezterm(themes: &[(String, Theme)], name: &str) -> ExitCode {
    let Some((_, t)) = themes.iter().find(|(n, _)| n == name) else {
        eprintln!("[ERROR] no theme {name}");
        return ExitCode::from(2);
    };
    let g = |k: &str| hexof(t, k);
    let list = |r: std::ops::Range<usize>| {
        r.map(|i| format!("\"{}\"", g(ANSI[i])))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let display = t
        .get("display-name")
        .cloned()
        .unwrap_or_else(|| name.to_owned());
    println!(
        "# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>"
    );
    println!("# SPDX-License-Identifier: GPL-3.0-or-later");
    println!("# Generated by steelbore-cvd from steelbore-color-palette — do not hand-edit.");
    println!(
        "# Install: ~/.config/wezterm/colors/{name}.toml, then config.color_scheme = \"{display}\""
    );
    println!("[colors]");
    println!("foreground = \"{}\"", g("foreground"));
    println!("background = \"{}\"", g("background"));
    println!("cursor_bg = \"{}\"", g("accent"));
    println!("cursor_fg = \"{}\"", g("background"));
    println!("cursor_border = \"{}\"", g("accent"));
    println!("selection_fg = \"{}\"", g("foreground"));
    println!("selection_bg = \"{}\"", g("surface"));
    println!("scrollbar_thumb = \"{}\"", g("surface"));
    println!("split = \"{}\"", g("border"));
    println!("compose_cursor = \"{}\"", g("warning"));
    println!("ansi = [{}]", list(0..8));
    println!("brights = [{}]", list(8..16));
    println!();
    println!("[metadata]");
    println!("name = \"{display}\"");
    println!("author = \"Spacecraft Software\"");
    println!("origin_url = \"https://Construct.SpacecraftSoftware.org/\"");
    ExitCode::SUCCESS
}

fn cmd_sim(themes: &[(String, Theme)]) -> ExitCode {
    let mut out = Vec::new();
    for (name, t) in themes {
        let mut toks = Vec::new();
        for k in t.keys() {
            let Some(c) = col(t, k) else { continue };
            let sims: Vec<String> = Sim::ALL
                .iter()
                .map(|s| format!("\"{}\":\"{}\"", s.slug(), s.apply(c).hex()))
                .collect();
            toks.push(format!("\"{k}\":{{{}}}", sims.join(",")));
        }
        out.push(format!("\"{name}\":{{{}}}", toks.join(",")));
    }
    println!("{{{}}}", out.join(","));
    ExitCode::SUCCESS
}

fn cmd_matrix(themes: &[(String, Theme)]) -> ExitCode {
    for (name, t) in themes {
        println!("== {name}");
        println!(
            "{:<12} {:>8} {:>8} {:>8} {:>8}",
            "role", "hex", "bg", "surface", "surf-alt"
        );
        for r in TEXT_ROLES
            .iter()
            .chain(NONTEXT_ROLES.iter())
            .chain(ANSI.iter())
        {
            let Some(f) = col(t, r) else { continue };
            let cr: Vec<String> = BACKGROUNDS
                .iter()
                .map(|b| col(t, b).map_or("-".into(), |b| format!("{:.2}", contrast(f, b))))
                .collect();
            println!(
                "{r:<12} {:>8} {:>8} {:>8} {:>8}",
                f.hex(),
                cr[0],
                cr[1],
                cr[2]
            );
        }
    }
    ExitCode::SUCCESS
}

fn flag<T: std::str::FromStr>(args: &[String], name: &str, default: T) -> T {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: steelbore-cvd {check|search|wezterm|sim|matrix} <themes.toml> [...]";
    let (Some(cmd), Some(path)) = (args.first(), args.get(1)) else {
        eprintln!("{usage}");
        return ExitCode::from(2);
    };
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("[ERROR] {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let mut themes = match parse(&src) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("[ERROR] {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let min_cr = flag(&args, "--min-cr", 4.5);
    if args.iter().any(|a| a == "--no-ansi") {
        NO_ANSI.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    match cmd.as_str() {
        "check" => cmd_check(
            &themes,
            args.iter().any(|a| a == "--json"),
            flag(&args, "--min-de", 12.0),
            min_cr,
        ),
        "search" => {
            let (Some(name), Some(free)) = (args.get(2), args.get(3)) else {
                eprintln!("{usage}");
                return ExitCode::from(2);
            };
            let free: Vec<String> = free.split(',').map(str::to_owned).collect();
            cmd_search(
                &mut themes,
                name,
                &free,
                flag(&args, "--iters", 20_000),
                flag(&args, "--seed", 0x5EED),
                min_cr,
                flag(&args, "--max-dh", 45.0),
                flag(&args, "--leash", 20.0),
                flag(&args, "--min-c", 0.10),
                flag(&args, "--target", 0.0),
            )
        }
        "wezterm" => match args.get(2) {
            Some(n) => cmd_wezterm(&themes, n),
            None => {
                eprintln!("{usage}");
                ExitCode::from(2)
            }
        },
        "sim" => cmd_sim(&themes),
        "matrix" => cmd_matrix(&themes),
        _ => {
            eprintln!("{usage}");
            ExitCode::from(2)
        }
    }
}
