// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later
// Rust guideline compliant 2026-05-18
//! simple-english-lint — check Markdown prose against the
//! `spacecraft-simplified-english` skill.
//!
//! Files are read and checked one after the other. The whole catalog takes
//! well under a second, so threads would add cost and no benefit.

mod markdown;
mod rules;
mod sentence;
mod terms;

use rules::{Finding, Severity};
use std::fmt::Write as _;
use std::io::Write as _;
use std::process::ExitCode;

const HELP: &str = "\
Check Markdown prose against the spacecraft-simplified-english skill.

Usage: simple-english-lint [OPTIONS] FILE...

Options:
  --terms FILE    Also report the words that a term file replaces
  --all-steps     Use the 20-word limit everywhere, not only in numbered steps
  --errors-only   Do not report warnings
  --summary       Print one line of totals for each file
  --json          Print the findings as JSON
  --advisory      Exit 0 even when there are errors in the text
  -h, --help      Print this help
  -V, --version   Print the version

Exit codes: 0 no errors, 1 errors in the text, 2 bad usage or unreadable file.

This tool checks a part of the skill's rules. A clean result is not a claim of
ASD-STE100 compliance.

Maintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
https://Construct.SpacecraftSoftware.org/
";

const VERSION: &str = concat!(
    "simple-english-lint ",
    env!("CARGO_PKG_VERSION"),
    "\nMaintained by Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>\n",
    "Copyright (C) 2026 Mohamed Hammad & Spacecraft Software  |  License: GPL-3.0-or-later\n",
    "https://Construct.SpacecraftSoftware.org/\n",
);

#[derive(Debug, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each field is one independent flag"
)]
struct Options {
    terms: Option<String>,
    all_steps: bool,
    errors_only: bool,
    summary: bool,
    json: bool,
    advisory: bool,
    files: Vec<String>,
}

enum Command {
    Print(&'static str),
    Check(Options),
}

fn main() -> ExitCode {
    let result = parse_args(std::env::args_os().skip(1)).and_then(|command| match command {
        Command::Print(text) => Ok((text.to_owned(), false)),
        Command::Check(options) => run(&options),
    });
    match result {
        Ok((text, failed)) => match std::io::stdout().write_all(text.as_bytes()) {
            // A reader such as `head` can close the pipe early.
            Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => usage_error(&e.to_string()),
            _ => ExitCode::from(u8::from(failed)),
        },
        Err(message) => usage_error(&message),
    }
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("simple-english-lint: {message}");
    ExitCode::from(2)
}

fn parse_args(args: impl Iterator<Item = std::ffi::OsString>) -> Result<Command, String> {
    let mut options = Options::default();
    let mut args = args.map(|a| {
        a.into_string()
            .map_err(|a| format!("argument is not UTF-8: {}", a.display()))
    });
    let mut only_files = false;
    while let Some(arg) = args.next() {
        let arg = arg?;
        if only_files || !arg.starts_with('-') {
            options.files.push(arg);
            continue;
        }
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Print(HELP)),
            "-V" | "--version" => return Ok(Command::Print(VERSION)),
            "--terms" => options.terms = Some(args.next().ok_or("--terms needs a file")??),
            "--all-steps" => options.all_steps = true,
            "--errors-only" => options.errors_only = true,
            "--summary" => options.summary = true,
            "--json" => options.json = true,
            "--advisory" => options.advisory = true,
            "--" => only_files = true,
            _ => return Err(format!("unknown option {arg}, see --help")),
        }
    }
    if options.files.is_empty() {
        return Err("no files given, see --help".to_owned());
    }
    if options.json && options.summary {
        return Err("use --json or --summary, not both".to_owned());
    }
    Ok(Command::Check(options))
}

/// Checks the files. Returns the report and whether the text has errors.
fn run(options: &Options) -> Result<(String, bool), String> {
    let terms = match &options.terms {
        Some(path) => terms::parse(&read(path)?).map_err(|e| format!("{path}: {e}"))?,
        None => Vec::new(),
    };
    let mut results = Vec::with_capacity(options.files.len());
    for path in &options.files {
        let blocks = markdown::blocks(&read(path)?);
        let mut found = rules::check(&blocks, &terms, options.all_steps);
        if options.errors_only {
            found.retain(|f| f.severity == Severity::Error);
        }
        results.push((path.as_str(), found));
    }
    let failed = results.iter().any(|(_, found)| errors(found) > 0);
    let text = if options.json {
        json(&results)
    } else {
        human(&results, options.summary)
    };
    Ok((text, failed && !options.advisory))
}

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

fn errors(found: &[Finding]) -> usize {
    found
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .count()
}

fn human(results: &[(&str, Vec<Finding>)], summary: bool) -> String {
    let mut out = String::new();
    for (path, found) in results {
        if !summary {
            for f in found {
                let severity = f.severity.as_str();
                // Writing to a `String` cannot fail.
                let _ = writeln!(
                    out,
                    "{path}:{}: {severity}[{}] {}",
                    f.line, f.rule, f.message
                );
            }
        }
        let bad = errors(found);
        let _ = writeln!(out, "{path}: {bad} errors, {} warnings", found.len() - bad);
    }
    out
}

fn json(results: &[(&str, Vec<Finding>)]) -> String {
    let mut items = Vec::new();
    for (path, found) in results {
        for f in found {
            items.push(format!(
                "{{\"file\":{},\"line\":{},\"severity\":\"{}\",\"rule\":\"{}\",\"message\":{}}}",
                quote(path),
                f.line,
                f.severity.as_str(),
                f.rule,
                quote(&f.message),
            ));
        }
    }
    format!("{{\"findings\":[{}]}}\n", items.join(","))
}

/// Writes a JSON string literal.
fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_strings_are_escaped() {
        assert_eq!(quote("a\"b\\c\nd"), "\"a\\\"b\\\\c\\u000ad\"");
    }
}
