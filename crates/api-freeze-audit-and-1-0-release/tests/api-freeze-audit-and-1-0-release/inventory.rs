//! AC-001..AC-003 and AC-012: the audit records the surface, the decisions, and
//! the migration path, and those three cannot drift apart.
//!
//! The page is regenerated from api/classification.json and the baselines, so the
//! tests ask the shipped script whether the committed page is what a fresh run
//! produces, then hold the decisions to the baselines they claim to describe.

mod support;

use support::{assert_node_ok, baseline, classification, public_api_available, read, CRATES};

struct Record {
    krate: String,
    item: String,
    classification: String,
    rationale: String,
}

fn records() -> Vec<Record> {
    let parsed = classification();
    assert_eq!(
        parsed["default"], "keep",
        "an item with no record must default to keep"
    );

    parsed["items"]
        .as_array()
        .expect("api/classification.json has an items array")
        .iter()
        .map(|item| Record {
            krate: item["crate"].as_str().expect("crate").to_string(),
            item: item["item"].as_str().expect("item").to_string(),
            classification: item["classification"]
                .as_str()
                .expect("classification")
                .to_string(),
            rationale: item["rationale"].as_str().expect("rationale").to_string(),
        })
        .collect()
}

fn item_name(item: &str) -> &str {
    item.rsplit("::").next().expect("an item path has a name")
}

fn module_of(item: &str) -> &str {
    let segments: Vec<&str> = item.split("::").collect();
    assert!(segments.len() >= 2, "{item} has no module path");
    segments[segments.len() - 2]
}

#[test]
fn ac_001_inventory_counts_match_the_committed_baselines() {
    // 1. The committed page is exactly what a fresh generation produces. The
    //    regeneration reads the nightly public-api output, so the stable test
    //    matrix reports the skip and the api job enforces this instead.
    if public_api_available() {
        assert_node_ok("scripts/api-surface.js", &["--inventory", "--check"]);
    } else {
        eprintln!(
            "skipped the page freshness check: the pinned nightly toolchain and              cargo-public-api are not installed; the api CI job enforces it"
        );
    }

    let page = read("docs/src/api-freeze-inventory.md");
    let records = records();

    // 2. The per-crate row states the real number of frozen items and the real
    //    number of exceptions, counted from the baselines and the decisions.
    for krate in CRATES {
        let frozen = baseline("1.0.0", krate);
        let count = |classification: &str| {
            records
                .iter()
                .filter(|record| record.krate == krate && record.classification == classification)
                .count()
        };
        let expected = format!(
            "| <code>{krate}</code> | {} | {} | {} | {} |",
            frozen.len(),
            count("non_exhaustive"),
            count("experimental"),
            count("remove")
        );
        assert!(
            page.contains(&expected),
            "the inventory must state the measured counts: {expected}"
        );
    }

    // 3. Every decision names an in-scope crate, an item that existed in 0.1.0,
    //    a legal classification, a reason, and a line on the page.
    for record in &records {
        assert!(
            CRATES.contains(&record.krate.as_str()),
            "{} is outside the six in-scope crates",
            record.krate
        );
        assert!(
            !record.rationale.trim().is_empty(),
            "{} has no rationale",
            record.item
        );
        assert!(
            ["keep", "non_exhaustive", "experimental", "remove"]
                .contains(&record.classification.as_str()),
            "{} has the unknown classification {}",
            record.item,
            record.classification
        );
        assert!(
            page.contains(&format!("<code>{}</code>", record.item)),
            "the inventory page omits the decision for {}",
            record.item
        );
        assert!(
            baseline("0.1.0", &record.krate).contains(&record.item),
            "{} is recorded but was never in the 0.1.0 surface",
            record.item
        );
    }
}

