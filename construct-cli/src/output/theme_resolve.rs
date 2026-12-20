// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Standard §11.6.3 system theme resolution: which member of the Steelbore
//! family renders for this invocation.
//!
//! Stage 1 picks a base palette from `--theme`, the per-user
//! `$XDG_CONFIG_HOME/steelbore/theme.toml`, `SPACECRAFT_THEME`, the system
//! `/etc/steelbore/theme.toml`, then the project default (`steelbore`).
//! Source 5, the platform light/dark preference, is graphical only and never
//! fires in a terminal. Stage 2 picks a sibling of that palette: a pinned
//! variant slug, `NO_COLOR` (mono), `cvd = true`, accessible mode, then the
//! declaration's `high-contrast` key. An unusable slug or an unreadable file
//! is skipped, never fatal.
//!
//! Every value is read from construct's own copy of `steelbore.toml`
//! (`assets/steelbore.toml`); nothing here carries a color. The resolver is a
//! pure function of [`Inputs`], so the whole table is unit-tested.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::theme::{Theme, ROLES};

/// construct's own copy of the palette contract (§11.4: "the application's
/// own copy"). `tests/palette_copy.rs` fails when it drifts from
/// `steelbore-color-palette/assets/steelbore.toml`.
pub(crate) const STEELBORE_TOML: &str = include_str!("../../assets/steelbore.toml");

/// The palette-independent mono theme.
pub(crate) const MONO: &str = "steelbore-mono";
/// The project's §11.4 palette (stage-1 source 6).
const PROJECT_DEFAULT: &str = "steelbore";

/// The parsed parts of `steelbore.toml` resolution needs.
#[derive(Debug, Clone)]
pub(crate) struct Palette {
    /// Slugs resolvable at sources 1–4: the MUST and SHOULD sets (§11.6.1).
    registered: BTreeSet<String>,
    /// §11.5 fidelity slugs: honored at source 1 only.
    fidelity: BTreeSet<String>,
    /// `[resolution.cvd]`: base → CVD sibling (itself for a CVD-native base).
    cvd: BTreeMap<String, String>,
    /// Every variant slug → its base palette.
    base_of: BTreeMap<String, String>,
    /// `[themes.<slug>]` role values.
    themes: BTreeMap<String, BTreeMap<String, String>>,
}

impl Palette {
    /// Parse the embedded copy.
    pub(crate) fn embedded() -> Option<Self> {
        Self::parse(STEELBORE_TOML)
    }

    /// Parse a `steelbore.toml` document.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let doc: toml::Table = text.parse().ok()?;
        let meta = doc.get("meta")?.as_table()?;
        let list = |key: &str| -> Vec<String> {
            meta.get(key)
                .and_then(toml::Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default()
        };
        let mut registered: BTreeSet<String> = BTreeSet::new();
        for key in ["registered-set", "cvd-set", "light-set", "cvd-native"] {
            registered.extend(list(key));
        }
        registered.insert(MONO.to_owned());
        let fidelity: BTreeSet<String> = list("fidelity-palettes").into_iter().collect();

        let resolution = doc.get("resolution").and_then(toml::Value::as_table);
        let cvd: BTreeMap<String, String> = resolution
            .and_then(|r| r.get("cvd"))
            .and_then(toml::Value::as_table)
            .map(|t| {
                t.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_owned())))
                    .collect()
            })
            .unwrap_or_default();

        let mut themes = BTreeMap::new();
        if let Some(all) = doc.get("themes").and_then(toml::Value::as_table) {
            for (slug, table) in all {
                let Some(table) = table.as_table() else {
                    continue;
                };
                let roles: BTreeMap<String, String> = ROLES
                    .iter()
                    .filter_map(|r| {
                        table
                            .get(*r)
                            .and_then(toml::Value::as_str)
                            .map(|v| ((*r).to_owned(), v.to_owned()))
                    })
                    .collect();
                themes.insert(slug.clone(), roles);
            }
        }

        // Variant → base. Every base in the family carries `<base>-high-contrast`;
        // `[resolution.cvd]` names the CVD sibling, whose own `-high-contrast`
        // is the CVD high-contrast reading.
        let mut base_of = BTreeMap::new();
        for base in list("palette-family")
            .into_iter()
            .chain(list("fidelity-palettes"))
        {
            base_of.insert(format!("{base}-high-contrast"), base.clone());
            if let Some(sib) = cvd.get(&base).filter(|s| **s != base) {
                base_of.insert(sib.clone(), base.clone());
                base_of.insert(format!("{sib}-high-contrast"), base.clone());
            }
            base_of.entry(base.clone()).or_insert(base);
        }

        Some(Self {
            registered,
            fidelity,
            cvd,
            base_of,
            themes,
        })
    }

    /// Whether `slug` may be used at stage-1 source `source` and has a theme
    /// table whose eleven roles all parse.
    fn usable(&self, slug: &str, source: Source) -> bool {
        let allowed = self.registered.contains(slug)
            || (source == Source::Flag && self.fidelity.contains(slug));
        allowed && self.theme(slug).is_some()
    }

    /// A slug's base palette (`steelbore-high-contrast` → `steelbore`).
    fn base(&self, slug: &str) -> String {
        self.base_of
            .get(slug)
            .cloned()
            .unwrap_or_else(|| slug.to_owned())
    }

    /// Build the role tokens for `slug`.
    pub(crate) fn theme(&self, slug: &str) -> Option<Theme> {
        let roles = self.themes.get(slug)?;
        Theme::from_roles(slug, |r| roles.get(r).cloned())
    }
}

