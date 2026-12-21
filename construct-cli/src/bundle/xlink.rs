// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Cross-skill links in an uploaded bundle.
//!
//! In the catalogue, skills sit side by side, so one links to another with a
//! relative path: `../spacecraft-steelbore-standard/SKILL.md`. A web upload
//! carries one skill alone, where that path points at nothing. For every
//! archive target, such a link is rewritten so the installed skill stays the
//! first choice and the source on GitHub is the fallback:
//!
//! ```text
//! [The Steelbore Standard](../spacecraft-steelbore-standard/SKILL.md)
//! → The Steelbore Standard (the `spacecraft-steelbore-standard` skill; use
//!   it if installed, otherwise read [its source](https://github.com/…/SKILL.md))
//! ```
//!
//! When the link text already is the skill's name, the parenthesis drops
//! the `the … skill;` part. The link points at `main`, not at the
//! release commit: a fetch may return newer text than the upload, which the
//! maintainer accepted. Only inline links outside fenced code change. Any
//! other relative link, and every external one, is left as written. The
//! single-file target keeps its own plain-text rewrite (`single.rs`), and
//! `construct skill vendor` keeps the relative links, because it writes
//! sibling skills next to each other.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::single::{self, Fence};
use super::{Member, Members, SKILL_MD};
use crate::sources::skillmd;

/// Where a sibling skill's source lives.
pub(crate) const SOURCE_BASE: &str = "https://github.com/Spacecraft-Software/Construct";

/// The catalogue skill `rel` names, resolved against `base` (the linking
/// file's directory inside the skill), when it climbs exactly one level out
/// of the skill root: `../<skill>`, `../<skill>/`, or `../<skill>/SKILL.md`
/// (from `references/`, one more `../`). The second value is true when the
/// link names the skill's `SKILL.md` rather than its directory.
pub(crate) fn sibling<'p>(
    base: &str,
    rel: &'p str,
    siblings: &BTreeSet<String>,
) -> Option<(&'p str, bool)> {
    let mut depth = base.split('/').filter(|s| !s.is_empty()).count();
    let mut ups = 0usize;
    let mut parts: Vec<&str> = Vec::new();
    for seg in rel.split('/') {
        match seg {
            "" | "." => {}
            ".." if parts.pop().is_some() => {}
            ".." if depth > 0 => depth -= 1,
            ".." => ups += 1,
            s => parts.push(s),
        }
    }
    match (ups, parts.as_slice()) {
        (1, [name]) if siblings.contains(*name) => Some((name, false)),
        (1, [name, SKILL_MD]) if siblings.contains(*name) => Some((name, true)),
        _ => None,
    }
}

/// The GitHub URL for a sibling skill, keeping a `#fragment` on a `SKILL.md`
/// link.
fn source_url(name: &str, file: bool, frag: Option<&str>) -> String {
    if file {
        let frag = frag.map_or_else(String::new, |f| format!("#{f}"));
        format!("{SOURCE_BASE}/blob/main/{name}/{SKILL_MD}{frag}")
    } else {
        format!("{SOURCE_BASE}/tree/main/{name}")
    }
}

/// Rewrite the sibling links of one skill's markdown members and of its
/// `SKILL.md` source text (body only; the frontmatter is left untouched).
/// Returns the new text, the new members, and how many links changed.
pub(crate) fn rewrite_skill(
    skill: &str,
    text: &str,
    members: &Members,
    siblings: &BTreeSet<String>,
) -> (String, Members, usize) {
    let mut count = 0;
    let text = rewrite_skill_md(skill, text, siblings, &mut count);
    let mut out = members.clone();
    for (path, member) in members {
        if path == SKILL_MD || !is_markdown(path) {
            continue;
        }
        let Ok(body) = std::str::from_utf8(&member.bytes) else {
            continue;
        };
        let new = rewrite(skill, body, single::parent(path), siblings, &mut count);
        if new != body {
            out.insert(
                path.clone(),
                Member {
                    bytes: new.into_bytes(),
                    mode: member.mode,
                },
            );
        }
    }
    (text, out, count)
}

/// A markdown member, by its extension (any case).
fn is_markdown(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
}

fn rewrite_skill_md(
    skill: &str,
    text: &str,
    siblings: &BTreeSet<String>,
    count: &mut usize,
) -> String {
    // The shared splitter accepts LF and CRLF frontmatter alike; the body it
    // returns is a suffix of `text`, so everything before it is kept as is.
    match skillmd::split(text) {
        Some((_, body)) => {
            let at = text.len() - body.len();
            let mut out = text[..at].to_owned();
            out.push_str(&rewrite(skill, body, "", siblings, count));
            out
        }
        None => rewrite(skill, text, "", siblings, count),
    }
}

/// A line with its leading blockquote markers (`>`) removed, so that a fence
/// inside a blockquote is seen as a fence. Used only for fence detection.
fn fence_text(line: &str) -> &str {
    let mut s = line.trim_start_matches(' ');
    while let Some(rest) = s.strip_prefix('>') {
        s = rest.strip_prefix(' ').unwrap_or(rest);
    }
    s
}

/// Rewrite every inline sibling link outside fenced code in `text`, a file
/// whose directory inside the skill is `base`.
pub(crate) fn rewrite(
    skill: &str,
    text: &str,
    base: &str,
    siblings: &BTreeSet<String>,
    count: &mut usize,
) -> String {
    let mut out = String::with_capacity(text.len() + 64);
    let mut fence: Option<Fence> = None;
    for line in text.split_inclusive('\n') {
        let stripped = line.trim_end_matches(['\n', '\r']);
        if let Some(f) = fence {
            if f.closed_by(fence_text(stripped)) {
                fence = None;
            }
            out.push_str(line);
            continue;
        }
        if let Some(f) = Fence::open(fence_text(stripped)) {
            fence = Some(f);
            out.push_str(line);
            continue;
        }
        out.push_str(&rewrite_line(skill, line, base, siblings, count));
    }
    out
}

