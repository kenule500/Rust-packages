//! Shared helpers for the API-freeze audit acceptance tests.
//!
//! The tests read the committed records and drive the shipped script,
//! scripts/api-surface.js, instead of re-implementing its normalisation. A
//! second implementation would agree with the script only until one of them was
//! edited, and the audit's point is that there is exactly one record of the
//! surface.

// Each test binary compiles this module separately, so a helper used by one
// binary is genuinely unused in the others.
#![allow(dead_code)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

/// The six crates that carry the 1.0 promise.
pub const CRATES: [&str; 6] = [
    "dado-yaml",
    "hookgate",
    "platform-core",
    "quota-ledger",
    "syncforge",
    "wirekit",
];

/// The repository root, derived from Cargo's manifest path rather than from the
/// caller's working directory.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("crate lives at <repo>/crates/<crate>")
        .to_path_buf()
}

/// The absolute path of a repository-relative path.
pub fn path_of(relative: &str) -> PathBuf {
    repo_root().join(relative)
}

/// The contents of a repository-relative text file.
pub fn read(relative: &str) -> String {
    let path = path_of(relative);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// One baseline line per frozen public item, as committed.
pub fn baseline(version: &str, krate: &str) -> Vec<String> {
    read(&format!("api/{version}/{krate}.txt"))
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(str::to_string)
        .collect()
}

/// Run a repository script with node, from the repository root.
pub fn node(script: &str, args: &[&str]) -> Output {
    let root = repo_root();
    assert!(
        root.join(script).is_file(),
        "missing {script} under {}",
        root.display()
    );

    Command::new("node")
        .arg(script)
        .args(args)
        .current_dir(&root)
        .output()
        .unwrap_or_else(|e| panic!("failed to spawn node {script}; is Node on PATH? {e}"))
}

/// Assert a repository script succeeds, quoting its output if it does not.
pub fn assert_node_ok(script: &str, args: &[&str]) {
    let output = node(script, args);
    assert!(
        output.status.success(),
        "node {script} {} failed with {}\nstdout:\n{}",
        args.join(" "),
        output.status,
        output_text(&output)
    );
}

/// The combined stdout and stderr of a completed command.
pub fn output_text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// The parsed api/classification.json.
pub fn classification() -> Value {
    serde_json::from_str(&read("api/classification.json"))
        .expect("api/classification.json is valid JSON")
}

/// The workspace package graph, without dependencies.
pub fn cargo_metadata() -> Value {
    let output = Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(repo_root())
        .output()
        .expect("failed to spawn cargo metadata");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        output_text(&output)
    );
    serde_json::from_slice(&output.stdout).expect("cargo metadata emits JSON")
}

/// One package from cargo metadata.
pub fn package<'a>(metadata: &'a Value, name: &str) -> &'a Value {
    metadata["packages"]
        .as_array()
        .expect("cargo metadata has packages")
        .iter()
        .find(|package| package["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("cargo metadata does not know the package {name}"))
}

/// Whether the pinned nightly toolchain and cargo public-api are installed.
///
/// The stable test matrix in CI installs neither; the api job is where the
/// surface check is enforced. The tests that shell out to the real tool report a
/// skip, and the workflow assertions that do not need a nightly still run.
pub fn public_api_available() -> bool {
    Command::new("cargo")
        .args(["public-api", "--version"])
        .current_dir(repo_root())
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// The text of a level-2 section, from its heading to the next level-2 heading.
pub fn section<'a>(document: &'a str, heading: &str) -> &'a str {
    let marker = format!("## {heading}");
    let start = document
        .find(&marker)
        .unwrap_or_else(|| panic!("missing section {marker}"));
    let rest = &document[start + marker.len()..];
    match rest.find("\n## ") {
        Some(end) => &rest[..end],
        None => rest,
    }
}

/// The backticked names in one Markdown cell, as a sorted set.
pub fn backticked(cell: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut rest = cell;
    while let Some(start) = rest.find('`') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('`') else {
            break;
        };
        let name = after[..end].trim();
        if !name.is_empty() {
            names.insert(name.to_string());
        }
        rest = &after[end + 1..];
    }
    names
}

/// Every Rust source file under crates/*/src.
pub fn crate_sources() -> Vec<PathBuf> {
    let mut files = Vec::new();
    let crates = repo_root().join("crates");
    for entry in fs::read_dir(&crates).expect("read the crates directory") {
        let crate_dir = entry.expect("crates entry").path();
        collect_rs(&crate_dir.join("src"), &mut files);
    }
    files
}

fn collect_rs(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            collect_rs(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
}

/// A fresh scratch directory under target/, relative to the repository root,
/// which the node scripts accept as a --dir argument.
pub fn scratch_dir(label: &str) -> String {
    let relative = format!("target/api-freeze-{label}-{}", std::process::id());
    let absolute = repo_root().join(&relative);
    let _ = fs::remove_dir_all(&absolute);
    fs::create_dir_all(&absolute).expect("create the scratch directory");
    relative
}