/// A stage-1 source (§11.6.3).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum Source {
    /// 1 — `--theme=<slug>`.
    Flag,
    /// 2 — the per-user declaration's `active`.
    UserFile,
    /// 3 — `SPACECRAFT_THEME`.
    Env,
    /// 4 — the system declaration's `active`.
    SystemFile,
    /// 6 — the project's §11.4 palette.
    Default,
}

impl Source {
    /// Lowercase label for diagnostics.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Flag => "flag",
            Self::UserFile => "user-file",
            Self::Env => "env",
            Self::SystemFile => "system-file",
            Self::Default => "default",
        }
    }

    /// Only sources 1–3 can pin a variant (stage-2 signal 1).
    fn can_pin(self) -> bool {
        matches!(self, Self::Flag | Self::UserFile | Self::Env)
    }
}

/// The stage-2 signal that chose the rendered sibling.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum Overlay {
    /// 1 — the deciding source named a variant slug.
    Pinned,
    /// 2 — `NO_COLOR` ⇒ `steelbore-mono`.
    NoColor,
    /// 3 — `cvd = true`.
    Cvd,
    /// 4 — §18.1 accessible mode.
    Accessible,
    /// 5 — the declaration's `high-contrast` key.
    HighContrast,
    /// 6 — none: the stage-1 palette itself.
    None,
}

impl Overlay {
    /// Lowercase label for diagnostics.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Pinned => "pinned",
            Self::NoColor => "no-color",
            Self::Cvd => "cvd",
            Self::Accessible => "accessible",
            Self::HighContrast => "high-contrast",
            Self::None => "none",
        }
    }
}

/// One parsed `theme.toml` declaration (§11.6.4). Absent keys are `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Declaration {
    pub(crate) active: Option<String>,
    pub(crate) high_contrast: Option<bool>,
    pub(crate) cvd: Option<bool>,
}

/// Why a declaration file was not used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FileProblem {
    pub(crate) path: PathBuf,
    pub(crate) reason: String,
}

/// Keys §11.6.4 defines. Anything else makes the file ignored with a warning.
const THEME_KEYS: [&str; 6] = [
    "active",
    "dark",
    "light",
    "follow-color-scheme",
    "high-contrast",
    "cvd",
];
const META_KEYS: [&str; 2] = ["standard", "source"];

/// Parse a declaration file's text. `Err` carries the reason it is ignored.
pub(crate) fn parse_declaration(text: &str) -> Result<Declaration, String> {
    let doc: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| format!("not valid TOML: {}", e.message()))?;
    for key in doc.keys() {
        if key != "theme" && key != "meta" {
            return Err(format!("unknown table `{key}`"));
        }
    }
    let check = |name: &str, allowed: &[&str]| -> Result<Option<&toml::Table>, String> {
        match doc.get(name) {
            None => Ok(None),
            Some(v) => {
                let t = v
                    .as_table()
                    .ok_or_else(|| format!("`{name}` is not a table"))?;
                if let Some(k) = t.keys().find(|k| !allowed.contains(&k.as_str())) {
                    return Err(format!("unknown key `{name}.{k}`"));
                }
                Ok(Some(t))
            }
        }
    };
    let theme = check("theme", &THEME_KEYS)?;
    check("meta", &META_KEYS)?;
    let Some(theme) = theme else {
        return Ok(Declaration::default());
    };
    let string = |k: &str| -> Result<Option<String>, String> {
        theme.get(k).map_or(Ok(None), |v| {
            v.as_str()
                .map(|s| Some(s.to_owned()))
                .ok_or_else(|| format!("`theme.{k}` is not a string"))
        })
    };
    let boolean = |k: &str| -> Result<Option<bool>, String> {
        theme.get(k).map_or(Ok(None), |v| {
            v.as_bool()
                .map(Some)
                .ok_or_else(|| format!("`theme.{k}` is not a boolean"))
        })
    };
    // `dark` / `light` / `follow-color-scheme` feed source 5, which never
    // fires in a terminal; they are type-checked and otherwise unused.
    string("dark")?;
    string("light")?;
    boolean("follow-color-scheme")?;
    Ok(Declaration {
        active: string("active")?,
        high_contrast: boolean("high-contrast")?,
        cvd: boolean("cvd")?,
    })
}

