// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later
// Rust guideline compliant 2026-05-18
//! Splits a block into sentences and counts their words.

use crate::markdown::{OPAQUE, is_word_char, matching};

/// A word and the line, relative to the block, on which it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    /// Lowercase, without the punctuation around it.
    pub text: String,
    pub line: usize,
}

/// One sentence of a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sentence {
    pub words: Vec<Word>,
    /// Length by the counting rules, which can be less than `words.len()`.
    pub count: usize,
    /// Lines, relative to the block, that carry a semicolon.
    pub semicolons: Vec<usize>,
    /// Whether the sentence was lifted out of parentheses.
    pub parenthetical: bool,
}

/// Abbreviations whose period does not end a sentence.
const ABBREVIATIONS: &[&str] = &[
    "e.g", "i.e", "vs", "no", "fig", "dr", "mr", "ms", "mrs", "st", "cf", "approx", "u.s",
];

/// Units that count as one word together with the number before them.
///
/// "a" for ampere is left out: "16 a minimum" is far more common.
const UNITS: &[&str] = &[
    "%", "b", "kb", "mb", "gb", "tb", "kib", "mib", "gib", "tib", "bytes", "ns", "ms", "s", "h",
    "min", "sec", "second", "seconds", "minute", "hour", "day", "minutes", "hours", "days", "px",
    "mm", "cm", "m", "km", "g", "kg", "°c", "hz", "khz", "mhz", "ghz", "v", "ma", "w", "a.m",
    "p.m",
];

/// Splits a block into sentences.
///
/// A parenthesized group adds one word to the sentence around it. The group
/// is also returned separately, so its own length is checked.
pub fn sentences(text: &str) -> Vec<Sentence> {
    let mut lifted = Vec::new();
    let flat = lift_parentheses(text, 0, &mut lifted);
    let mut out = split(&flat, 0, false);
    for (line, inner) in lifted {
        out.extend(split(&inner, line, true));
    }
    out
}

/// Replaces each parenthesized group with one opaque word.
fn lift_parentheses(text: &str, base: usize, lifted: &mut Vec<(usize, String)>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('(') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        let Some(close) = matching(rest, '(', ')') else {
            break;
        };
        let line = base + out.matches('\n').count();
        let inner = lift_parentheses(&rest[1..close], line, lifted);
        out.push(OPAQUE);
        out.extend(inner.chars().filter(|&c| c == '\n'));
        lifted.push((line, inner));
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

fn split(text: &str, base: usize, parenthetical: bool) -> Vec<Sentence> {
    let mut out = Vec::new();
    let mut open = Open::default();
    // An em dash divides words even without spaces around it.
    let spaced = text.replace('\u{2014}', " \u{2014} ");
    for (offset, line) in spaced.split('\n').enumerate() {
        for token in line.split_whitespace() {
            if open.ended && (open.certain || starts_sentence(token)) {
                out.extend(open.finish(parenthetical));
            }
            open.token(token, base + offset);
        }
    }
    out.extend(open.finish(parenthetical));
    out
}

#[derive(Default)]
struct Open {
    words: Vec<Word>,
    count: usize,
    semicolons: Vec<usize>,
    after_number: bool,
    /// The last token can end the sentence.
    ended: bool,
    /// The last token ends the sentence whatever follows: it has "?" or "!".
    certain: bool,
}

impl Open {
    fn token(&mut self, token: &str, line: usize) {
        // A semicolon inside a word, as in "TL;DR", does not join two clauses.
        if token
            .trim_end_matches(['"', '\'', ')', ']', '\u{2019}', '\u{201D}'])
            .ends_with(';')
        {
            self.semicolons.push(line);
        }
        let core = token.trim_matches(|c: char| !is_word_char(c) && !matches!(c, '%' | '°'));
        let lower = core.to_lowercase().replace('\u{2019}', "'");
        let tail = token.trim_end_matches(['"', '\'', ')', ']', '\u{2019}', '\u{201D}']);
        self.certain = tail.ends_with(['?', '!']);
        self.ended =
            self.certain || (tail.ends_with('.') && !ABBREVIATIONS.contains(&lower.as_str()));
        if core.is_empty() {
            return;
        }
        let unit = self.after_number && UNITS.contains(&lower.as_str());
        if !unit && (core.contains(is_word_char) || core == "%") {
            self.count += 1;
        }
        self.after_number = core.starts_with(|c: char| c.is_ascii_digit())
            && core
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '.' | ','));
        self.words.push(Word { text: lower, line });
    }

    fn finish(&mut self, parenthetical: bool) -> Option<Sentence> {
        let open = std::mem::take(self);
        (!open.words.is_empty() || !open.semicolons.is_empty()).then_some(Sentence {
            words: open.words,
            count: open.count,
            semicolons: open.semicolons,
            parenthetical,
        })
    }
}

/// Whether a token can be the first one of a sentence.
fn starts_sentence(token: &str) -> bool {
    token
        .chars()
        .find(|&c| is_word_char(c))
        .is_some_and(|c| c.is_uppercase() || c.is_numeric() || c == OPAQUE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(text: &str) -> Vec<usize> {
        sentences(text).iter().map(|s| s.count).collect()
    }

    #[test]
    fn splits_on_sentence_ends_only() {
        assert_eq!(counts("Stop the job. Then start it."), [3, 3]);
        assert_eq!(
            counts("Use a flag, e.g. Quiet, and version 1.2.3 of it."),
            [10]
        );
        assert_eq!(counts("Is it done? Yes!"), [3, 1]);
        assert_eq!(counts("Go! eBPF works."), [1, 2]);
        assert_eq!(counts("Wait 10 min."), [2]);
    }

    #[test]
    fn parentheses_count_once_and_again_alone() {
        assert_eq!(counts("Open the file (the one you made)."), [4, 4]);
        assert_eq!(counts("Delete the file(s) now."), [4, 1]);
    }

    #[test]
    fn compounds_and_measures_count_once() {
        assert_eq!(counts("Wait 10 ms for the read-only file."), [6]);
        assert_eq!(counts("One\u{2014}two \u{2014} three - four."), [4]);
        assert_eq!(counts("Use 20 % of it."), [4]);
        assert_eq!(counts("Do steps 3 to 6 a minimum of two times."), [10]);
        assert_eq!(counts("Start at 10 a.m. each day."), [5]);
    }

    #[test]
    fn words_keep_their_line() {
        let found = sentences("One two\nthree; (four\nfive) six.");
        assert_eq!(found[0].semicolons, [1]);
        assert_eq!(found[0].words.last().map(|w| w.line), Some(2));
        assert_eq!(found[1].words[1].line, 2);
        assert_eq!(
            sentences("Write the TL;DR last.")[0].semicolons,
            [0_usize; 0]
        );
    }
}
