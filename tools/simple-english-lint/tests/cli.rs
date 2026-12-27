// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later
// Rust guideline compliant 2026-05-18
//! Runs the binary and checks its exit codes and output.

use std::path::PathBuf;
use std::process::{Command, Output};

fn file(name: &str, text: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, text).expect("the test directory is writable");
    path
}

fn lint(args: &[&str], path: &PathBuf) -> Output {
    Command::new(env!("CARGO_BIN_EXE_simple-english-lint"))
        .args(args)
        .arg(path)
        .output()
        .expect("the binary runs")
}

#[test]
fn exit_codes_follow_the_contract() {
    let clean = file("clean.md", "Open the file.\n");
    let bad = file("bad.md", "Open it; close it.\n");
    let warn = file("warn.md", "The file is opened.\n");
    assert_eq!(lint(&[], &clean).status.code(), Some(0));
    assert_eq!(lint(&[], &bad).status.code(), Some(1));
    assert_eq!(lint(&["--advisory"], &bad).status.code(), Some(0));
    assert_eq!(lint(&[], &warn).status.code(), Some(0));
    assert_eq!(lint(&["--bogus"], &clean).status.code(), Some(2));
    let missing = PathBuf::from("no-such-file.md");
    assert_eq!(lint(&["--advisory"], &missing).status.code(), Some(2));
}

#[test]
fn json_reports_each_finding() {
    let bad = file("json.md", "Open it; close it.\n");
    let out = String::from_utf8(lint(&["--json"], &bad).stdout).expect("the output is UTF-8");
    assert!(out.starts_with("{\"findings\":[{"), "{out}");
    assert!(
        out.contains("\"line\":1,\"severity\":\"error\",\"rule\":\"semicolon\""),
        "{out}"
    );
}
