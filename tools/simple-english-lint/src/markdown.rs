// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later
// Rust guideline compliant 2026-05-18
//! Extracts the prose a writer controls from a Markdown file.
//!
//! This is not a full `CommonMark` parser. It keeps paragraphs, list items, and
//! GitHub alerts, and drops what the rules do not govern: front matter, code
//! blocks, headings, tables, quotations, and HTML comments.

/// Stands in for text that counts as one word: code, a quotation, a URL.
///
/// A private-use character, so it cannot collide with real prose.
pub const OPAQUE: char = '\u{E000}';

/// Turns the checks off until [`DIRECTIVE_ON`], for deliberate bad examples.
const DIRECTIVE_OFF: &str = "<!-- simple-english: off -->";
const DIRECTIVE_ON: &str = "<!-- simple-english: on -->";

/// Extra indentation that turns text into a code block, from `CommonMark`.
const CODE_INDENT: usize = 4;

/// The kind of text in a block, which decides its sentence limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// An instruction: a numbered step, a warning, or a caution.
    Step,
    /// Everything else.
    Prose,
}

/// One paragraph or list item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub kind: Kind,
    /// One-based line on which the block starts.
    pub line: usize,
    /// Prose with inline markup removed. Line breaks are kept.
    pub text: String,
}

/// Splits a Markdown document into blocks of prose.
pub fn blocks(source: &str) -> Vec<Block> {
    let mut parser = Parser::default();
    let mut lines = source.lines().enumerate().peekable();
    if lines.peek().is_some_and(|(_, l)| l.trim_end() == "---") {
        let closed = source.lines().skip(1).any(|l| l.trim_end() == "---");
        if closed {
            lines.next();
            for (_, line) in lines.by_ref() {
                if line.trim_end() == "---" {
                    break;
                }
            }
        }
    }
    for (index, line) in lines {
        parser.line(index + 1, line);
    }
    parser.flush();
    parser.out
}

/// An open code fence.
struct Fence {
    mark: char,
    len: usize,
    /// Column where the content of the enclosing container starts.
    container: usize,
}

#[derive(Default)]
struct Parser {
    out: Vec<Block>,
    current: Option<Block>,
    fence: Option<Fence>,
    in_comment: bool,
    off: bool,
    /// Kind of the GitHub alert being read, if any.
    alert: Option<Kind>,
    /// Open list items, outermost first: content column and kind.
    items: Vec<(usize, Kind)>,
}

impl Parser {
    fn flush(&mut self) {
        if let Some(mut block) = self.current.take() {
            block.text = strip_inline(&block.text);
            if block.text.chars().any(is_word_char) {
                self.out.push(block);
            }
        }
    }

    fn line(&mut self, number: usize, raw: &str) {
        let trimmed = raw.trim();
        let indent = raw.len() - raw.trim_start().len();
        if let Some(fence) = &self.fence {
            let run = trimmed.chars().take_while(|&c| c == fence.mark).count();
            let only_marks = trimmed.chars().all(|c| c == fence.mark);
            if run >= fence.len && only_marks && indent < fence.container + CODE_INDENT {
                self.fence = None;
            }
            return;
        }
        if self.off {
            self.off = trimmed != DIRECTIVE_ON;
            return;
        }
        if self.in_comment {
            self.in_comment = !trimmed.contains("-->");
            return;
        }
        if trimmed.is_empty() {
            self.flush();
            self.alert = None;
            return;
        }
        let marker = list_marker(trimmed);
        if self.current.is_none() || marker.is_some() {
            // Leave the list items that this line is not part of.
            self.items.retain(|&(column, _)| column <= indent);
        }
        let (container, kind) = self.items.last().copied().unwrap_or((0, Kind::Prose));
        let deep = indent >= container + CODE_INDENT;
        if deep && self.current.is_none() {
            // Indented code. It cannot interrupt a paragraph.
            return;
        }
        if trimmed.starts_with("<!--") {
            self.flush();
            self.off = trimmed == DIRECTIVE_OFF;
            self.in_comment = !trimmed.contains("-->");
            return;
        }
        if let Some((mark, len)) = fence_start(trimmed).filter(|_| !deep) {
            self.flush();
            self.fence = Some(Fence {
                mark,
                len,
                container,
            });
            return;
        }
        if let Some(quoted) = trimmed.strip_prefix('>') {
            self.quote(number, quoted.trim());
            return;
        }
        if self.alert.take().is_some() {
            self.flush();
        }
        if trimmed.starts_with('|') || is_heading(trimmed) {
            self.flush();
            return;
        }
        if trimmed.len() >= 2 && trimmed.chars().all(|c| c == '=' || c == '-') {
            // A setext underline makes the open paragraph a heading.
            // Otherwise the line is a thematic break.
            self.current = None;
            return;
        }
        if let Some((width, kind)) = marker {
            self.flush();
            self.items.push((indent + width, kind));
            self.push(number, &trimmed[width..], kind);
            return;
        }
        self.push(number, trimmed, kind);
    }

