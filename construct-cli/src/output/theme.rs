// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The active Steelbore theme: the eleven §11.1 role tokens of whichever
//! family member Standard §11.6 resolved for this invocation.
//!
//! Colors are referenced through named role tokens, never inline hex, so the
//! whole set swaps at once (§11.6.2: atomic and whole-surface). The values
//! come from construct's own copy of the palette skill's `steelbore.toml`
//! (`assets/steelbore.toml`, drift-tested against the catalogue's), parsed
//! by [`crate::output::theme_resolve`]. Until a theme is installed — early
//! errors, before the context exists — the built-in Steelbore Modern set is
//! used, which is what §11.6.3 resolves to when nothing is declared.

use std::sync::OnceLock;

use owo_colors::{AnsiColors, OwoColorize as _};

/// One role value: an sRGB color, or a `steelbore-mono` 4-bit ANSI slot.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum Paint {
    /// A 24-bit color.
    Rgb(u8, u8, u8),
    /// A 4-bit ANSI slot (`steelbore-mono`): hue is deferred to the terminal.
    Ansi(AnsiSlot),
    /// The terminal's default foreground/background.
    Default,
    /// Reverse video (`steelbore-mono`'s `focus`).
    Reverse,
}

/// The ANSI slots `steelbore-mono` uses.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum AnsiSlot {
    Red,
    Green,
    Yellow,
    Blue,
    BrightWhite,
}

impl Paint {
    /// Parse a `steelbore.toml` role value: `#RRGGBB` or a mono keyword.
    pub(crate) fn parse(value: &str) -> Option<Self> {
        if let Some(hex) = value.strip_prefix('#') {
            if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
            return Some(Self::Rgb(byte(0)?, byte(2)?, byte(4)?));
        }
        Some(match value {
            "default" => Self::Default,
            "reverse-video" => Self::Reverse,
            "red" => Self::Ansi(AnsiSlot::Red),
            "green" => Self::Ansi(AnsiSlot::Green),
            "yellow" => Self::Ansi(AnsiSlot::Yellow),
            "blue" => Self::Ansi(AnsiSlot::Blue),
            "bright-white" => Self::Ansi(AnsiSlot::BrightWhite),
            _ => return None,
        })
    }

    /// `text` wrapped in this role's ANSI escape.
    pub(crate) fn paint(self, text: &str) -> String {
        match self {
            Self::Rgb(r, g, b) => text.truecolor(r, g, b).to_string(),
            Self::Ansi(slot) => text.color(slot.owo()).to_string(),
            Self::Default => text.to_owned(),
            Self::Reverse => text.reversed().to_string(),
        }
    }

    /// As [`Self::paint`], bold (the diagnostic tags).
    pub(crate) fn paint_bold(self, text: &str) -> String {
        match self {
            Self::Rgb(r, g, b) => text.truecolor(r, g, b).bold().to_string(),
            Self::Ansi(slot) => text.color(slot.owo()).bold().to_string(),
            Self::Default => text.bold().to_string(),
            Self::Reverse => text.reversed().bold().to_string(),
        }
    }

    /// The `ratatui` color for the explore TUI.
    pub(crate) fn tui(self) -> ratatui::style::Color {
        use ratatui::style::Color;
        match self {
            Self::Rgb(r, g, b) => Color::Rgb(r, g, b),
            Self::Ansi(AnsiSlot::Red) => Color::Red,
            Self::Ansi(AnsiSlot::Green) => Color::Green,
            Self::Ansi(AnsiSlot::Yellow) => Color::Yellow,
            Self::Ansi(AnsiSlot::Blue) => Color::Blue,
            Self::Ansi(AnsiSlot::BrightWhite) => Color::White,
            Self::Default | Self::Reverse => Color::Reset,
        }
    }
}

impl AnsiSlot {
    fn owo(self) -> AnsiColors {
        match self {
            Self::Red => AnsiColors::Red,
            Self::Green => AnsiColors::Green,
            Self::Yellow => AnsiColors::Yellow,
            Self::Blue => AnsiColors::Blue,
            Self::BrightWhite => AnsiColors::BrightWhite,
        }
    }
}

