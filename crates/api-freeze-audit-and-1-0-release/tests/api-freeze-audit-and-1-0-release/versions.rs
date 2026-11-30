//! AC-010, AC-011, AC-013: the release version, the metadata it inherits, the
//! pages that repeat it, and the runbook that publishes it.

mod support;

use std::process::Command;

use support::{cargo_metadata, output_text, package, read, repo_root, CRATES};

#[test]
fn ac_010_six_crates_publish_as_1_0_0_with_shared_metadata() {
    let metadata = cargo_metadata();

    for krate in CRATES {
        let pkg = package(&metadata, krate);
        assert_eq!(pkg["version"], "1.0.0", "{krate} is not at 1.0.0");
        assert_eq!(
            pkg["edition"], "2021",
            "{krate} does not inherit edition 2021"
        );
        assert_eq!(
            pkg["rust_version"], "1.87",
            "{krate} does not inherit rust-version 1.87"
        );
        assert_eq!(
            pkg["license"], "MIT OR Apache-2.0",
            "{krate} does not inherit the licence"
        );

        // An internal path dependency without a version requirement cannot be
        // published: crates.io would resolve it against the registry.
        for dependency in pkg["dependencies"].as_array().expect("dependencies") {
            let Some(path) = dependency["path"].as_str() else {
                continue;
            };
            let name = dependency["name"].as_str().expect("dependency name");
            if CRATES.contains(&name) {
                assert_eq!(
                    dependency["req"], "^1.0.0",
                    "{krate} depends on {name} with {}, which cannot be published",
                    dependency["req"]
                );
                assert!(
                    std::path::Path::new(path).is_dir(),
                    "{krate}: the path dependency {name} does not exist at {path}"
                );
            }
        }

        let output = Command::new("cargo")
            .args(["package", "--list", "-p", krate, "--allow-dirty"])
            .current_dir(repo_root())
            .output()
            .expect("failed to spawn cargo package --list");
        assert!(
            output.status.success(),
            "cargo package --list -p {krate} failed: {}",
            output_text(&output)
        );
        assert!(
            !output.stdout.is_empty(),
            "cargo package --list -p {krate} listed no files"
        );
    }
}

#[test]
fn ac_011_every_page_states_the_manifest_version() {
    let metadata = cargo_metadata();
    let index = read("docs/src/crates.md");

    for krate in CRATES {
        let version = package(&metadata, krate)["version"]
            .as_str()
            .expect("version string")
            .to_string();

        // The generated crate index takes its version from the manifest; a stale
        // row would mean the page was edited by hand.
        let row = index
            .lines()
            .find(|line| line.contains(&format!("[`{krate}`]")))
            .unwrap_or_else(|| panic!("docs/src/crates.md has no row for {krate}"));
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        assert_eq!(
            cells[2], version,
            "{krate}: docs/src/crates.md says {} but the manifest says {version}",
            cells[2]
        );

        // The crate README is the page a user reads first. Its install snippets
        // and its status must agree with the manifest, and it may not still
        // advertise 0.1.0 as the version to depend on.
        let readme = read(&format!("crates/{krate}/README.md"));
        let marker = format!("{krate} = {{ version = \"");
        for line in readme.lines().filter(|line| line.contains(&marker)) {
            let start = line.find("version = \"").expect("version") + "version = \"".len();
            let rest = &line[start..];
            let end = rest.find('"').expect("closing quote");
            assert_eq!(
                &rest[..end],
                version,
                "{krate}/README.md pins {} but the manifest declares {version}",
                &rest[..end]
            );
        }
        assert!(
            !readme.contains("0.1.0"),
            "{krate}/README.md still claims 0.1.0"
        );
    }

    assert!(
        read("README.md").contains("at `1.0.0`"),
        "the root README status must state 1.0.0"
    );
}

#[test]
fn ac_013_release_runbook_keeps_publishing_a_human_step() {
    let runbook = read("RELEASING.md");

    assert!(
        runbook.contains("## The 1.0.0 release"),
        "the runbook has no 1.0.0 section"
    );
    assert!(
        runbook.contains("Publish order"),
        "the runbook must state the publish order"
    );
    for krate in CRATES {
        assert!(
            runbook.contains(&format!("{krate}-v1.0.0")),
            "the runbook has no 1.0.0 tag for {krate}"
        );
    }
    assert!(
        runbook.contains("does not hold one"),
        "the runbook must state that the repository holds no publish token"
    );
    assert!(
        runbook.contains("run by a person"),
        "the runbook must state that push, tag, and publish are human steps"
    );

    // Nothing in CI may publish, push, or read a credential: the runbook is the
    // only path, and it is manual.
    let ci = read(".github/workflows/ci.yml");
    for forbidden in [
        "cargo publish",
        "secrets.",
        "CARGO_REGISTRY_TOKEN",
        "git push",
        "crates.io/api",
    ] {
        assert!(
            !ci.contains(forbidden),
            "CI must not reference {}: publishing is a human step",
            forbidden
        );
    }
}