    fn quote(&mut self, number: usize, text: &str) {
        if let Some(label) = text.strip_prefix("[!").and_then(|t| t.strip_suffix(']')) {
            self.flush();
            self.alert = Some(match label.to_ascii_uppercase().as_str() {
                "WARNING" | "CAUTION" | "IMPORTANT" => Kind::Step,
                _ => Kind::Prose,
            });
            return;
        }
        match self.alert {
            Some(_) if text.is_empty() => self.flush(),
            Some(kind) => self.push(number, text, kind),
            // A plain block quotation is somebody else's text.
            None => self.flush(),
        }
    }

    /// Adds a line to the open block, or opens one of the given kind.
    fn push(&mut self, line: usize, text: &str, kind: Kind) {
        if let Some(block) = &mut self.current {
            block.text.push('\n');
            block.text.push_str(text);
        } else {
            let text = text.to_owned();
            self.current = Some(Block { kind, line, text });
        }
    }
}

/// Whether `c` makes the token that contains it a word.
pub fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == OPAQUE
}

fn is_heading(line: &str) -> bool {
    let hashes = line.chars().take_while(|&c| c == '#').count();
    (1..=6).contains(&hashes)
        && line[hashes..]
            .chars()
            .next()
            .is_none_or(char::is_whitespace)
}

fn fence_start(line: &str) -> Option<(char, usize)> {
    let mark = line.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let len = line.chars().take_while(|&c| c == mark).count();
    // An info string cannot contain a backtick: that is an inline code span.
    let valid = len >= 3 && (mark == '~' || !line[len..].contains('`'));
    valid.then_some((mark, len))
}

/// Returns the width of a list marker with its spaces, and the item's kind.
fn list_marker(line: &str) -> Option<(usize, Kind)> {
    let (marker, kind) = if line.starts_with(['-', '*', '+']) {
        (1, Kind::Prose)
    } else {
        let digits = line.bytes().take_while(u8::is_ascii_digit).count();
        // CommonMark allows at most nine digits.
        if !(1..=9).contains(&digits) || !line[digits..].starts_with(['.', ')']) {
            return None;
        }
        (digits + 1, Kind::Step)
    };
    let rest = &line[marker..];
    let spaces = rest.len() - rest.trim_start_matches(' ').len();
    (spaces > 0).then_some((marker + spaces, kind))
}

/// Removes inline markup and replaces opaque text with [`OPAQUE`].
fn strip_inline(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let used = match c {
            '\\' => escape(rest, &mut out),
            '`' => code_span(rest, &mut out),
            '!' if rest.starts_with("![") => 1,
            '[' => link(rest, &mut out),
            '<' => angle(rest, &mut out),
            '"' | '\u{201C}' => quotation(rest, c, &mut out),
            '&' => entity(rest, &mut out),
            'h' if rest.starts_with("https://") || rest.starts_with("http://") => {
                url(rest, &mut out)
            }
            '*' => 1,
            '_' if !out.ends_with(char::is_alphanumeric)
                || !rest[1..].starts_with(char::is_alphanumeric) =>
            {
                1
            }
            _ => 0,
        };
        if used == 0 {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        } else {
            rest = &rest[used..];
        }
    }
    out
}

/// Writes one opaque word, and the line breaks that it covered.
fn push_opaque(covered: &str, out: &mut String) {
    out.push(OPAQUE);
    out.extend(covered.chars().filter(|&c| c == '\n'));
}

