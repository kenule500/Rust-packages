//! AC-001..AC-009: the 0.1.0 to 1.0.0 migration guide, its rendered page, and
//! the READMEs that point at it. Every assertion is against a committed
//! artifact: the guide itself, the baselines under api/, the docs book, or the
//! crate READMEs. Nothing here re-implements the numbers; they are recomputed
//! from the files the guide cites.

#[path = "../api-freeze-audit-and-1-0-release/support.rs"]
mod support;

use support::{baseline, path_of, read, CRATES};

/// The order the guide must present: dependency order, not alphabetical.
const DEPENDENCY_ORDER: [&str; 6] = [
    "dado-yaml",
    "wirekit",
    "platform-core",
    "quota-ledger",
    "hookgate",
    "syncforge",
];

/// The seventeen provider features wirekit ships beside `native-tls`.
const PROVIDER_FEATURES: [&str; 17] = [
    "noaa",
    "twilio",
    "sendgrid",
    "slack",
    "google-oauth",
    "meta",
    "angi",
    "google-lsa",
    "sage-intacct",
    "eagleview",
    "quickbooks",
    "accuweather",
    "lob",
    "pagerduty",
    "deepgram",
    "yelp",
    "klarna",
];

fn guide() -> String {
    read("MIGRATING.md")
}

fn index_of(haystack: &str, needle: &str) -> usize {
    haystack
        .find(needle)
        .unwrap_or_else(|| panic!("the guide does not contain {needle:?}"))
}

fn in_order(haystack: &str, needles: &[&str]) {
    let mut previous = 0;
    for needle in needles {
        let at = index_of(haystack, needle);
        assert!(
            at > previous,
            "{needle:?} is out of order: found at {at}, expected after {previous}"
        );
        previous = at;
    }
}

