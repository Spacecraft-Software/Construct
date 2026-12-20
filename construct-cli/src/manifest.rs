// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The command manifest: a single in-code source of truth describing every
//! implemented command (parameters, output shape, exit codes, examples). Both
//! `construct schema` and `construct describe` are derived from it, and a unit
//! test asserts it stays in sync with the clap tree so the two never drift
//! (schema-introspection §5).

use serde_json::{json, Value};

/// Tool-wide descriptive metadata.
#[derive(Debug)]
pub(crate) struct ToolInfo {
    pub(crate) name: &'static str,
    pub(crate) version: &'static str,
    pub(crate) description: &'static str,
    pub(crate) license: &'static str,
    pub(crate) homepage: &'static str,
    pub(crate) global_flags: &'static [&'static str],
    pub(crate) output_formats: &'static [&'static str],
    pub(crate) context_files: &'static [&'static str],
    pub(crate) mcp_available: bool,
}

/// Static description of the tool as a whole.
pub(crate) fn tool_info() -> ToolInfo {
    ToolInfo {
        name: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
        description: env!("CARGO_PKG_DESCRIPTION"),
        license: "GPL-3.0-or-later",
        homepage: "https://Construct.SpacecraftSoftware.org/",
        global_flags: &[
            "--json",
            "--format",
            "--fields",
            "--dry-run",
            "--verbose",
            "--quiet",
            "--no-color",
            "--color",
            "--absolute-time",
            "--print0",
            "--accessible",
            "--no-accessible",
            "--theme",
            "--yes",
            "--force",
            "--help",
            "--version",
            "--term-protocols",
        ],
        output_formats: &["json", "jsonl", "yaml", "csv", "explore"],
        context_files: &["AGENTS.md", "SKILL.md", "CONTRIBUTING.md"],
        mcp_available: true,
    }
}

/// One implemented command's full specification.
#[derive(Debug)]
pub(crate) struct CommandSpec {
    /// Full command path, e.g. `construct skill sync`.
    pub(crate) name: String,
    /// Noun segment for filtering (`skill`), empty for top-level meta-commands.
    pub(crate) noun: String,
    /// Verb segment for filtering (`sync`), empty for top-level meta-commands.
    pub(crate) verb: String,
    pub(crate) description: String,
    /// JSON Schema for the command's parameters (LLM-tool-call compatible).
    pub(crate) parameters: Value,
    /// JSON Schema for the `data` field of the `--json` response.
    pub(crate) output_data: Value,
    /// Exit code → description.
    pub(crate) exit_codes: Vec<(String, String)>,
    /// Example invocations (command, description).
    pub(crate) examples: Vec<(String, String)>,
    pub(crate) supports_json: bool,
    pub(crate) supports_dry_run: bool,
    pub(crate) idempotent: bool,
    pub(crate) destructive: bool,
}

impl CommandSpec {
    /// Whether this spec is selected by an optional `noun`/`verb` filter.
    pub(crate) fn matches(&self, noun: Option<&str>, verb: Option<&str>) -> bool {
        match (noun, verb) {
            (None, _) => true,
            (Some(n), None) => self.noun == n,
            (Some(n), Some(v)) => self.noun == n && self.verb == v,
        }
    }
}

/// Convert a slice of string pairs into owned tuples.
fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

/// The `data` schema shared by the installer commands (add/list/delete/update).
fn install_output_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "source": { "type": ["string", "null"] },
            "scope": { "type": "string" },
            "mode": { "type": ["string", "null"] },
            "items": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "agent": { "type": "string" },
                        "skill": { "type": "string" },
                        "scope": { "type": "string" },
                        "target": { "type": "string" },
                        "action": { "type": "string" },
                        "detail": { "type": ["string", "null"] }
                    }
                }
            }
        }
    })
}

