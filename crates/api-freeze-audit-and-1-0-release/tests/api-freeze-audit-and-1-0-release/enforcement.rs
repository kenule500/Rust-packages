//! AC-007..AC-009: the surface check fails on an undocumented change, a
//! regenerated baseline is a readable one-line-per-item diff that passes, and the
//! CI job that runs it needs no credential and fits the time budget.
//!
//! The two tests that invoke cargo public-api report a skip when the pinned
//! nightly toolchain is not installed (the stable test matrix does not install
//! it; the api job does). The workflow assertions always run.

mod support;

use std::fs;
use std::time::Instant;

use support::{node, output_text, path_of, public_api_available, read, scratch_dir};

/// The api job, from its name to the next job at the same indentation.
fn api_job() -> String {
    let ci = read(".github/workflows/ci.yml");
    let mut inside = false;
    let mut job = Vec::new();
    for line in ci.lines() {
        if !inside {
            if line == "  api:" {
                inside = true;
            }
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("    ") && line.ends_with(':') {
            break;
        }
        job.push(line);
    }
    assert!(!job.is_empty(), "ci.yml has no api job");
    job.join(
        "
",
    )
}

#[test]
fn ac_007_check_rejects_an_undocumented_surface_change() {
    if !public_api_available() {
        eprintln!(
            "skipped: the pinned nightly toolchain and cargo-public-api are not installed;              the api CI job enforces this check"
        );
        return;
    }

    let dir = scratch_dir("ac007");
    let update = node(
        "scripts/api-surface.js",
        &["--update", "--crate", "dado-yaml", "--dir", &dir],
    );
    assert!(
        update.status.success(),
        "the update mode failed: {}",
        output_text(&update)
    );

    // Delete one frozen item from the scratch baseline and ask the check mode to
    // accept it. A check that cannot fail is not a check.
    let file = path_of(&format!("{dir}/dado-yaml.txt"));
    let regenerated = fs::read_to_string(&file).expect("read the regenerated baseline");
    let mut lines: Vec<&str> = regenerated.lines().collect();
    let removed = lines.remove(0).to_string();
    fs::write(&file, lines.join("\n")).expect("write the mutated baseline");

    let check = node(
        "scripts/api-surface.js",
        &["--check", "--dir", &dir, "--crate", "dado-yaml"],
    );
    let text = output_text(&check);
    assert!(
        !check.status.success(),
        "the check accepted a baseline with {removed} deleted"
    );
    assert!(
        text.contains("dado-yaml"),
        "the failure does not name the crate: {text}"
    );
    let item = removed.rsplit("::").next().expect("an item path");
    assert!(
        text.contains(item),
        "the failure does not name the item {item}: {text}"
    );
    assert!(
        text.contains("--update"),
        "the failure does not name the command that regenerates the baseline: {text}"
    );

    let _ = fs::remove_dir_all(path_of(&dir));
}

#[test]
fn ac_008_regenerated_baseline_passes_and_diffs_by_line() {
    if !public_api_available() {
        eprintln!(
            "skipped: the pinned nightly toolchain and cargo-public-api are not installed;              the api CI job enforces this check"
        );
        return;
    }

    let dir = scratch_dir("ac008");
    let update = node(
        "scripts/api-surface.js",
        &["--update", "--crate", "dado-yaml", "--dir", &dir],
    );
    assert!(
        update.status.success(),
        "the update mode failed: {}",
        output_text(&update)
    );

    // 1. A regenerated baseline is byte-for-byte the committed one, so a change
    //    to it always shows up as a reviewable line diff.
    let generated = fs::read_to_string(path_of(&format!("{dir}/dado-yaml.txt")))
        .expect("read the regenerated baseline")
        .replace("\r\n", "\n");
    let committed = read("api/1.0.0/dado-yaml.txt").replace("\r\n", "\n");
    assert_eq!(
        generated.trim_end(),
        committed.trim_end(),
        "the regenerated baseline differs from the committed one"
    );

    // 2. Every line is one item, and the file has no blank or banner lines to
    //    hide an addition in.
    assert!(committed.lines().count() > 100);
    for line in committed.lines() {
        assert!(!line.trim().is_empty(), "a baseline line is blank");
        assert!(
            !line.starts_with(char::is_whitespace),
            "a baseline line is indented, so one item spans several lines: {line}"
        );
    }

    // 3. The regenerated copy passes the check against itself.
    let check = node(
        "scripts/api-surface.js",
        &["--check", "--dir", &dir, "--crate", "dado-yaml"],
    );
    assert!(
        check.status.success(),
        "the regenerated baseline does not pass its own check: {}",
        output_text(&check)
    );

    // 4. The inventory page regenerates deterministically too.
    let inventory = node("scripts/api-surface.js", &["--inventory", "--check"]);
    assert!(
        inventory.status.success(),
        "the inventory page is stale: {}",
        output_text(&inventory)
    );

    let _ = fs::remove_dir_all(path_of(&dir));
}

#[test]
fn ac_009_api_job_needs_no_credentials_and_fits_the_budget() {
    let job = api_job();

    for forbidden in [
        "secrets.",
        "CARGO_REGISTRY_TOKEN",
        "cargo publish",
        "git push",
    ] {
        assert!(
            !job.contains(forbidden),
            "the api job must need no credential and publish nothing: found {forbidden}"
        );
    }
    assert!(
        job.contains("timeout-minutes: 10"),
        "the api job must declare its own time budget"
    );
    assert!(
        job.contains("node scripts/api-surface.js"),
        "the api job must run the surface check"
    );
    assert!(
        job.contains("nightly-"),
        "the api job must pin the toolchain"
    );
    assert!(
        !job.contains("nightly-*"),
        "the api job must pin a dated nightly, not a moving one"
    );

    if !public_api_available() {
        eprintln!(
            "skipped the timed run: the pinned nightly toolchain and cargo-public-api are not installed"
        );
        return;
    }
    let start = Instant::now();
    let check = node("scripts/api-surface.js", &["--crate", "dado-yaml"]);
    let elapsed = start.elapsed();
    assert!(
        check.status.success(),
        "the surface check failed: {}",
        output_text(&check)
    );
    assert!(
        elapsed.as_secs() < 300,
        "the surface check took {elapsed:?}, over the five-minute budget"
    );
}