/// `8305` renders as the guide writes it: `8,305`.
fn with_thousands(value: usize) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[test]
fn ac_001_guide_opens_with_scope_and_both_dependency_forms() {
    let guide = guide();

    assert!(
        guide.starts_with("# Migrating from 0.x to 1.0"),
        "the guide must open with its title, not a preamble"
    );
    assert!(
        guide.contains("0.1.0") && guide.contains("1.0.0"),
        "the scope line must name both the old and the new version"
    );

    // The three dependency forms: a checkout of this repository, the
    // repository at a tracked commit, and the registry once published.
    for krate in CRATES {
        assert!(
            guide.contains(&format!(
                r#"{krate} = {{ path = "../Rust-packages/crates/{krate}"#
            )),
            "{krate} has no path stanza"
        );
    }
    assert!(
        guide.contains(r#"git = "https://github.com/kenule500/Rust-packages", branch = "main""#),
        "the guide has no git dependency form"
    );
    assert!(
        guide.contains(r#"version = "1.0""#),
        "the guide has no registry dependency form"
    );

    // The seven steps are the reading order, and they must be sequential.
    for step in 1..=7 {
        assert!(
            guide.contains(&format!("## Step {step} —")),
            "the guide has no step {step}"
        );
    }
    in_order(
        &guide,
        &[
            "## Step 1 —",
            "## Step 2 —",
            "## Step 3 —",
            "## Step 4 —",
            "## Step 5 —",
            "## Step 6 —",
            "## Step 7 —",
        ],
    );
}

#[test]
fn ac_002_every_crate_has_a_section_in_dependency_order() {
    let guide = guide();

    let headings: Vec<String> = DEPENDENCY_ORDER
        .iter()
        .map(|krate| format!("### `{krate}` 1.0.0"))
        .collect();
    let refs: Vec<&str> = headings.iter().map(String::as_str).collect();
    in_order(&guide, &refs);

    for (position, krate) in DEPENDENCY_ORDER.iter().enumerate() {
        let start = index_of(&guide, &format!("### `{krate}` 1.0.0"));
        let next = DEPENDENCY_ORDER
            .iter()
            .skip(position + 1)
            .filter_map(|other| guide.find(&format!("### `{other}` 1.0.0")))
            .min()
            .unwrap_or(guide.len());
        let section = &guide[start..next];

        assert!(
            section.contains(&format!("crates/{krate}/CHANGELOG.md")),
            "the {krate} section does not link its changelog"
        );
        assert!(
            section.contains("1.0.0"),
            "the {krate} section does not state its version"
        );
    }
}

#[test]
fn ac_003_twelve_enums_carry_module_paths_and_a_wildcard_arm() {
    let guide = guide();
    let classification: serde_json::Value =
        serde_json::from_str(&read("api/classification.json")).expect("classification.json parses");
    let items = classification["items"]
        .as_array()
        .expect("classification.json has an items array");

    assert_eq!(items.len(), 12, "the guide documents twelve enums");
    assert!(
        guide.contains("twelve `#[non_exhaustive]` enums"),
        "the guide must say how many enums there are"
    );

    for item in items {
        assert_eq!(
            item["classification"], "non_exhaustive",
            "the classification record is not non_exhaustive"
        );
        let path = item["item"]
            .as_str()
            .expect("the record names the item")
            .strip_prefix("pub enum ")
            .expect("the record is an enum declaration");
        let (module_path, name) = path
            .rsplit_once("::")
            .expect("the record carries a fully qualified path");

        assert!(
            module_path.starts_with("wirekit::"),
            "unexpected module path {module_path}"
        );
        assert!(
            guide.contains(&format!("| `wirekit` | `{module_path}` | `{name}` |")),
            "the guide has no table row for {module_path}::{name}"
        );
    }

    // The rewrite a reader has to make, and the compiler error that teaches it.
    assert!(
        guide.contains("_ => fallback()"),
        "the guide shows no wildcard arm"
    );
    assert!(
        guide.contains("E0004"),
        "the guide never names the error a missing wildcard arm produces"
    );
    assert!(
        guide.contains("#[non_exhaustive]"),
        "the guide never explains the attribute itself"
    );
}

#[test]
fn ac_004_feature_table_matches_the_frozen_feature_set() {
    let guide = guide();
    let step4 = &guide[index_of(&guide, "## Step 4 —")..];

    assert!(
        step4.contains("| `dado-yaml` | none | `yaml`, `diag`, `graph`, `emit`, `glob` |"),
        "the dado-yaml feature row is missing or wrong"
    );
    assert!(
        step4.contains("| `platform-core` | `registry`, `memory` | `registry`, `memory` |"),
        "the platform-core default features are wrong"
    );
    assert!(
        step4.contains("| `quota-ledger` | none | `postgres`, `redis` |"),
        "the quota-ledger feature row is missing or wrong"
    );
    assert!(
        step4.contains("| `hookgate` | `presets` | `presets` |"),
        "the hookgate default feature is wrong"
    );
    assert!(
        step4.contains("| `syncforge` | none | none |"),
        "the syncforge feature row is missing or wrong"
    );
    assert!(
        step4.contains("`native-tls`"),
        "the wirekit row does not mention native-tls"
    );

    for provider in PROVIDER_FEATURES {
        assert!(
            step4.contains(&format!("`{provider}`")),
            "the wirekit row omits the {provider} feature"
        );
    }
}

#[test]
fn ac_005_docs_page_includes_the_root_guide_and_summary_lists_it() {
    let guide = guide();
    let page = read("docs/src/migrating.md");

    assert!(
        page.contains("{{#include ../../MIGRATING.md}}"),
        "the page does not include the root guide"
    );
    let included = std::fs::read_to_string(path_of("docs/src/../../MIGRATING.md"))
        .expect("the include target resolves to the root guide");
    assert_eq!(
        included, guide,
        "the rendered page would not be the same bytes as MIGRATING.md"
    );

    assert!(
        read("docs/src/SUMMARY.md").contains("[Migrating from 0.x to 1.0](migrating.md)"),
        "SUMMARY.md does not list the migrating page"
    );

    let upgrading = read("docs/src/upgrading.md");
    assert!(
        upgrading.contains("blob/main/MIGRATING.md"),
        "upgrading.md does not link the canonical guide"
    );
    assert!(
        upgrading.contains("(migrating.md)"),
        "upgrading.md does not link the rendered page"
    );
    assert!(
        !upgrading.contains("## Checklist for an upgrade"),
        "upgrading.md still restates the procedure checklist"
    );
}

#[test]
fn ac_006_readmes_link_the_guide_and_never_pin_0_1_0() {
    assert!(
        read("README.md").contains("[`MIGRATING.md`](MIGRATING.md)"),
        "the root README does not link the guide"
    );

    for krate in CRATES {
        let readme = read(&format!("crates/{krate}/README.md"));

        assert!(
            readme.contains("## Upgrading"),
            "{krate}/README.md has no Upgrading section"
        );
        assert!(
            readme.contains("blob/main/MIGRATING.md"),
            "{krate}/README.md does not link the guide"
        );
        assert!(
            readme.contains(&format!("blob/main/crates/{krate}/CHANGELOG.md")),
            "{krate}/README.md does not link its changelog"
        );
        assert!(
            !readme.contains("0.1.0"),
            "{krate}/README.md still claims 0.1.0 as the version to depend on"
        );
    }
}

#[test]
fn ac_007_counts_in_the_guide_match_the_committed_baselines() {
    let guide = guide();

    let expected = [
        ("dado-yaml", 252_usize),
        ("wirekit", 8_305),
        ("platform-core", 331),
        ("quota-ledger", 695),
        ("hookgate", 673),
        ("syncforge", 624),
    ];

    let mut total = 0;
    for (krate, count) in expected {
        let frozen = baseline("1.0.0", krate);
        assert_eq!(
            frozen.len(),
            count,
            "api/1.0.0/{krate}.txt no longer holds {count} items"
        );
        assert_eq!(
            baseline("0.1.0", krate).len(),
            frozen.len(),
            "the 0.1.0 and 1.0.0 baselines for {krate} differ in size"
        );
        total += frozen.len();

        let shown = with_thousands(count);
        assert!(
            guide.contains(&format!("{shown} items")),
            "the guide does not state {shown} items for {krate}"
        );
    }

    assert_eq!(total, 10_880, "the baselines no longer total 10,880 items");
    assert!(
        guide.contains("10,880 items"),
        "the guide does not state the 10,880 item total"
    );

    // The only difference between the two surfaces is the attribute added to
    // twelve enums: twelve lines replaced, nothing else.
    let mut removed = 0;
    let mut added = 0;
    for krate in CRATES {
        let old = baseline("0.1.0", krate);
        let new = baseline("1.0.0", krate);
        removed += old.iter().filter(|line| !new.contains(line)).count();
        added += new.iter().filter(|line| !old.contains(line)).count();
    }
    assert_eq!(removed, 12, "more than the twelve enums changed");
    assert_eq!(added, 12, "more than the twelve enums changed");
    assert!(
        guide.contains("12 removed and 12 added"),
        "the guide does not state the twelve-line rewrite"
    );
}

#[test]
fn ac_008_checklist_names_the_four_commands_with_expectations() {
    let guide = guide();
    let step7 = &guide[index_of(&guide, "## Step 7 —")..];

    in_order(
        step7,
        &[
            "rustc --version",
            "cargo build",
            "cargo tree -i platform-core",
            "cargo test",
        ],
    );

    for expectation in [
        "Expect 1.87.0 or newer",
        "Expect success",
        "Expect a single platform-core 1.0.0",
        "Expect your suite to pass",
    ] {
        assert!(
            step7.contains(expectation),
            "the checklist does not state the expected result {expectation}"
        );
    }
    assert!(
        step7.contains("E0004"),
        "the checklist does not explain the failure a missing wildcard arm causes"
    );
    assert!(
        step7.contains("rg 'KlarnaRegion"),
        "the checklist does not offer the search for the twelve types"
    );
}

#[test]
fn ac_009_examples_contain_no_secret_shaped_literal() {
    let guide = guide();

    for forbidden in [
        "sk-",
        "AKIA",
        "BEGIN PRIVATE KEY",
        "BEGIN RSA PRIVATE KEY",
        "Bearer ",
        "password = \"",
    ] {
        assert!(
            !guide.contains(forbidden),
            "the guide contains the secret shape {forbidden:?}"
        );
    }

    // A placeholder is short; a real credential is not. Scan the code blocks,
    // and count them so the scan cannot pass by finding nothing to scan.
    let mut blocks = 0;
    let mut in_block = false;
    for line in guide.lines() {
        if line.trim_start().starts_with("```") {
            if !in_block {
                blocks += 1;
            }
            in_block = !in_block;
            continue;
        }
        if !in_block {
            continue;
        }
        for token in line.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '-'))
        {
            assert!(
                token.len() < 32,
                "a credential-shaped literal sits in a code block: {token}"
            );
        }
    }
    assert!(blocks > 0, "the guide has no code blocks to inspect");
}
