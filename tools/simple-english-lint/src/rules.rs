// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later
// Rust guideline compliant 2026-05-18
//! The checks.
//!
//! A check is an error only when a script can decide it. Checks that need
//! grammar are warnings, because word patterns alone give false positives.

use crate::markdown::{Block, Kind};
use crate::sentence::{Sentence, Word, sentences};
use crate::terms::Term;

/// ASD-STE100 rule 5.1: the word limit for an instruction.
const STEP_WORDS: usize = 20;
/// ASD-STE100 rule 6.3: the word limit for descriptive text.
const PROSE_WORDS: usize = 25;
/// ASD-STE100 rule 6.6: the sentence limit for a paragraph.
const PARAGRAPH_SENTENCES: usize = 6;

/// How sure the tool is of a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

/// One problem in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub line: usize,
    pub severity: Severity,
    pub rule: &'static str,
    pub message: String,
}

/// Runs every check on the blocks of one file.
///
/// `all_steps` applies the shorter instruction limit to every block.
pub fn check(blocks: &[Block], terms: &[Term], all_steps: bool) -> Vec<Finding> {
    let mut out = Vec::new();
    for block in blocks {
        let found = sentences(&block.text);
        let limit = if all_steps || block.kind == Kind::Step {
            STEP_WORDS
        } else {
            PROSE_WORDS
        };
        let total = found.iter().filter(|s| !s.parenthetical).count();
        if total > PARAGRAPH_SENTENCES {
            out.push(Finding {
                line: block.line,
                severity: Severity::Error,
                rule: "paragraph-length",
                message: format!("{total} sentences, the limit is {PARAGRAPH_SENTENCES}"),
            });
        }
        for sentence in &found {
            check_sentence(sentence, limit, block.line, terms, &mut out);
        }
    }
    out.sort_by_key(|f| f.line);
    out
}

fn check_sentence(
    sentence: &Sentence,
    limit: usize,
    base: usize,
    terms: &[Term],
    out: &mut Vec<Finding>,
) {
    let mut add = |line: usize, severity, rule, message| {
        out.push(Finding {
            line: base + line,
            severity,
            rule,
            message,
        });
    };
    let words = &sentence.words;
    if sentence.count > limit {
        let line = words.first().map_or(0, |w| w.line);
        let message = format!("{} words, the limit is {limit}", sentence.count);
        add(line, Severity::Error, "sentence-length", message);
    }
    for &line in &sentence.semicolons {
        let message = "write two sentences, not a semicolon".to_owned();
        add(line, Severity::Error, "semicolon", message);
    }
    for (i, word) in words.iter().enumerate() {
        if is_contraction(&word.text) {
            let message = format!("write \"{}\" in full", word.text);
            add(word.line, Severity::Error, "contraction", message);
        }
        if let Some(full) = latin(&word.text) {
            let message = format!("write \"{full}\", not \"{}.\"", word.text);
            add(word.line, Severity::Warning, "latin", message);
        }
        if let Some((rule, message)) = verb_form(&words[i..]) {
            add(word.line, Severity::Warning, rule, message);
        }
        for term in terms {
            for phrase in &term.avoid {
                if starts_with(&words[i..], phrase) {
                    let message = format!("use \"{}\", not \"{}\"", term.name, phrase.join(" "));
                    add(word.line, Severity::Error, "term", message);
                }
            }
        }
    }
}

fn starts_with(words: &[Word], phrase: &[String]) -> bool {
    words.len() >= phrase.len() && words.iter().zip(phrase).all(|(w, p)| w.text == *p)
}

fn is_contraction(word: &str) -> bool {
    // Other words that end in "'s" are possessives.
    const IS: &[&str] = &[
        "it's", "that's", "there's", "here's", "where's", "what's", "how's", "let's", "who's",
        "he's", "she's",
    ];
    let endings = ["n't", "'re", "'ve", "'ll", "'m", "'d"];
    // A bare "n't" or "'d" is a word under discussion, not a contraction.
    endings
        .iter()
        .any(|e| word.len() > e.len() && word.ends_with(e))
        || IS.contains(&word)
}

fn latin(word: &str) -> Option<&'static str> {
    match word {
        "e.g" => Some("for example"),
        "i.e" => Some("that is"),
        "etc" => Some("and so on"),
        _ => None,
    }
}