/// The eleven §11.1 role tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Theme {
    /// The resolved slug (`steelbore`, `steelbore-high-contrast`, …).
    pub(crate) slug: String,
    pub(crate) background: Paint,
    pub(crate) surface: Paint,
    pub(crate) surface_alt: Paint,
    pub(crate) foreground: Paint,
    pub(crate) accent: Paint,
    pub(crate) structure: Paint,
    pub(crate) success: Paint,
    pub(crate) error: Paint,
    pub(crate) warning: Paint,
    pub(crate) focus: Paint,
    pub(crate) border: Paint,
}

/// The §11.1 role names, in `steelbore.toml` spelling.
pub(crate) const ROLES: [&str; 11] = [
    "background",
    "surface",
    "surface-alt",
    "foreground",
    "accent",
    "structure",
    "success",
    "error",
    "warning",
    "focus",
    "border",
];

impl Theme {
    /// Build from `steelbore.toml` role values, keyed by [`ROLES`] names.
    /// `steelbore-mono` defines no surfaces; they fall back to the terminal
    /// default. Any other missing or malformed role makes the theme unusable.
    pub(crate) fn from_roles(slug: &str, get: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let role = |name: &str| get(name).as_deref().and_then(Paint::parse);
        let surface = |name: &str| match role(name) {
            Some(p) => Some(p),
            None if get(name).is_none() && slug == super::theme_resolve::MONO => {
                Some(Paint::Default)
            }
            None => None,
        };
        Some(Self {
            slug: slug.to_owned(),
            background: role("background")?,
            surface: surface("surface")?,
            surface_alt: surface("surface-alt")?,
            foreground: role("foreground")?,
            accent: role("accent")?,
            structure: role("structure")?,
            success: role("success")?,
            error: role("error")?,
            warning: role("warning")?,
            focus: role("focus")?,
            border: role("border")?,
        })
    }

    /// Steelbore Modern, built in: the theme before resolution has run.
    fn modern() -> Self {
        Self {
            slug: String::from("steelbore"),
            background: Paint::Rgb(0x00, 0x00, 0x27),
            surface: Paint::Rgb(0x0E, 0x2A, 0x47),
            surface_alt: Paint::Rgb(0x0B, 0x1A, 0x12),
            foreground: Paint::Rgb(0xD9, 0xDE, 0xE5),
            accent: Paint::Rgb(0xFF, 0x5E, 0x00),
            structure: Paint::Rgb(0x8A, 0x6C, 0xFF),
            success: Paint::Rgb(0xB4, 0xFF, 0x00),
            error: Paint::Rgb(0xFF, 0x3B, 0x3B),
            warning: Paint::Rgb(0xE4, 0x45, 0xFF),
            focus: Paint::Rgb(0xB4, 0xFF, 0x00),
            border: Paint::Rgb(0x8A, 0x6C, 0xFF),
        }
    }
}

static ACTIVE: OnceLock<Theme> = OnceLock::new();
static MODERN: OnceLock<Theme> = OnceLock::new();

/// Install the resolved theme. Resolved once at startup and held (§11.6.2);
/// a second call is ignored.
pub(crate) fn install(theme: Theme) {
    let _ = ACTIVE.set(theme);
}

/// The active theme: the installed one, else built-in Steelbore Modern.
pub(crate) fn active() -> &'static Theme {
    ACTIVE
        .get()
        .unwrap_or_else(|| MODERN.get_or_init(Theme::modern))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_and_mono_keywords() {
        assert_eq!(Paint::parse("#FF5E00"), Some(Paint::Rgb(0xFF, 0x5E, 0x00)));
        assert_eq!(Paint::parse("#ff5e00"), Some(Paint::Rgb(0xFF, 0x5E, 0x00)));
        assert_eq!(Paint::parse("blue"), Some(Paint::Ansi(AnsiSlot::Blue)));
        assert_eq!(Paint::parse("reverse-video"), Some(Paint::Reverse));
        assert_eq!(Paint::parse("#FF5E0"), None);
        assert_eq!(Paint::parse("#GG5E00"), None);
        assert_eq!(Paint::parse("orange"), None);
    }

    #[test]
    fn default_is_modern() {
        assert_eq!(active().slug, "steelbore");
    }
}
