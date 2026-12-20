// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Standard §11.6 theme resolution, black-box: the `--verbose` report, the
//! per-user declaration, skipped slugs and ignored files, and the palette
//! copy staying byte-identical to the catalogue's.

use std::path::Path;

use assert_cmd::Command;
use serde_json::Value;

/// `construct describe --json --verbose` with a private `XDG_CONFIG_HOME`
/// and every theme variable cleared, so the host cannot leak in.
fn run(config: &Path, args: &[&str]) -> (bool, Vec<Value>) {
    let out = Command::cargo_bin("construct")
        .expect("the `construct` binary builds")
        .args(["describe", "--json", "--verbose"])
        .args(args)
        .env("XDG_CONFIG_HOME", config)
        .env_remove("SPACECRAFT_THEME")
        .env_remove("NO_COLOR")
        .env_remove("SPACECRAFT_A11Y")
        .output()
        .expect("runs");
    let diagnostics = String::from_utf8(out.stderr)
        .expect("utf-8 stderr")
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| v.get("diagnostic").cloned())
        .collect();
    (out.status.success(), diagnostics)
}

fn find<'a>(diags: &'a [Value], code: &str) -> Option<&'a Value> {
    diags.iter().find(|d| d["code"] == code)
}

fn declare(dir: &Path, body: &str) {
    let d = dir.join("steelbore");
    std::fs::create_dir_all(&d).expect("mkdir");
    std::fs::write(d.join("theme.toml"), body).expect("write");
}

#[test]
fn flag_decides_and_is_reported() {
    let tmp = tempfile::tempdir().expect("tempdir");
    declare(tmp.path(), "[theme]\ncvd = false\nhigh-contrast = false\n");
    let (ok, diags) = run(tmp.path(), &["--theme", "steelbore-blue"]);
    assert!(ok);
    let t = find(&diags, "THEME").expect("THEME diagnostic under --verbose");
    assert_eq!(t["severity"], "info");
    assert_eq!(t["theme"], "steelbore-blue");
    assert_eq!(t["source"], "flag");
    assert_eq!(t["overlay"], "none");
}

#[test]
fn accessible_selects_the_high_contrast_sibling() {
    let tmp = tempfile::tempdir().expect("tempdir");
    declare(tmp.path(), "[theme]\ncvd = false\n");
    let (_, diags) = run(tmp.path(), &["--theme", "tokyonight", "--accessible"]);
    let t = find(&diags, "THEME").expect("THEME");
    assert_eq!(t["theme"], "tokyonight-high-contrast");
    assert_eq!(t["overlay"], "accessible");
}

#[test]
fn per_user_declaration_with_cvd() {
    let tmp = tempfile::tempdir().expect("tempdir");
    declare(
        tmp.path(),
        "[theme]\nactive = \"steelbore-magnetar\"\ncvd = true\nhigh-contrast = false\n\n[meta]\nstandard = \"11.6\"\n",
    );
    let (_, diags) = run(tmp.path(), &[]);
    let t = find(&diags, "THEME").expect("THEME");
    assert_eq!(t["theme"], "steelbore-magnetar-cvd");
    assert_eq!(t["base"], "steelbore-magnetar");
    assert_eq!(t["source"], "user-file");
    assert_eq!(t["overlay"], "cvd");
}

#[test]
fn unknown_flag_slug_warns_and_falls_through() {
    let tmp = tempfile::tempdir().expect("tempdir");
    declare(
        tmp.path(),
        "[theme]\nactive = \"steelbore-green\"\ncvd = false\n",
    );
    let (ok, diags) = run(tmp.path(), &["--theme", "steelbore-bleu"]);
    assert!(ok, "an unusable slug is never fatal");
    let w = find(&diags, "THEME_SLUG_SKIPPED").expect("skip warning");
    assert_eq!(w["severity"], "warn");
    assert!(w["hint"]
        .as_str()
        .is_some_and(|h| h.starts_with("construct ")));
    assert_eq!(
        find(&diags, "THEME").expect("THEME")["theme"],
        "steelbore-green"
    );
}

#[test]
fn malformed_declaration_is_ignored_with_a_warning() {
    let tmp = tempfile::tempdir().expect("tempdir");
    declare(
        tmp.path(),
        "[theme]\nactive = \"steelbore-blue\"\ncolour = \"red\"\n",
    );
    let (ok, diags) = run(tmp.path(), &["--theme", "steelbore"]);
    assert!(ok);
    let w = find(&diags, "THEME_FILE_IGNORED").expect("ignored-file warning");
    assert_eq!(w["severity"], "warn");
    assert!(w["message"].as_str().is_some_and(|m| m.contains("colour")));
}

#[test]
fn no_report_without_verbose_in_machine_mode() {
    let out = Command::cargo_bin("construct")
        .expect("builds")
        .args(["describe", "--json"])
        .env_remove("SPACECRAFT_THEME")
        .output()
        .expect("runs");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("\"THEME\""));
}

/// §11.4: construct reads values from its own copy, which must match the
/// palette skill's. Skipped where the catalogue is not alongside (the Nix
/// build sees only `construct-cli/`).
#[test]
fn palette_copy_matches_the_catalogue() {
    let ours = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/steelbore.toml");
    let canonical = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../steelbore-color-palette/assets/steelbore.toml");
    if !canonical.exists() {
        return;
    }
    assert!(
        std::fs::read(&ours).expect("our copy") == std::fs::read(&canonical).expect("canonical"),
        "construct-cli/assets/steelbore.toml drifted; run: cp steelbore-color-palette/assets/steelbore.toml construct-cli/assets/"
    );
}