/// Finds a passive, perfect, or progressive verb at the start of `words`.
fn verb_form(words: &[Word]) -> Option<(&'static str, String)> {
    const BE: &[&str] = &["is", "are", "was", "were", "be", "been", "being"];
    const HAVE: &[&str] = &["has", "have", "had"];
    let (first, rest) = words.split_first()?;
    let have = HAVE.contains(&first.text.as_str());
    if !have && !BE.contains(&first.text.as_str()) {
        return None;
    }
    let next = rest.iter().find(|w| !is_adverb(&w.text))?;
    let phrase = format!("\"{} {}\"", first.text, next.text);
    if have {
        let perfect = is_participle(&next.text) || next.text == "been";
        return perfect.then(|| ("complex-tense", format!("{phrase}: use a simple tense")));
    }
    if is_participle(&next.text) {
        return Some((
            "passive",
            format!("{phrase} can be passive: name who does it"),
        ));
    }
    is_progressive(&next.text).then(|| ("complex-tense", format!("{phrase}: use a simple tense")))
}

fn is_adverb(word: &str) -> bool {
    // "only" ends in "ly" too. Adjectives such as "early" cost nothing here.
    matches!(
        word,
        "not" | "also" | "always" | "never" | "then" | "still" | "already"
    ) || (word.len() > 3 && word.ends_with("ly"))
}

fn is_participle(word: &str) -> bool {
    const IRREGULAR: &[&str] = &[
        "built", "chosen", "done", "drawn", "found", "given", "held", "hidden", "kept", "known",
        "left", "lost", "made", "meant", "put", "read", "run", "seen", "sent", "set", "shown",
        "taken", "told", "thrown", "written", "won",
    ];
    const NOT_VERBS: &[&str] = &["need", "indeed", "speed", "seed", "feed", "embed", "exceed"];
    (word.len() > 3 && word.ends_with("ed") && !NOT_VERBS.contains(&word))
        || IRREGULAR.contains(&word)
}

fn is_progressive(word: &str) -> bool {
    const NOT_VERBS: &[&str] = &[
        "anything",
        "during",
        "everything",
        "missing",
        "nothing",
        "remaining",
        "something",
        "string",
        "thing",
        "warning",
    ];
    word.len() > 4 && word.ends_with("ing") && !NOT_VERBS.contains(&word)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::blocks;

    fn rules(source: &str) -> Vec<(&'static str, usize)> {
        let terms = crate::terms::parse("[terms.use]\navoid = [\"utilize\", \"make use of\"]")
            .expect("the terms are valid");
        check(&blocks(source), &terms, false)
            .iter()
            .map(|f| (f.rule, f.line))
            .collect()
    }

    #[test]
    fn limits_apply_at_the_boundary() {
        let words = |n: usize| vec!["word"; n].join(" ");
        assert_eq!(rules(&format!("1. {}.", words(20))), []);
        assert_eq!(
            rules(&format!("1. {}.", words(21))),
            [("sentence-length", 1)]
        );
        assert_eq!(rules(&format!("{}.", words(25))), []);
        assert_eq!(rules(&format!("{}.", words(26))), [("sentence-length", 1)]);
        assert_eq!(rules(&"Go. ".repeat(6)), []);
        assert_eq!(rules(&"Go. ".repeat(7)), [("paragraph-length", 1)]);
    }

    #[test]
    fn decidable_rules_report_their_line() {
        let source = "Open it;\nclose it. Don\u{2019}t stop.\nNow utilize it, or make\nuse of it.";
        assert_eq!(
            rules(source),
            [
                ("semicolon", 1),
                ("contraction", 2),
                ("term", 3),
                ("term", 3)
            ]
        );
    }

    #[test]
    fn verb_forms_are_warnings() {
        let found = check(
            &blocks("The file is not opened. It has failed. It is running."),
            &[],
            false,
        );
        let rules: Vec<_> = found.iter().map(|f| f.rule).collect();
        assert_eq!(rules, ["passive", "complex-tense", "complex-tense"]);
        assert!(found.iter().all(|f| f.severity == Severity::Warning));
    }

    #[test]
    fn plain_text_is_clean() {
        assert_eq!(
            rules("The user's file is open. It is a string. You need the seed."),
            []
        );
        assert_eq!(rules("Run `a; b` and read \"don't; utilize\"."), []);
    }

    /// Standard §3.2.2: a weakened test build must report itself.
    #[test]
    fn overflow_checks_are_on() {
        let wrapped =
            std::panic::catch_unwind(|| std::hint::black_box(u8::MAX) + std::hint::black_box(1_u8));
        assert!(
            wrapped.is_err(),
            "overflow checks are off in this build (Standard §3.2.2)"
        );
    }
}