/// Read and parse one declaration file. `Ok(None)` when the file is absent
/// (no declaration at its source).
pub(crate) fn read_declaration(path: &Path) -> Result<Option<Declaration>, FileProblem> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse_declaration(&text)
            .map(Some)
            .map_err(|reason| FileProblem {
                path: path.to_owned(),
                reason,
            }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(FileProblem {
            path: path.to_owned(),
            reason: format!("cannot be read: {e}"),
        }),
    }
}

/// Everything the resolver reads, gathered by [`gather`] or built by tests.
#[derive(Debug, Clone, Default)]
pub(crate) struct Inputs {
    pub(crate) flag: Option<String>,
    pub(crate) user: Option<Declaration>,
    pub(crate) env: Option<String>,
    pub(crate) system: Option<Declaration>,
    pub(crate) no_color: bool,
    pub(crate) accessible: bool,
}

/// A slug that was offered and discarded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Skipped {
    pub(crate) slug: String,
    pub(crate) source: Source,
}

/// The outcome of resolution.
#[derive(Debug, Clone)]
pub(crate) struct Resolution {
    /// The theme that renders.
    pub(crate) theme: Theme,
    /// The stage-1 base palette.
    pub(crate) base: String,
    /// The stage-1 source that decided it.
    pub(crate) source: Source,
    /// The stage-2 signal that chose the sibling.
    pub(crate) overlay: Overlay,
    /// Slugs discarded on the way, highest source first.
    pub(crate) skipped: Vec<Skipped>,
    /// Why a `cvd = true` request fell through, when it did.
    pub(crate) cvd_fallthrough: Option<String>,
}

/// Run §11.6.3 over `inputs`.
pub(crate) fn resolve(palette: &Palette, inputs: &Inputs) -> Option<Resolution> {
    let candidates = [
        (Source::Flag, inputs.flag.clone()),
        (
            Source::UserFile,
            inputs.user.as_ref().and_then(|d| d.active.clone()),
        ),
        (Source::Env, inputs.env.clone().filter(|s| !s.is_empty())),
        (
            Source::SystemFile,
            inputs.system.as_ref().and_then(|d| d.active.clone()),
        ),
    ];
    let mut skipped = Vec::new();
    let mut decided = None;
    for (source, slug) in candidates {
        let Some(slug) = slug else { continue };
        if palette.usable(&slug, source) {
            decided = Some((source, slug));
            break;
        }
        skipped.push(Skipped { slug, source });
    }
    let (source, named) = decided.unwrap_or((Source::Default, PROJECT_DEFAULT.to_owned()));
    let base = palette.base(&named);

    // Every key but `active` comes from the highest-precedence file that has it.
    let merged = |get: fn(&Declaration) -> Option<bool>| {
        inputs
            .user
            .as_ref()
            .and_then(get)
            .or_else(|| inputs.system.as_ref().and_then(get))
            .unwrap_or(false)
    };
    let cvd = merged(|d| d.cvd);
    let high_contrast = merged(|d| d.high_contrast);
    let wants_hc = inputs.accessible || high_contrast;
    let hc_overlay = if inputs.accessible {
        Overlay::Accessible
    } else {
        Overlay::HighContrast
    };

    // `steelbore-mono` is a variant of no palette, so it is its own base.
    let pinned = source.can_pin() && (named != base || named == MONO);
    let mut cvd_fallthrough = None;
    let pick = |slug: &str| palette.usable(slug, source).then(|| slug.to_owned());

    let (slug, overlay) = if pinned {
        (named.clone(), Overlay::Pinned)
    } else if inputs.no_color {
        (MONO.to_owned(), Overlay::NoColor)
    } else {
        let via_cvd = if cvd {
            match palette.cvd.get(&base) {
                None => {
                    cvd_fallthrough = Some(format!("`{base}` has no CVD sibling"));
                    None
                }
                Some(sib) => {
                    let target = if wants_hc {
                        format!("{sib}-high-contrast")
                    } else {
                        sib.clone()
                    };
                    let found = pick(&target);
                    if found.is_none() {
                        cvd_fallthrough = Some(format!("`{target}` is not registered"));
                    }
                    found
                }
            }
        } else {
            None
        };
        if let Some(slug) = via_cvd {
            (slug, Overlay::Cvd)
        } else if let Some(slug) = wants_hc
            .then(|| pick(&format!("{base}-high-contrast")))
            .flatten()
        {
            (slug, hc_overlay)
        } else {
            (base.clone(), Overlay::None)
        }
    };

    Some(Resolution {
        theme: palette.theme(&slug)?,
        base,
        source,
        overlay,
        skipped,
        cvd_fallthrough,
    })
}