fn escape(rest: &str, out: &mut String) -> usize {
    match rest[1..].chars().next() {
        Some(c) if c.is_ascii_punctuation() => {
            out.push(c);
            2
        }
        _ => 0,
    }
}

fn code_span(rest: &str, out: &mut String) -> usize {
    let ticks = rest.len() - rest.trim_start_matches('`').len();
    let body = &rest[ticks..];
    let mut from = 0;
    while let Some(at) = body[from..].find('`') {
        let start = from + at;
        let run = body[start..].len() - body[start..].trim_start_matches('`').len();
        if run == ticks {
            push_opaque(&body[..start], out);
            return ticks + start + run;
        }
        from = start + run;
    }
    out.push_str(&rest[..ticks]);
    ticks
}

/// Keeps the label of a link and drops its target.
fn link(rest: &str, out: &mut String) -> usize {
    let Some(close) = matching(rest, '[', ']') else {
        return 0;
    };
    let after = &rest[close + 1..];
    let target = if after.starts_with('(') {
        matching(after, '(', ')').map(|i| i + 1)
    } else if after.starts_with('[') {
        matching(after, '[', ']').map(|i| i + 1)
    } else {
        None
    };
    let Some(target) = target else {
        return 0;
    };
    out.push_str(&strip_inline(&rest[1..close]));
    out.extend(after[..target].chars().filter(|&c| c == '\n'));
    close + 1 + target
}