fn rewrite_line(
    skill: &str,
    line: &str,
    base: &str,
    siblings: &BTreeSet<String>,
    count: &mut usize,
) -> String {
    let spans = single::code_spans(line);
    let b = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut plain = 0;
    let mut i = 0;
    while i < b.len() {
        if let Some(e) = single::span_end(&spans, i) {
            i = e;
            continue;
        }
        match b[i] {
            b'\\' if b.get(i + 1) != Some(&b'`') => i += 2,
            b'!' if b.get(i + 1) == Some(&b'[') => i += 2,
            b'[' => {
                let Some(l) = single::parse_inline(line, i, &spans) else {
                    i += 1;
                    continue;
                };
                let label = &line[l.text.0..l.text.1];
                let inner = &line[l.inner.0..l.inner.1];
                let url = inner.split_whitespace().next().unwrap_or("");
                let url = url
                    .strip_prefix('<')
                    .and_then(|u| u.strip_suffix('>'))
                    .unwrap_or(url);
                let (path, frag) = url
                    .split_once('#')
                    .map_or((url, None), |(p, f)| (p, Some(f)));
                let hit = (!path.is_empty() && !path.starts_with('/') && !single::is_external(url))
                    .then(|| sibling(base, path, siblings))
                    .flatten()
                    .filter(|(name, _)| *name != skill);
                if let Some((name, file)) = hit {
                    out.push_str(&line[plain..i]);
                    let src = source_url(name, file, frag);
                    let shown = label.trim().trim_matches('`');
                    if shown == name {
                        let _ = write!(
                            out,
                            "{label} (use it if installed, otherwise read [its source]({src}))"
                        );
                    } else {
                        let _ = write!(
                            out,
                            "{label} (the `{name}` skill; use it if installed, otherwise read [its source]({src}))"
                        );
                    }
                    *count += 1;
                    plain = l.end;
                }
                i = l.end;
            }
            _ => i += 1,
        }
    }
    out.push_str(&line[plain.min(line.len())..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sib(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|s| (*s).to_owned()).collect()
    }

    fn run(text: &str, base: &str) -> (String, usize) {
        let mut n = 0;
        let s = sib(&["me", "std", "pal"]);
        (rewrite("me", text, base, &s, &mut n), n)
    }

    #[test]
    fn named_link_gets_fallback() {
        let (out, n) = run("rules from [The Standard](../std/SKILL.md) apply.\n", "");
        assert_eq!(n, 1);
        assert_eq!(
            out,
            "rules from The Standard (the `std` skill; use it if installed, otherwise read \
             [its source](https://github.com/Spacecraft-Software/Construct/blob/main/std/SKILL.md)) apply.\n"
        );
    }

    #[test]
    fn link_text_equal_to_name() {
        let (out, _) = run("beneath [`std`](../std/SKILL.md).\n", "");
        assert!(out.starts_with("beneath `std` (use it if installed, otherwise read [its source]"));
    }

    #[test]
    fn directory_link_and_reference_depth() {
        let (out, n) = run("see [palette](../../pal/) here\n", "references");
        assert_eq!(n, 1);
        assert!(out.contains("(https://github.com/Spacecraft-Software/Construct/tree/main/pal)"));
    }

    #[test]
    fn fragment_kept_on_file_link() {
        let (out, _) = run("[x](../std/SKILL.md#s11)\n", "");
        assert!(out.contains("/blob/main/std/SKILL.md#s11)"));
    }

    #[test]
    fn untouched_cases() {
        let text = "```\n[a](../std/SKILL.md)\n```\n`[b](../std/SKILL.md)` \
                    [c](../libs/ux) [d](references/x.md) [e](https://x.org) \
                    [f](../SKILL.md) [g](../me/SKILL.md) ![i](../std/SKILL.md)\n";
        let (out, n) = run(text, "references");
        assert_eq!(n, 0);
        assert_eq!(out, text);
    }

    #[test]
    fn skill_md_frontmatter_untouched() {
        let s = sib(&["me", "std"]);
        let mut n = 0;
        let text =
            "---\nname: me\ndescription: see [s](../std/SKILL.md)\n---\n[s](../std/SKILL.md)\n";
        let out = rewrite_skill_md("me", text, &s, &mut n);
        assert_eq!(n, 1);
        assert!(out.starts_with("---\nname: me\ndescription: see [s](../std/SKILL.md)\n---\n"));
    }

    #[test]
    fn crlf_frontmatter_untouched() {
        let s = sib(&["me", "std"]);
        let mut n = 0;
        let fm = "---\r\nname: me\r\ndescription: see [s](../std/SKILL.md)\r\n---\r\n";
        let text = format!("{fm}[s](../std/SKILL.md)\r\n");
        let out = rewrite_skill_md("me", &text, &s, &mut n);
        assert_eq!(n, 1);
        assert!(out.starts_with(fm));
    }

    #[test]
    fn blockquoted_fence_untouched_prose_rewritten() {
        let fenced = "> ~~~\n> [x](../std/SKILL.md)\n> ~~~\n";
        assert_eq!(run(fenced, ""), (fenced.to_owned(), 0));
        let (out, n) = run("> see [x](../std/SKILL.md)\n", "");
        assert_eq!(n, 1);
        assert!(out.contains("the `std` skill"));
    }
}