/// `$XDG_CONFIG_HOME/steelbore/theme.toml`, with `XDG_CONFIG_HOME` defaulting
/// to `~/.config`. `None` when neither it nor `HOME` is set.
fn user_file() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|v| !v.is_empty())
                .map(|h| PathBuf::from(h).join(".config"))
        })?;
    Some(base.join("steelbore").join("theme.toml"))
}

/// The system declaration path.
const SYSTEM_FILE: &str = "/etc/steelbore/theme.toml";

/// Gather [`Inputs`] from the process environment and the two declaration
/// files. Unusable files are returned so the caller can warn about them.
pub(crate) fn gather(flag: Option<&str>, accessible: bool) -> (Inputs, Vec<FileProblem>) {
    let mut problems = Vec::new();
    let mut read = |path: Option<PathBuf>| match path.map(|p| read_declaration(&p)) {
        Some(Ok(d)) => d,
        Some(Err(problem)) => {
            problems.push(problem);
            None
        }
        None => None,
    };
    let user = read(user_file());
    let system = read(Some(PathBuf::from(SYSTEM_FILE)));
    let inputs = Inputs {
        flag: flag.map(str::to_owned),
        user,
        env: std::env::var("SPACECRAFT_THEME").ok(),
        system,
        no_color: std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()),
        accessible,
    };
    (inputs, problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> Palette {
        Palette::embedded().expect("embedded steelbore.toml parses")
    }

    fn decl(active: Option<&str>, cvd: Option<bool>, hc: Option<bool>) -> Declaration {
        Declaration {
            active: active.map(str::to_owned),
            cvd,
            high_contrast: hc,
        }
    }

    fn run(inputs: &Inputs) -> Resolution {
        resolve(&palette(), inputs).expect("resolves")
    }

    #[test]
    fn nothing_declared_is_modern() {
        let r = run(&Inputs::default());
        assert_eq!(r.theme.slug, "steelbore");
        assert_eq!(r.source, Source::Default);
        assert_eq!(r.overlay, Overlay::None);
    }

    #[test]
    fn every_registered_slug_builds_a_theme() {
        let p = palette();
        assert!(p.registered.len() >= 23 + 38 + 20);
        for slug in &p.registered {
            assert!(p.theme(slug).is_some(), "{slug} does not build");
        }
    }

    #[test]
    fn stage_one_order_user_file_beats_env() {
        let r = run(&Inputs {
            user: Some(decl(Some("steelbore-blue"), None, None)),
            env: Some("steelbore-magnetar".into()),
            system: Some(decl(Some("tokyonight"), None, None)),
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "steelbore-blue");
        assert_eq!(r.source, Source::UserFile);

        let r = run(&Inputs {
            flag: Some("steelbore-green".into()),
            user: Some(decl(Some("steelbore-blue"), None, None)),
            ..Inputs::default()
        });
        assert_eq!(
            (r.theme.slug.as_str(), r.source),
            ("steelbore-green", Source::Flag)
        );

        let r = run(&Inputs {
            env: Some("steelbore-magnetar".into()),
            system: Some(decl(Some("tokyonight"), None, None)),
            ..Inputs::default()
        });
        assert_eq!(r.source, Source::Env);
    }

    #[test]
    fn unusable_slug_is_skipped_never_fatal() {
        let r = run(&Inputs {
            flag: Some("steelbore-bleu".into()),
            env: Some("true".into()),
            system: Some(decl(Some("tokyonight"), None, None)),
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "tokyonight");
        assert_eq!(r.source, Source::SystemFile);
        assert_eq!(r.skipped.len(), 2);
        assert_eq!(r.skipped[0].source, Source::Flag);
    }

    #[test]
    fn fidelity_only_at_source_one() {
        let r = run(&Inputs {
            flag: Some("solarized-dark".into()),
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "solarized-dark");
        let r = run(&Inputs {
            env: Some("solarized-dark".into()),
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "steelbore");
        let r = run(&Inputs {
            flag: Some("steelbore-classic".into()),
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "steelbore", "Classic is not registered");
    }

    #[test]
    fn accessible_picks_the_high_contrast_sibling() {
        let r = run(&Inputs {
            flag: Some("steelbore-blue".into()),
            accessible: true,
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "steelbore-blue-high-contrast");
        assert_eq!(r.base, "steelbore-blue");
        assert_eq!(r.overlay, Overlay::Accessible);
    }

    #[test]
    fn declaration_high_contrast_is_signal_five() {
        let r = run(&Inputs {
            system: Some(decl(None, None, Some(true))),
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "steelbore-high-contrast");
        assert_eq!(r.overlay, Overlay::HighContrast);
    }

    #[test]
    fn cvd_wins_for_colour_and_combines_with_contrast() {
        let r = run(&Inputs {
            user: Some(decl(None, Some(true), None)),
            ..Inputs::default()
        });
        assert_eq!(
            (r.theme.slug.as_str(), r.overlay),
            ("steelbore-cvd", Overlay::Cvd)
        );
        let r = run(&Inputs {
            user: Some(decl(None, Some(true), None)),
            accessible: true,
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "steelbore-cvd-high-contrast");
    }

    #[test]
    fn cvd_native_base_stays_itself() {
        let r = run(&Inputs {
            flag: Some("steelbore-umbra-cvd".into()),
            user: Some(decl(None, Some(true), None)),
            accessible: true,
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "steelbore-umbra-cvd-high-contrast");
        assert_eq!(r.overlay, Overlay::Cvd);
    }

    #[test]
    fn cvd_without_sibling_falls_through_and_says_why() {
        let r = run(&Inputs {
            flag: Some("steelbore-mono".into()),
            user: Some(decl(None, Some(true), None)),
            ..Inputs::default()
        });
        // mono pinned at source 1 outranks everything.
        assert_eq!(r.overlay, Overlay::Pinned);
        // Every conforming base has a CVD sibling, so use a fidelity base,
        // which only source 1 can reach.
        let r = run(&Inputs {
            flag: Some("solarized-light".into()),
            user: Some(decl(None, Some(true), None)),
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "solarized-light");
        assert!(r.cvd_fallthrough.is_some());
    }

    #[test]
    fn no_color_selects_mono_and_outranks_cvd() {
        let r = run(&Inputs {
            user: Some(decl(Some("steelbore-blue"), Some(true), None)),
            no_color: true,
            accessible: true,
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, MONO);
        assert_eq!(r.base, "steelbore-blue");
        assert_eq!(r.overlay, Overlay::NoColor);
    }

    #[test]
    fn pin_only_from_sources_one_to_three() {
        let r = run(&Inputs {
            env: Some("steelbore-cvd".into()),
            ..Inputs::default()
        });
        assert_eq!(
            (r.theme.slug.as_str(), r.overlay),
            ("steelbore-cvd", Overlay::Pinned)
        );
        let r = run(&Inputs {
            system: Some(decl(Some("steelbore-blue-high-contrast"), None, None)),
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "steelbore-blue");
        assert_eq!(r.overlay, Overlay::None);
        // A pin outranks NO_COLOR.
        let r = run(&Inputs {
            flag: Some("steelbore-high-contrast".into()),
            no_color: true,
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "steelbore-high-contrast");
    }

    #[test]
    fn declaration_keys_merge_from_the_highest_file() {
        let r = run(&Inputs {
            user: Some(decl(Some("steelbore-blue"), None, None)),
            system: Some(decl(Some("tokyonight"), Some(true), None)),
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "steelbore-blue-cvd");
        let r = run(&Inputs {
            user: Some(decl(None, Some(false), None)),
            system: Some(decl(None, Some(true), None)),
            ..Inputs::default()
        });
        assert_eq!(r.theme.slug, "steelbore");
    }

    #[test]
    fn declaration_parsing() {
        let d = parse_declaration(
            "[theme]\nactive = \"steelbore-blue\"\ncvd = true\nlight = \"steelbore-blue-light\"\n[meta]\nstandard = \"11.6\"\n",
        )
        .expect("valid");
        assert_eq!(d.active.as_deref(), Some("steelbore-blue"));
        assert_eq!(d.cvd, Some(true));
        assert!(parse_declaration("[theme]\nactive = \"x\"\ncolour = 1\n").is_err());
        assert!(parse_declaration("[theme]\ncvd = \"yes\"\n").is_err());
        assert!(parse_declaration("[other]\n").is_err());
        assert!(parse_declaration("not toml =").is_err());
        assert_eq!(
            parse_declaration("").expect("empty"),
            Declaration::default()
        );
    }
}
