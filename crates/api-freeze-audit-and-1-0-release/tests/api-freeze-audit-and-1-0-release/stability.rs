//! AC-004..AC-006: the stability policy names what is frozen and what is not,
//! states the MSRV floor and the rule for raising it, and states the additive
//! feature policy that the manifests actually implement.

mod support;

use support::{backticked, cargo_metadata, package, read, section, CRATES};

#[test]
fn ac_004_stability_contract_names_frozen_and_unfrozen_surface_per_crate() {
    let doc = read("STABILITY.md");

    assert!(
        doc.contains("api/1.0.0/"),
        "the contract must name the frozen baselines"
    );
    assert!(
        doc.contains("Nothing outside those files is frozen"),
        "the contract must say what is explicitly not frozen"
    );
    for heading in [
        "What 1.0 freezes",
        "What semver covers",
        "Error codes",
        "Features",
        "Experimental items",
        "How the freeze is enforced",
        "What is not covered",
    ] {
        assert!(
            doc.contains(&format!("## {heading}")),
            "STABILITY.md has no {heading} section"
        );
    }

    // The feature table is the per-crate half of the promise: one row for each of
    // the six crates that carry it.
    let features = section(&doc, "Features");
    for krate in CRATES {
        let prefix = format!("| `{krate}` |");
        assert!(
            features.lines().any(|line| line.starts_with(&prefix)),
            "the feature table has no row for {krate}"
        );
    }
}

#[test]
fn ac_005_stability_states_the_1_87_msrv_floor_and_raise_rule() {
    let doc = read("STABILITY.md");

    assert!(
        doc.contains("1.87"),
        "the contract must state the 1.87 floor"
    );
    assert!(
        doc.contains("Raising the MSRV floor"),
        "the semver table must cover raising the MSRV"
    );
    assert!(
        doc.contains("minor, with a changelog entry"),
        "raising the MSRV must be a minor release with a changelog entry"
    );

    // The stated floor is the floor the workspace builds with, not a number that
    // happens to appear in prose.
    let metadata = cargo_metadata();
    for krate in CRATES {
        assert_eq!(
            package(&metadata, krate)["rust_version"],
            "1.87",
            "{krate} does not inherit rust-version 1.87"
        );
    }
}

#[test]
fn ac_006_stability_states_the_additive_feature_policy() {
    let doc = read("STABILITY.md");
    assert!(
        doc.contains("Features are additive (CON-204)"),
        "the contract must name the additive feature rule"
    );
    assert!(
        doc.contains("enabling one never enables another"),
        "the contract must state the additive rule plainly"
    );

    let features = section(&doc, "Features");
    let documented_everywhere = backticked(features);
    let metadata = cargo_metadata();

    for krate in CRATES {
        let prefix = format!("| `{krate}` |");
        let row = features
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap_or_else(|| panic!("the feature table has no row for {krate}"));
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let documented_default = backticked(cells[2]);
        let documented_row = backticked(cells[3]);

        let declared = package(&metadata, krate)["features"]
            .as_object()
            .unwrap_or_else(|| panic!("{krate} has no features table"))
            .clone();
        let declared_default = declared
            .get("default")
            .and_then(|value| value.as_array())
            .map(|names| {
                names
                    .iter()
                    .filter_map(|name| name.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let declared_features: std::collections::BTreeSet<String> = declared
            .keys()
            .filter(|name| *name != "default")
            .cloned()
            .collect();

        assert_eq!(
            documented_default, declared_default,
            "{krate}: STABILITY.md and Cargo.toml disagree on the default set"
        );
        assert!(
            documented_row.is_subset(&declared_features),
            "{krate}: STABILITY.md lists a feature the manifest does not declare"
        );
        assert!(
            declared_features.is_subset(&documented_everywhere),
            "{krate}: STABILITY.md does not name {:?}",
            declared_features
                .difference(&documented_everywhere)
                .collect::<Vec<_>>()
        );
    }
}
