// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later
// Rust guideline compliant 2026-05-18
//! Reads a project's term file.
//!
//! The format is a small subset of TOML: one `[terms."name"]` table per
//! approved term, with one-line string values and one `avoid` array. Anything
//! else is an error, so a mistake in the file cannot silently disable a term.

use std::fmt;

/// An approved term and the words that it replaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    pub name: String,
    /// Each entry is a word or a phrase, split into lowercase words.
    pub avoid: Vec<Vec<String>>,
}

/// A mistake in a term file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermError {
    line: usize,
    problem: String,
}

impl fmt::Display for TermError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

impl std::error::Error for TermError {}

/// Parses a term file.
///
/// # Errors
///
/// Returns the first line that is outside the format, a term without an
/// `avoid` array, or a word that two terms claim.
pub fn parse(source: &str) -> Result<Vec<Term>, TermError> {
    let mut terms: Vec<(usize, Term)> = Vec::new();
    let mut keys: Vec<&str> = Vec::new();
    for (index, raw) in source.lines().enumerate() {
        let line = index + 1;
        let fail = |problem: &str| TermError {
            line,
            problem: problem.to_owned(),
        };
        let text = strip_comment(raw).trim();
        if text.is_empty() {
            continue;
        }
        if let Some(header) = text.strip_prefix("[terms.") {
            let name = header
                .strip_suffix(']')
                .ok_or_else(|| fail("unclosed table header"))?;
            let name = string(name).unwrap_or(name).to_owned();
            if terms.iter().any(|(_, t)| t.name == name) {
                return Err(fail("this term is already defined"));
            }
            terms.push((
                line,
                Term {
                    name,
                    avoid: Vec::new(),
                },
            ));
            keys.clear();
            continue;
        }
        let (key, value) = text
            .split_once('=')
            .ok_or_else(|| fail("expected key = value"))?;
        let (_, term) = terms
            .last_mut()
            .ok_or_else(|| fail("key outside a [terms] table"))?;
        let key = key.trim();
        if keys.contains(&key) {
            return Err(fail("this key is already set for the term"));
        }
        keys.push(key);
        match key {
            "part" | "meaning" => {
                string(value.trim()).ok_or_else(|| fail("expected a quoted string"))?;
            }
            "avoid" => {
                term.avoid = array(value.trim())
                    .ok_or_else(|| fail("expected a one-line array of quoted strings"))?;
            }
            _ => return Err(fail("unknown key: use part, meaning, or avoid")),
        }
    }
    check(terms)
}

fn check(terms: Vec<(usize, Term)>) -> Result<Vec<Term>, TermError> {
    let mut seen: Vec<&[String]> = Vec::new();
    for (line, term) in &terms {
        let fail = |problem: String| TermError {
            line: *line,
            problem,
        };
        if term.avoid.is_empty() {
            return Err(fail(format!("\"{}\" has no avoid list", term.name)));
        }
        for phrase in &term.avoid {
            if seen.contains(&phrase.as_slice()) {
                return Err(fail(format!(
                    "\"{}\" is in two avoid lists",
                    phrase.join(" ")
                )));
            }
            seen.push(phrase);
        }
    }
    Ok(terms.into_iter().map(|(_, term)| term).collect())
}

/// Cuts a line at the first `#` outside a quoted string.
fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    let cut = line.find(|c| {
        quoted ^= c == '"';
        c == '#' && !quoted
    });
    cut.map_or(line, |i| &line[..i])
}

fn string(value: &str) -> Option<&str> {
    let body = value.strip_prefix('"')?.strip_suffix('"')?;
    (!body.contains(['"', '\\'])).then_some(body)
}

fn array(value: &str) -> Option<Vec<Vec<String>>> {
    let body = value.strip_prefix('[')?.strip_suffix(']')?.trim();
    let body = body.strip_suffix(',').unwrap_or(body);
    body.split(',')
        .map(|item| {
            let phrase: Vec<_> = string(item.trim())?
                .split_whitespace()
                .map(str::to_lowercase)
                .collect();
            (!phrase.is_empty()).then_some(phrase)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_terms_and_phrases() {
        let source = "# note\n[terms.delete] # verb\npart = \"verb\"\n\
                      avoid = [\"erase\", \"Get rid of\"]\n[terms.\"pull request\"]\n\
                      meaning = \"A # change\"\navoid = [\"merge request\",]\n";
        let terms = parse(source).expect("the file is valid");
        assert_eq!(terms[0].avoid[1], ["get", "rid", "of"]);
        assert_eq!(terms[1].name, "pull request");
    }

    #[test]
    fn rejects_mistakes_with_their_line() {
        for (source, line) in [
            ("avoid = [\"a\"]", 1),
            ("[terms.a]\navoid = \"b\"", 2),
            ("[terms.a]\navoid = []", 2),
            ("[terms.a]\navoids = [\"b\"]", 2),
            ("[terms.a]\npart = \"noun\"", 1),
            ("[terms.a]\navoid = [\"x\"]\navoid = [\"y\"]", 3),
            ("[terms.a]\navoid = [\"x\"]\n[terms.b]\navoid = [\"X\"]", 3),
            ("[terms.a]\navoid = [\"x\"]\n[terms.a]\navoid = [\"y\"]", 3),
        ] {
            assert_eq!(parse(source).map_err(|e| e.line), Err(line), "{source}");
        }
    }
}