#[test]
fn ac_002_no_item_disappears_without_a_recorded_decision() {
    let upgrading = read("docs/src/upgrading.md");
    let records = records();

    assert!(
        upgrading.contains("removed nothing"),
        "the migration page must state what the audit removed"
    );

    // Every recorded removal is gone from the frozen surface, existed before, and
    // is named where a 0.x user looks.
    for record in records
        .iter()
        .filter(|record| record.classification == "remove")
    {
        assert!(
            !baseline("1.0.0", &record.krate).contains(&record.item),
            "{} is recorded as removed but is still frozen",
            record.item
        );
        assert!(
            baseline("0.1.0", &record.krate).contains(&record.item),
            "{} is recorded as removed but never existed",
            record.item
        );
        assert!(
            upgrading.contains(item_name(&record.item)),
            "the migration page does not name the removed item {}",
            record.item
        );
    }

    // Nothing may vanish from a baseline quietly. The only rewrite the audit
    // allows is the recorded non_exhaustive attribute.
    for krate in CRATES {
        let old = baseline("0.1.0", krate);
        let new = baseline("1.0.0", krate);
        for line in old.iter().filter(|line| !new.contains(line)) {
            let rewritten = format!("#[non_exhaustive] {line}");
            let recorded = records.iter().any(|record| {
                record.krate == krate
                    && &record.item == line
                    && record.classification == "non_exhaustive"
            });
            assert!(
                new.contains(&rewritten) && recorded,
                "{krate} lost {line} without a recorded decision"
            );
            assert!(
                upgrading.contains(item_name(line)),
                "the migration page does not name {}",
                item_name(line)
            );
        }
    }
}

#[test]
fn ac_003_non_exhaustive_enums_carry_the_attribute_and_a_wildcard_note() {
    let upgrading = read("docs/src/upgrading.md");
    let frozen = baseline("1.0.0", "wirekit");
    let mut checked = 0;

    for record in records()
        .iter()
        .filter(|record| record.classification == "non_exhaustive")
    {
        checked += 1;
        let name = item_name(&record.item);
        let module = module_of(&record.item);
        let source = read(&format!("crates/wirekit/src/{module}.rs"));

        // The attribute is what makes the promise true; the classification alone
        // is a claim about the code.
        let needle = format!("pub enum {name}");
        let index = source
            .find(&needle)
            .unwrap_or_else(|| panic!("{module}.rs does not declare {needle}"));
        let mut start = index.saturating_sub(160);
        while !source.is_char_boundary(start) {
            start -= 1;
        }
        assert!(
            source[start..index].contains("#[non_exhaustive]"),
            "{module}::{name} is recorded non_exhaustive but the attribute is missing"
        );

        assert!(
            frozen.contains(&format!(
                "#[non_exhaustive] pub enum wirekit::{module}::{name}"
            )),
            "the 1.0.0 baseline does not freeze {module}::{name} as non_exhaustive"
        );
        assert!(
            upgrading.contains(name),
            "the migration page does not name {name}"
        );
    }

    assert_eq!(
        checked, 12,
        "the audit recorded twelve non_exhaustive wirekit enums"
    );
    assert!(
        upgrading.contains("wildcard arm"),
        "the migration page must tell consumers to add a wildcard arm"
    );
    assert!(
        upgrading.contains("_ =>"),
        "the migration page must show the wildcard arm"
    );
}

#[test]
fn ac_012_migration_page_covers_every_breaking_change() {
    let upgrading = read("docs/src/upgrading.md");
    let records = records();
    let mut rewritten = 0;

    for krate in CRATES {
        let old = baseline("0.1.0", krate);
        let new = baseline("1.0.0", krate);

        for line in old.iter().filter(|line| !new.contains(line)) {
            let record = records
                .iter()
                .find(|record| record.krate == krate && &record.item == line)
                .unwrap_or_else(|| {
                    panic!("{krate}: {line} changed with no entry in api/classification.json")
                });
            assert!(
                upgrading.contains(item_name(line)),
                "{krate}: the migration page does not list {}",
                item_name(line)
            );
            if record.classification == "non_exhaustive" {
                assert!(
                    new.contains(&format!("#[non_exhaustive] {line}")),
                    "{krate}: {line} is recorded non_exhaustive but the baseline was not regenerated"
                );
                rewritten += 1;
            }
        }

        let added: Vec<&String> = new.iter().filter(|line| !old.contains(line)).collect();
        for line in added {
            assert!(
                line.starts_with("#[non_exhaustive] "),
                "{krate}: unexplained surface addition {line}"
            );
        }
    }

    assert_eq!(
        rewritten, 12,
        "the 0.1.0 to 1.0.0 diff must be the twelve non_exhaustive enums and nothing else"
    );
}