/// Finds the byte index of the bracket that closes the one `text` starts with.
pub fn matching(text: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 0_usize;
    for (i, c) in text.char_indices() {
        if c == open {
            depth += 1;
        } else if c == close {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// Drops an HTML tag. An autolink becomes one opaque word.
fn angle(rest: &str, out: &mut String) -> usize {
    let tag = rest[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/' || c == '!');
    let Some(close) = rest.find('>').filter(|_| tag) else {
        return 0;
    };
    let body = &rest[1..close];
    if body.contains("://") || body.contains('@') {
        push_opaque("", out);
    } else {
        out.extend(body.chars().filter(|&c| c == '\n'));
    }
    close + 1
}

/// Replaces quoted text: the writer cannot change it, so it is one word.
fn quotation(rest: &str, open: char, out: &mut String) -> usize {
    let close = if open == '"' { '"' } else { '\u{201D}' };
    let body = &rest[open.len_utf8()..];
    let Some(end) = body.find(close) else {
        return 0;
    };
    push_opaque(&body[..end], out);
    // American style puts the final mark inside the quotation marks. A period
    // is enough here: it ends the sentence only before an uppercase letter.
    if body[..end].ends_with(['.', '?', '!']) {
        out.push('.');
    }
    open.len_utf8() + end + close.len_utf8()
}

/// Decodes a character reference. An unknown name becomes a space.
fn entity(rest: &str, out: &mut String) -> usize {
    let name = &rest[1..];
    let end = name
        .find(|c: char| !c.is_ascii_alphanumeric() && c != '#')
        .unwrap_or(0);
    if end == 0 || !name[end..].starts_with(';') {
        return 0;
    }
    let name = &name[..end];
    let code = match name.strip_prefix('#') {
        Some(n) => match n.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok(),
            None => n.parse().ok(),
        }
        .and_then(char::from_u32),
        None => match name {
            "apos" => Some('\''),
            "rsquo" => Some('\u{2019}'),
            "semi" => Some(';'),
            "amp" => Some('&'),
            "mdash" => Some('\u{2014}'),
            _ => None,
        },
    };
    // A decoded line break would shift every line number after it.
    out.push(code.filter(|c| !c.is_control()).unwrap_or(' '));
    end + 2
}

fn url(rest: &str, out: &mut String) -> usize {
    let end = rest
        .find(|c: char| c.is_whitespace() || matches!(c, ')' | '>' | ']'))
        .unwrap_or(rest.len());
    let body = rest[..end].trim_end_matches(['.', ',', ':', ';']);
    push_opaque("", out);
    body.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(source: &str) -> Vec<String> {
        blocks(source).into_iter().map(|b| b.text).collect()
    }

    #[test]
    fn drops_what_the_rules_do_not_govern() {
        let source = "---\nname: x\n---\n# Heading\n\n| a | b |\n|---|---|\n\n\
                      ```sh\nrun; this\n```\n\n> A quotation.\n\n<!-- a\ncomment -->\n\
                      Title\n=====\n\n    indented; code\n\nKeep this.\n";
        assert_eq!(texts(source), ["Keep this."]);
    }

    #[test]
    fn numbered_items_are_steps_and_bullets_are_prose() {
        let found = blocks("1. Do this.\n2. Do that\n   now.\n\n- A fact.\n");
        let kinds: Vec<_> = found.iter().map(|b| (b.kind, b.line)).collect();
        assert_eq!(kinds, [(Kind::Step, 1), (Kind::Step, 2), (Kind::Prose, 5)]);
        assert_eq!(found[1].text, "Do that\nnow.");
    }

    #[test]
    fn fenced_code_inside_a_list_is_dropped() {
        assert_eq!(
            texts("1. Run it:\n   ```sh\n   a; b\n   ```\n   Then stop.\n").len(),
            2
        );
    }

    #[test]
    fn alerts_are_checked_and_warnings_are_steps() {
        let found = blocks("> [!WARNING]\n> Do not stop.\n\n> [!NOTE]\n> A fact.\n");
        assert_eq!(found[0].kind, Kind::Step);
        assert_eq!(found[1].kind, Kind::Prose);
    }

    #[test]
    fn directive_turns_checks_off_and_on() {
        let source = "One.\n\n<!-- simple-english: off -->\nTwo.\n\n\
                      <!-- simple-english: on -->\nThree.\n";
        assert_eq!(texts(source), ["One.", "Three."]);
    }

    #[test]
    fn inline_markup_is_removed() {
        assert_eq!(
            strip_inline("**Use** [the *tool*](https://x.y/z) now"),
            "Use the tool now"
        );
        assert_eq!(strip_inline("a `b; c` d"), format!("a {OPAQUE} d"));
        assert_eq!(
            strip_inline("say \"stop; now.\" Go"),
            format!("say {OPAQUE}. Go")
        );
        assert_eq!(strip_inline("see https://a.b/c."), format!("see {OPAQUE}."));
        assert_eq!(strip_inline("snake_case _word_"), "snake_case word");
        assert_eq!(strip_inline("a&nbsp;b"), "a b");
    }

    #[test]
    fn a_step_keeps_its_kind_until_the_item_ends() {
        let source = "1. Open it.\n\n   Then this.\n   ```sh\n   a; b\n   ```\n   And this.\n\
                      \n   - A fact.\n\n   Still a step.\n\nA paragraph.\n";
        let kinds: Vec<_> = blocks(source).iter().map(|b| b.kind).collect();
        let (step, prose) = (Kind::Step, Kind::Prose);
        assert_eq!(kinds, [step, step, step, prose, step, prose]);
    }

    #[test]
    fn indented_code_needs_no_blank_line_before_it() {
        assert_eq!(texts("    a; b\n\nKeep.\n"), ["Keep."]);
        assert_eq!(texts("# H\n    a; b\nKeep.\n"), ["Keep."]);
        assert_eq!(texts("Keep\n    this.\n"), ["Keep\nthis."]);
    }

    #[test]
    fn a_fence_in_indented_code_opens_nothing() {
        assert_eq!(texts("    ```text\n    x\n\nKeep.\n"), ["Keep."]);
    }

    #[test]
    fn a_blank_line_ends_an_alert() {
        assert_eq!(
            texts("> [!WARNING]\n> Stop.\n>\n> Go.\n\n> Quoted.\n"),
            ["Stop.", "Go."]
        );
    }

    #[test]
    fn references_are_decoded() {
        assert_eq!(
            strip_inline("Don&apos;t&#59; a&#x2014;b &bogus; &"),
            "Don't; a\u{2014}b   &"
        );
    }

    #[test]
    fn unbalanced_markup_is_kept_and_never_panics() {
        for text in [
            "`", "``a`", "[a", "[a](b", "\"a", "<", "&", "\\", "(", "é_", "![", "a ] [",
        ] {
            blocks(text);
        }
        assert_eq!(strip_inline("[ ] open"), "[ ] open");
    }
}