/// Every command the binary currently implements. Extended as later phases add
/// commands; kept in lockstep with [`crate::cli`] by `tests::manifest_in_sync`.
#[allow(
    clippy::too_many_lines,
    reason = "a flat command-spec table reads more clearly as one list than split across helpers"
)]
pub(crate) fn commands() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            name: "construct skill sync".to_owned(),
            noun: "skill".to_owned(),
            verb: "sync".to_owned(),
            description: "Update the Construct flake input in a consuming flake (no rebuild)"
                .to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "required": [],
                "properties": {
                    "flake_dir": {
                        "type": "string",
                        "format": "uri-reference",
                        "description": "Directory of the consuming flake (default: /spacecraft-software/bravais)"
                    },
                    "build": {
                        "type": "boolean",
                        "description": "Build the flake's `skills` output and move the pointer to it — applies the new skills with no rebuild and no sudo"
                    },
                    "no_update": {
                        "type": "boolean",
                        "description": "Skip the flake update and rebuild the pointer from the lock as it stands (requires --build)"
                    },
                    "pointer": {
                        "type": "string",
                        "format": "uri-reference",
                        "description": "Pointer to move (default: ~/.local/state/construct/current; requires --build)"
                    }
                }
            }),
            output_data: json!({
                "type": "object",
                "properties": {
                    "flake_dir": { "type": "string" },
                    "input": { "type": "string" },
                    "updated": { "type": "boolean" },
                    "executed": { "type": "boolean" },
                    "build": { "type": "boolean" },
                    "synced_at": { "type": "string", "format": "date-time" },
                    "pointer": {
                        "type": "object",
                        "properties": {
                            "pointer": { "type": "string" },
                            "store_before": { "type": ["string", "null"] },
                            "store_after": { "type": ["string", "null"] },
                            "changed": { "type": "boolean" }
                        }
                    }
                }
            }),
            exit_codes: pairs(&[
                (
                    "0",
                    "SUCCESS — flake input updated (or planned under --dry-run)",
                ),
                (
                    "1",
                    "GENERAL_FAILURE — `nix flake update` reported an error",
                ),
                ("3", "NOT_FOUND — the flake directory does not exist"),
                ("127", "DEPENDENCY_MISSING — `nix` is not on PATH"),
            ]),
            examples: pairs(&[
                (
                    "construct skill sync",
                    "Update the input in the default bravais flake",
                ),
                (
                    "construct skill sync --json",
                    "Same, with machine-readable output",
                ),
                (
                    "construct skill sync --build",
                    "Update, then move the pointer so the new skills are live immediately",
                ),
                (
                    "construct skill sync --flake-dir /etc/nixos --dry-run",
                    "Show what would change for /etc/nixos without doing it",
                ),
            ]),
            supports_json: true,
            supports_dry_run: true,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct skill status".to_owned(),
            noun: "skill".to_owned(),
            verb: "status".to_owned(),
            description: "Show whether the live skill tree tracks the flake-pinned one".to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "required": [],
                "properties": {
                    "pointer": {
                        "type": "string",
                        "format": "uri-reference",
                        "description": "Pointer to inspect (default: ~/.local/state/construct/current)"
                    }
                }
            }),
            output_data: json!({
                "type": "object",
                "properties": {
                    "pointer": { "type": "string" },
                    "pinned_link": { "type": "string" },
                    "pinned_store": { "type": ["string", "null"] },
                    "current_store": { "type": ["string", "null"] },
                    "tracking_flake": { "type": "boolean" },
                    "dangling": { "type": "boolean" }
                }
            }),
            exit_codes: pairs(&[
                ("0", "SUCCESS — pointer state reported"),
                (
                    "3",
                    "NOT_FOUND — no pointer here; the host is not running the mutablePointer layout",
                ),
            ]),
            examples: pairs(&[
                ("construct skill status", "Report the live vs pinned tree"),
                (
                    "construct skill status --json",
                    "Same, for a drift probe in a script",
                ),
            ]),
            supports_json: true,
            supports_dry_run: false,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct skill reset".to_owned(),
            noun: "skill".to_owned(),
            verb: "reset".to_owned(),
            description: "Point the live skill tree back at what flake.lock pins".to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "required": [],
                "properties": {
                    "pointer": {
                        "type": "string",
                        "format": "uri-reference",
                        "description": "Pointer to reset (default: ~/.local/state/construct/current)"
                    }
                }
            }),
            output_data: json!({
                "type": "object",
                "properties": {
                    "pointer": { "type": "string" },
                    "executed": { "type": "boolean" },
                    "store_before": { "type": ["string", "null"] },
                    "store_after": { "type": ["string", "null"] },
                    "changed": { "type": "boolean" },
                    "reset_at": { "type": "string", "format": "date-time" }
                }
            }),
            exit_codes: pairs(&[
                ("0", "SUCCESS — pointer now tracks the flake"),
                ("1", "GENERAL_FAILURE — the pointer could not be rewritten"),
                ("3", "NOT_FOUND — no pointer, or no pinned tree to reset to"),
            ]),
            examples: pairs(&[
                ("construct skill reset", "Discard a moved pointer"),
                ("construct skill reset --dry-run --json", "Show what it would do"),
            ]),
            supports_json: true,
            supports_dry_run: true,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct skill ship".to_owned(),
            noun: "skill".to_owned(),
            verb: "ship".to_owned(),
            description: "Branch + commit (signed) local skill edits, then open a pull request"
                .to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "repo": { "type": "string", "description": "Construct clone to ship from" },
                    "skills": { "type": "array", "items": { "type": "string" }, "description": "Restrict to these skills (default: all changed)" },
                    "message": { "type": "string", "description": "Commit message subject, also the pull-request title" },
                    "branch": { "type": "string", "description": "Feature branch to commit onto (default: derived from the shipped skills, or the current branch when it is not the default branch)" },
                    "no_sync": { "type": "boolean", "default": false, "description": "Deprecated no-op — ship opens a pull request, so nothing lands to sync" }
                }
            }),
            output_data: json!({
                "type": "object",
                "properties": {
                    "repo": { "type": "string" },
                    "status": { "type": "string" },
                    "shipped_skills": { "type": "array", "items": { "type": "string" } },
                    "committed": { "type": "boolean" },
                    "commit_sha": { "type": "string" },
                    "signed": { "type": "boolean" },
                    "branch": { "type": "string" },
                    "base_branch": { "type": "string" },
                    "pushed": { "type": "boolean" },
                    "pull_request_url": { "type": ["string", "null"] }
                }
            }),
            exit_codes: pairs(&[
                ("0", "SUCCESS — pull request opened (or planned under --dry-run)"),
                ("1", "GENERAL_FAILURE — a git or gh command failed"),
                ("2", "USAGE_ERROR — repo is not the Construct work tree"),
                ("3", "NOT_FOUND — repo path does not exist"),
                (
                    "5",
                    "CONFLICT — skill source changed without rebuilt .zip/.skill bundles, or a SKILL.md description exceeds the 1000-character cap or compatibility exceeds 500 (Standard §5.6), or its frontmatter is not valid YAML",
                ),
                ("127", "DEPENDENCY_MISSING — git or gh not on PATH"),
            ]),
            examples: pairs(&[
                (
                    "construct skill ship --dry-run",
                    "Preview the branch, commit, and pull request without changing anything",
                ),
                (
                    "construct skill ship --skills spacecraft-rust-guidelines --dry-run --json",
                    "Ship one skill's edits on a generated branch and open its PR",
                ),
            ]),
            supports_json: true,
            supports_dry_run: true,
            idempotent: false,
            destructive: false,
        },
        CommandSpec {
            name: "construct skill build".to_owned(),
            noun: "skill".to_owned(),
            verb: "build".to_owned(),
            description: "Build deterministic distributable bundles per target platform under dist/"
                .to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "skills": { "type": "array", "items": { "type": "string" }, "description": "Skills to build (default: every root skill, plus Grok-native skills for the grok target)" },
                    "target": { "type": "array", "items": { "type": "string", "enum": ["claude", "chatgpt", "grok", "perplexity", "gemini", "single-file", "minimax", "all"] }, "default": ["all"], "description": "Targets to build" },
                    "repo": { "type": "string", "format": "uri-reference", "description": "Construct catalogue clone to build from" },
                    "out": { "type": "string", "format": "uri-reference", "description": "Output root; each target writes <out>/<target>/ (default: <repo>/dist)" }
                }
            }),
            output_data: json!({
                "type": "object",
                "properties": {
                    "repo": { "type": "string" },
                    "out_dir": { "type": "string" },
                    "targets": { "type": "array", "items": { "type": "string" } },
                    "skills": { "type": "integer" },
                    "written": { "type": "boolean" },
                    "bundles": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "target": { "type": "string" },
                                "skill": { "type": "string" },
                                "path": { "type": "string" },
                                "format": { "type": "string", "enum": ["zip", "skill", "md"] },
                                "entries": { "type": "integer" },
                                "bytes": { "type": "integer" }
                            }
                        }
                    },
                    "consolidated": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "target": { "type": "string" },
                                "skill": { "type": "string" },
                                "files_before": { "type": "integer" },
                                "files_after": { "type": "integer" },
                                "categories": { "type": "integer" }
                            }
                        }
                    },
                    "palette_vendored": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "skill": { "type": "string" },
                                "target": { "type": "string" },
                                "path": { "type": "string" },
                                "verified": { "type": "boolean" }
                            }
                        }
                    },
                    "skipped": { "type": "array", "items": { "type": "object" } },
                    "fragments_dropped": { "type": "array", "items": { "type": "object" } },
                    "built_at": { "type": "string", "format": "date-time" }
                }
            }),
            exit_codes: pairs(&[
                ("0", "SUCCESS — bundles written (or planned under --dry-run)"),
                (
                    "1",
                    "INTERNAL_ERROR — an I/O failure, a frontmatter round-trip failure, or a written file (vendored palette included) that is not byte-identical to what was built",
                ),
                ("2", "USAGE_ERROR — bad --target value or other argument error"),
                (
                    "3",
                    "NOT_FOUND — catalogue, skill name, palette source, or the categories map (Perplexity, Gemini) missing",
                ),
                (
                    "5",
                    "CONFLICT — a SKILL.md description exceeds 1000 characters or compatibility exceeds 500 (Standard §5.6), invalid or unprojectable frontmatter, missing LICENSE, symlink, Perplexity map problem, Gemini rename collision or file count over 100, a ChatGPT bundle over 500 files, a file over 25 MB, or an archive over 50 MB, a MiniMax bundle carrying more than one SKILL.md, single-file anchor problem, or an output directory the build does not own (override with --force)",
                ),
            ]),
            examples: pairs(&[
                ("construct skill build", "Build every target into <repo>/dist/"),
                (
                    "construct skill build --target claude,grok --json",
                    "Build two targets and report as JSON",
                ),
                (
                    "construct skill build spacecraft-cli-preference --target perplexity --dry-run",
                    "Validate one skill's Perplexity consolidation without writing",
                ),
            ]),
            supports_json: true,
            supports_dry_run: true,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct skill vendor".to_owned(),
            noun: "skill".to_owned(),
            verb: "vendor".to_owned(),
            description: "Vendor skills into a repository's .claude/skills/ for Claude Code cloud sessions (never runs git)"
                .to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "required": ["skills"],
                "properties": {
                    "skills": { "type": "array", "minItems": 1, "items": { "type": "string", "pattern": "^[a-z0-9]+(-[a-z0-9]+)*$", "maxLength": 64 }, "description": "Skills to vendor" },
                    "into": { "type": "string", "format": "uri-reference", "description": "Consumer repository; writes <into>/.claude/skills/<name>/ (default: the enclosing git work tree)" },
                    "source": { "type": "string", "description": "Catalogue source: a local path, git URL, or owner/repo (default: the local Construct clone)" }
                }
            }),
            output_data: json!({
                "type": "object",
                "properties": {
                    "into": { "type": "string" },
                    "source": { "type": "string" },
                    "written": { "type": "boolean" },
                    "planned": { "type": "boolean" },
                    "skills": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "skill": { "type": "string" },
                                "path": { "type": "string" },
                                "action": { "type": "string", "enum": ["created", "updated", "unchanged", "replaced"] },
                                "files": { "type": "array", "items": { "type": "string" } }
                            }
                        }
                    },
                    "commit_paths": { "type": "array", "items": { "type": "string" } },
                    "next_step": { "type": ["string", "null"] },
                    "palette_vendored": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "skill": { "type": "string" },
                                "path": { "type": "string" },
                                "verified": { "type": "boolean" }
                            }
                        }
                    },
                    "note": { "type": "string" }
                }
            }),
            exit_codes: pairs(&[
                ("0", "SUCCESS — skills vendored, already current, or planned under --dry-run"),
                (
                    "1",
                    "INTERNAL_ERROR — an I/O failure, or a written file (vendored palette included) that is not byte-identical to what was built",
                ),
                ("2", "USAGE_ERROR — no skill named, or a name that is not a valid skill id"),
                (
                    "3",
                    "NOT_FOUND — source, --into directory, skill, or palette source missing; or no git work tree around the current directory when --into is omitted",
                ),
                (
                    "5",
                    "CONFLICT — a SKILL.md description exceeds 1000 characters or compatibility exceeds 500 (Standard §5.6), invalid frontmatter, missing LICENSE, symlink in the skill; a symlinked or non-directory .claude/skills path (never overridable); or a destination this command did not create or that holds files it did not write (override with --force)",
                ),
            ]),
            examples: pairs(&[
                (
                    "construct skill vendor spacecraft-rust-guidelines microsoft-rust-guidelines",
                    "Vendor two skills into the current repository's .claude/skills/",
                ),
                (
                    "construct skill vendor spacecraft-brand-guidelines --into ../site --dry-run --json",
                    "Preview vendoring one skill into another repository without writing",
                ),
            ]),
            supports_json: true,
            supports_dry_run: true,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct skill find".to_owned(),
            noun: "skill".to_owned(),
            verb: "find".to_owned(),
            description: "Browse a source's catalogue (name + description)".to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "query": { "type": "string", "description": "Filter by name/description substring" },
                    "source": { "type": "string", "description": "Source to browse (default: Construct)" }
                }
            }),
            output_data: json!({
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "name": { "type": "string" },
                        "description": { "type": ["string", "null"] }
                    }
                }
            }),
            exit_codes: pairs(&[
                ("0", "SUCCESS"),
                (
                    "3",
                    "NOT_FOUND — source has no skills or cannot be resolved",
                ),
                (
                    "127",
                    "DEPENDENCY_MISSING — git not on PATH (remote source)",
                ),
            ]),
            examples: pairs(&[
                ("construct skill find", "List the local Construct catalogue"),
                (
                    "construct skill find --source vercel-labs/skills --json",
                    "Browse a remote source",
                ),
            ]),
            supports_json: true,
            supports_dry_run: false,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct skill use".to_owned(),
            noun: "skill".to_owned(),
            verb: "use".to_owned(),
            description: "Print selected skills' prompts without installing".to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "source": { "type": "string" },
                    "skills": { "type": "array", "items": { "type": "string" } }
                }
            }),
            output_data: json!({
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "skill": { "type": "string" },
                        "content": { "type": "string" }
                    }
                }
            }),
            exit_codes: pairs(&[
                ("0", "SUCCESS"),
                ("3", "NOT_FOUND — source or skill not found"),
            ]),
            examples: pairs(&[
                (
                    "construct skill use --skills spacecraft-rust-guidelines",
                    "Print one skill's prompt",
                ),
                (
                    "construct skill use vercel-labs/skills --skills find-skills --json",
                    "Print from a remote source",
                ),
            ]),
            supports_json: true,
            supports_dry_run: false,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct skill init".to_owned(),
            noun: "skill".to_owned(),
            verb: "init".to_owned(),
            description: "Scaffold a new skill directory with a SKILL.md template".to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "required": ["name"],
                "properties": {
                    "name": { "type": "string", "description": "Skill (directory) name" },
                    "dir": { "type": "string", "description": "Parent directory (default: current)" }
                }
            }),
            output_data: json!({
                "type": "object",
                "properties": {
                    "created": { "type": "boolean" },
                    "path": { "type": "string" }
                }
            }),
            exit_codes: pairs(&[
                ("0", "SUCCESS — created (or planned under --dry-run)"),
                ("1", "GENERAL_FAILURE — filesystem error"),
                ("5", "CONFLICT — a SKILL.md already exists at that path"),
            ]),
            examples: pairs(&[
                (
                    "construct skill init my-skill",
                    "Scaffold ./my-skill/SKILL.md",
                ),
                (
                    "construct skill init my-skill --dir ./skills --dry-run --json",
                    "Scaffold under ./skills",
                ),
            ]),
            supports_json: true,
            supports_dry_run: true,
            idempotent: false,
            destructive: false,
        },
        CommandSpec {
            name: "construct skill add".to_owned(),
            noun: "skill".to_owned(),
            verb: "add".to_owned(),
            description: "Install skills from a catalogue source into one or more agents"
                .to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "source": { "type": "string", "description": "Catalogue source path (default: the local Construct clone)" },
                    "agents": { "type": "array", "items": { "type": "string" }, "description": "Target agent ids (default: detected-installed)" },
                    "skills": { "type": "array", "items": { "type": "string" }, "description": "Skills to install (default: all in source)" },
                    "global": { "type": "boolean", "default": false, "description": "Install into each agent's home skills dir" },
                    "copy": { "type": "boolean", "default": false, "description": "Copy instead of symlink" },
                    "all": { "type": "boolean", "default": false, "description": "Target every known agent" },
                    "refresh": { "type": "boolean", "default": false, "description": "Re-clone a cached remote source before installing" }
                }
            }),
            output_data: install_output_schema(),
            exit_codes: pairs(&[
                (
                    "0",
                    "SUCCESS — install plan applied (or planned under --dry-run)",
                ),
                (
                    "1",
                    "GENERAL_FAILURE / FEATURE_UNAVAILABLE — filesystem error or remote source",
                ),
                (
                    "2",
                    "MISSING_ARGUMENT — no agents specified and none detected",
                ),
                ("3", "NOT_FOUND — unknown agent, skill, or source path"),
                (
                    "5",
                    "CONFLICT — explicit --global into a Home-Manager-managed dir",
                ),
            ]),
            examples: pairs(&[
                (
                    "construct skill add --agents claude-code,cursor",
                    "Install all catalogue skills into two agents (project-local)",
                ),
                (
                    "construct skill add --skills spacecraft-rust-guidelines --all --json",
                    "Install one skill into every agent",
                ),
            ]),
            supports_json: true,
            supports_dry_run: true,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct skill list".to_owned(),
            noun: "skill".to_owned(),
            verb: "list".to_owned(),
            description: "List installed skills per agent".to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "agents": { "type": "array", "items": { "type": "string" }, "description": "Restrict to these agent ids" },
                    "global": { "type": "boolean", "default": false, "description": "Inspect the home skills dirs instead of the project" }
                }
            }),
            output_data: install_output_schema(),
            exit_codes: pairs(&[("0", "SUCCESS"), ("3", "NOT_FOUND — unknown agent")]),
            examples: pairs(&[
                (
                    "construct skill list",
                    "List project-local installed skills",
                ),
                (
                    "construct skill list --global --json",
                    "List globally installed skills",
                ),
            ]),
            supports_json: true,
            supports_dry_run: false,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct skill delete".to_owned(),
            noun: "skill".to_owned(),
            verb: "delete".to_owned(),
            description: "Delete installed skills from one or more agents (needs --yes off a terminal)".to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "skills": { "type": "array", "items": { "type": "string" }, "description": "Installed skill names to delete (one directory entry each, never a path)" },
                    "agents": { "type": "array", "items": { "type": "string" }, "description": "Agent ids to delete from" },
                    "global": { "type": "boolean", "default": false, "description": "Operate on the home skills dirs instead of the project" },
                    "all": { "type": "boolean", "default": false, "description": "Required to delete across all agents when no skills or agents are given" }
                }
            }),
            output_data: install_output_schema(),
            exit_codes: pairs(&[
                ("0", "SUCCESS — deleted (or planned under --dry-run); a missing skill is not an error"),
                ("1", "DECLINED — the operator answered no at the confirmation prompt"),
                (
                    "2",
                    "MISSING_ARGUMENT / INVALID_ARGUMENT — no selection, no --yes off a terminal, or a skill name that is a path",
                ),
                ("3", "NOT_FOUND — unknown agent"),
            ]),
            examples: pairs(&[
                (
                    "construct skill delete --skills foo --agents cursor --yes",
                    "Delete one skill from one agent",
                ),
                (
                    "construct skill delete --all --global --dry-run --json",
                    "Preview deleting every globally installed skill",
                ),
            ]),
            supports_json: true,
            supports_dry_run: true,
            idempotent: true,
            destructive: true,
        },
        CommandSpec {
            name: "construct skill update".to_owned(),
            noun: "skill".to_owned(),
            verb: "update".to_owned(),
            description: "Refresh installed skills from the source (overwrites in place)"
                .to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "source": { "type": "string", "description": "Catalogue source path (default: the local Construct clone)" },
                    "agents": { "type": "array", "items": { "type": "string" }, "description": "Agent ids to refresh (default: detected-installed)" },
                    "skills": { "type": "array", "items": { "type": "string" }, "description": "Skills to refresh (default: all in source)" },
                    "global": { "type": "boolean", "default": false, "description": "Refresh each agent's home skills dir" },
                    "copy": { "type": "boolean", "default": false, "description": "Copy instead of symlink" },
                    "all": { "type": "boolean", "default": false, "description": "Target every known agent" },
                    "refresh": { "type": "boolean", "default": false, "description": "Re-clone a cached remote source before installing" }
                }
            }),
            output_data: install_output_schema(),
            exit_codes: pairs(&[
                ("0", "SUCCESS"),
                ("1", "GENERAL_FAILURE — filesystem error"),
                ("3", "NOT_FOUND — unknown agent, skill, or source"),
                (
                    "5",
                    "CONFLICT — explicit --global into a Home-Manager-managed dir",
                ),
            ]),
            examples: pairs(&[
                (
                    "construct skill update --agents claude-code",
                    "Refresh a single agent's skills",
                ),
                ("construct skill update --all --json", "Refresh every agent"),
            ]),
            supports_json: true,
            supports_dry_run: true,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct agent list".to_owned(),
            noun: "agent".to_owned(),
            verb: "list".to_owned(),
            description: "List every supported agent and its install paths".to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {}
            }),
            output_data: json!({
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "id": { "type": "string" },
                        "display_name": { "type": "string" },
                        "project_path": { "type": "string" },
                        "global_path": { "type": ["string", "null"] },
                        "format": { "type": "string", "enum": ["directory", "flat"] },
                        "installed": { "type": "boolean" },
                        "hm_managed": { "type": "boolean" }
                    }
                }
            }),
            exit_codes: pairs(&[("0", "SUCCESS")]),
            examples: pairs(&[
                ("construct agent list", "List all supported agents"),
                (
                    "construct agent list --json --fields id,global_path",
                    "Just ids and global paths",
                ),
            ]),
            supports_json: true,
            supports_dry_run: false,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct schema".to_owned(),
            noun: String::new(),
            verb: "schema".to_owned(),
            description: "Emit JSON Schema (Draft 2020-12) for the tool or a command".to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "noun": { "type": "string", "description": "Restrict to this noun" },
                    "verb": { "type": "string", "description": "Restrict to this verb under noun" }
                }
            }),
            output_data: json!({ "type": "object", "description": "JSON Schema document" }),
            exit_codes: pairs(&[
                ("0", "SUCCESS"),
                (
                    "2",
                    "INVALID_ARGUMENT — a provider --format given to a command other than schema",
                ),
                (
                    "3",
                    "NOT_FOUND — no command matches the requested noun/verb",
                ),
            ]),
            examples: pairs(&[
                ("construct schema", "Full tool schema"),
                ("construct schema skill sync --json", "Schema for one command"),
                (
                    "construct schema skill list --format openai",
                    "One command as an OpenAI strict function tool",
                ),
            ]),
            supports_json: true,
            supports_dry_run: false,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct describe".to_owned(),
            noun: String::new(),
            verb: "describe".to_owned(),
            description: "Emit the compact capability manifest for agent discovery".to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "noun": { "type": "string", "description": "Restrict to this noun" },
                    "verb": { "type": "string", "description": "Restrict to this verb under noun" }
                }
            }),
            output_data: json!({ "type": "object", "description": "Capability manifest" }),
            exit_codes: pairs(&[
                ("0", "SUCCESS"),
                (
                    "3",
                    "NOT_FOUND — no command matches the requested noun/verb",
                ),
            ]),
            examples: pairs(&[
                ("construct describe", "Capability manifest"),
                ("construct describe --json", "Same, machine-readable"),
            ]),
            supports_json: true,
            supports_dry_run: false,
            idempotent: true,
            destructive: false,
        },
        CommandSpec {
            name: "construct mcp".to_owned(),
            noun: String::new(),
            verb: "mcp".to_owned(),
            description: "Serve every command as an MCP tool over stdio, with lazily loaded schemas"
                .to_owned(),
            parameters: json!({
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "transport": {
                        "type": "string",
                        "enum": ["stdio"],
                        "default": "stdio",
                        "description": "MCP transport; stdio (newline-delimited JSON-RPC) is the only one"
                    }
                }
            }),
            output_data: json!({
                "type": "object",
                "description": "None: stdout carries JSON-RPC 2.0 frames, one per line, until stdin closes"
            }),
            exit_codes: pairs(&[
                ("0", "SUCCESS — stdin closed and the server shut down"),
                ("2", "INVALID_ARGUMENT — unknown transport"),
            ]),
            examples: pairs(&[
                ("construct mcp", "Serve over stdio (what an MCP client launches)"),
                (
                    "construct schema --format mcp --json",
                    "The tool set the server advertises, with full input schemas",
                ),
            ]),
            supports_json: false,
            supports_dry_run: false,
            idempotent: true,
            destructive: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use clap::CommandFactory as _;

    use super::commands;
    use crate::cli::Cli;

    /// Collect every leaf command path (e.g. `construct skill sync`) from a
    /// clap command tree, skipping the auto-generated `help` sub-command.
    fn collect_leaves(cmd: &clap::Command, prefix: &str, out: &mut Vec<String>) {
        let subs: Vec<&clap::Command> = cmd
            .get_subcommands()
            .filter(|c| c.get_name() != "help")
            .collect();
        if subs.is_empty() {
            out.push(prefix.to_owned());
            return;
        }
        for sub in subs {
            let next = format!("{prefix} {}", sub.get_name());
            collect_leaves(sub, &next, out);
        }
    }

    #[test]
    fn manifest_in_sync_with_cli() {
        let root = Cli::command();
        let mut leaves = Vec::new();
        collect_leaves(&root, "construct", &mut leaves);

        let manifest: HashSet<String> = commands().into_iter().map(|c| c.name).collect();
        for leaf in &leaves {
            assert!(
                manifest.contains(leaf),
                "clap command '{leaf}' has no matching manifest entry"
            );
        }
    }

    /// The leaf clap command for a manifest path such as `construct skill add`.
    fn leaf<'a>(root: &'a clap::Command, path: &str) -> &'a clap::Command {
        path.split(' ').skip(1).fold(root, |cmd, name| {
            cmd.find_subcommand(name)
                .unwrap_or_else(|| panic!("no clap command for '{path}'"))
        })
    }

    /// Schema-introspection §5: a manifest parameter is a real flag or
    /// positional of its command (keyed by long name with `_` for `-`, or by
    /// positional id), and every visible command-local argument is documented.
    /// `construct mcp` builds argv from these keys, so drift here would turn
    /// into usage errors on `tools/call`.
    #[test]
    fn manifest_parameters_match_clap_args() {
        let root = crate::cli::command();
        for spec in commands() {
            let cmd = leaf(&root, &spec.name);
            let local: Vec<&clap::Arg> = cmd
                .get_arguments()
                .filter(|a| !a.is_global_set() && a.get_id() != "help" && a.get_id() != "version")
                .collect();
            let props = spec.parameters["properties"]
                .as_object()
                .unwrap_or_else(|| panic!("{}: parameters lack properties", spec.name));
            for key in props.keys() {
                assert!(
                    local
                        .iter()
                        .any(|a| crate::commands::mcp::arg_key(a) == *key),
                    "{}: manifest parameter '{key}' is not a clap argument",
                    spec.name
                );
            }
            for arg in local.iter().filter(|a| !a.is_hide_set()) {
                let key = crate::commands::mcp::arg_key(arg);
                assert!(
                    props.contains_key(&key),
                    "{}: clap argument '{key}' is missing from the manifest",
                    spec.name
                );
            }
        }
    }

    /// CLI Standard §3 and schema-introspection §1: at least two examples per
    /// command, one of them `--json`, in both the manifest and `--help`.
    #[test]
    fn every_command_has_two_examples_one_json() {
        let root = crate::cli::command();
        for spec in commands() {
            assert!(
                spec.examples.len() >= 2,
                "{}: fewer than two examples",
                spec.name
            );
            assert!(
                spec.examples.iter().any(|(c, _)| c.contains("--json")),
                "{}: no --json example in the manifest",
                spec.name
            );
            let help = leaf(&root, &spec.name)
                .get_after_help()
                .map(ToString::to_string)
                .unwrap_or_default();
            let examples = help
                .split_once("Examples:")
                .map(|(_, e)| e)
                .unwrap_or_default();
            let lines: Vec<&str> = examples
                .lines()
                .filter(|l| l.trim_start().starts_with("construct "))
                .collect();
            assert!(
                lines.len() >= 2,
                "{}: fewer than two --help examples",
                spec.name
            );
            assert!(
                lines.iter().any(|l| l.contains("--json")),
                "{}: no --json example in --help",
                spec.name
            );
        }
    }

    #[test]
    fn manifest_names_unique() {
        let names: Vec<String> = commands().into_iter().map(|c| c.name).collect();
        let unique: HashSet<&String> = names.iter().collect();
        assert_eq!(
            names.len(),
            unique.len(),
            "duplicate command names in manifest"
        );
    }
}
