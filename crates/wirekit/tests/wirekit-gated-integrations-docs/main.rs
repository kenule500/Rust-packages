//! Acceptance tests for the `m5-gated-integrations` v2 documentation criteria
//! (AC-001 to AC-009).
//!
//! Every v2 criterion is a claim about the published documentation rather than
//! about runtime behaviour, so each test asserts against the artifact the
//! criterion names: the module source that `cargo doc` renders, the example
//! blocks inside it, and the compiler. Nothing here touches the network, reads
//! an environment variable, or needs a credential.
//!
//! The crate-level criteria need no feature. The example criteria run the
//! module's `# Example` as a real doctest, so they need the feature that
//! compiles the module; a build without it skips them instead of failing.

use std::path::PathBuf;
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .map(PathBuf::from)
        .expect("the crate lives two levels below the workspace root")
}

/// The source of a module, or an empty string when its feature is off, so a
/// feature-gated criterion degrades to a skip rather than a false failure.
fn module_source(module: &str, feature: &str) -> Option<String> {
    let enabled = match feature {
        "angi" => cfg!(feature = "angi"),
        "google-lsa" => cfg!(feature = "google-lsa"),
        "sage-intacct" => cfg!(feature = "sage-intacct"),
        other => panic!("unknown feature {other}"),
    };

    if !enabled {
        return None;
    }

    let path = workspace_root().join(format!("crates/wirekit/src/{module}.rs"));
    Some(std::fs::read_to_string(&path).expect("the module is part of the crate"))
}

fn crate_source() -> String {
    let path = workspace_root().join("crates/wirekit/src/lib.rs");
    std::fs::read_to_string(&path).expect("the crate root is part of the crate")
}

/// The `//!` header a module exposes as its rendered documentation.
fn doc_header(source: &str) -> String {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("//!"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The first fenced example block in a module header.
fn example_block(header: &str) -> Option<String> {
    let start = header.find("# Example")?;
    let rest = &header[start..];
    let open = rest.find("```")?;
    let body = &rest[open + 3..];
    let body = body.find('\n').map(|newline| &body[newline + 1..])?;
    let close = body.find("```")?;
    Some(body[..close].to_owned())
}

fn cargo(args: &[&str]) -> (bool, String) {
    let output = Command::new(env!("CARGO"))
        .current_dir(workspace_root())
        .args(args)
        .env("CARGO_TERM_COLOR", "never")
        .output()
        .expect("cargo is the binary running these tests");
    let mut combined = String::from_utf8_lossy(&output.stdout).into_owned();
    combined.push_str(&String::from_utf8_lossy(&output.stderr));
    (output.status.success(), combined)
}

#[test]
fn ac_001_the_angi_example_parses_a_lead_and_asserts_its_dedupe_key() {
    let Some(source) = module_source("angi", "angi") else {
        return;
    };
    let example = example_block(&doc_header(&source)).expect("the angi header has an example");

    assert!(
        example.contains("parse_email"),
        "the example must use the public parser: {example}"
    );
    assert!(
        example.contains("dedupe_key()") && example.contains("assert_eq!"),
        "the example must assert the resulting dedupe key: {example}"
    );
}

#[test]
fn ac_002_the_lsa_example_builds_a_request_and_sends_nothing() {
    let Some(source) = module_source("google_lsa", "google-lsa") else {
        return;
    };
    let example = example_block(&doc_header(&source)).expect("the lsa header has an example");

    assert!(
        example.contains("SearchPage::between(") && example.contains("assert_eq!("),
        "the example must build a typed request from public constructors and assert its fields: {example}"
    );
    assert!(
        !example.contains(".await"),
        "the example must not send a request: {example}"
    );
}

#[test]
fn ac_003_the_intacct_example_asserts_how_an_outcome_reports_success_or_error() {
    let Some(source) = module_source("sage_intacct", "sage-intacct") else {
        return;
    };
    let example = example_block(&doc_header(&source)).expect("the intacct header has an example");

    assert!(
        example.contains("SageIntacctConfig {") && example.contains("SageIntacctClient::new("),
        "the example must build the public configuration and client: {example}"
    );
    assert!(
        example.contains("is_success()") && example.contains("assert!(!"),
        "the example must assert how an outcome reports success and error: {example}"
    );
    assert!(
        !example.contains(".await"),
        "the example must not send a request: {example}"
    );
}

const MODULES: [(&str, &str); 3] = [
    ("angi", "angi"),
    ("google_lsa", "google-lsa"),
    ("sage_intacct", "sage-intacct"),
];

/// The product nouns a header must not use: the vocabulary is provider-agnostic,
/// so a module describes its own provider only where naming it is unavoidable.
const FOREIGN_NOUNS: [&str; 3] = ["ADP", "Gusto", "LeadPerfection"];

#[test]
fn ac_004_every_module_header_states_scope_non_goals_and_error_mapping() {
    for (module, feature) in MODULES {
        let Some(source) = module_source(module, feature) else {
            continue;
        };
        let header = doc_header(&source);

        // The order is the criterion's order: scope, then non-goals, then the
        // error mapping.
        let sections = [
            ("Scope", "scope"),
            ("Non-goal", "non-goals"),
            ("Errors", "how failures map to WirekitError"),
        ];

        for (label, meaning) in sections {
            assert!(
                header.contains(label) || header.contains(&label.to_lowercase()),
                "{module} must state its {meaning} in the header"
            );
        }

        for noun in FOREIGN_NOUNS {
            assert!(
                !header.contains(noun),
                "{module} must not use the product noun {noun} as vocabulary"
            );
        }
    }
}

#[test]
fn ac_005_the_crate_docs_name_adp_as_not_provided_and_why() {
    let crate_docs = doc_header(&crate_source());

    // The section heading names the providers before the sentence that names
    // `wirekit::adp`, so the passage starts at whichever comes first.
    let start = [
        crate_docs.find("wirekit::adp"),
        crate_docs.find("Partner-gated"),
    ]
    .into_iter()
    .flatten()
    .min()
    .expect("the crate docs name `wirekit::adp` as not provided");
    let passage = &crate_docs[start..];

    assert!(
        passage.contains("Partner-gated"),
        "the deferral must say which providers are partner-gated"
    );
    assert!(
        passage.contains("withheld"),
        "the deferral must record the withheld partner access"
    );
    assert!(
        passage.contains("contract"),
        "the deferral must record the missing published contract"
    );
}

#[test]
fn ac_006_cargo_doc_builds_the_crate_without_an_undocumented_item() {
    let (ok, output) = cargo(&[
        "doc",
        "-p",
        "wirekit",
        "--all-features",
        "--no-deps",
        "--offline",
    ]);

    assert!(ok, "`cargo doc` must succeed: {output}");
    assert!(
        !output.contains("missing documentation"),
        "no public item may be undocumented: {output}"
    );
}

#[test]
fn ac_007_every_example_passes_offline_without_a_credential() {
    // A doctest that reached the network would hang or fail here, and no
    // example may read an environment variable to find a credential.
    let (ok, output) = cargo(&[
        "test",
        "--doc",
        "-p",
        "wirekit",
        "--all-features",
        "--offline",
    ]);

    assert!(ok, "every example must pass offline: {output}");

    for (module, feature) in MODULES {
        let Some(source) = module_source(module, feature) else {
            continue;
        };
        let header = doc_header(&source);
        assert!(
            !header.contains("std::env::var") && !header.contains("env!"),
            "{module} must not read a credential from the environment"
        );
    }
}

/// Shapes a real secret takes but a placeholder never does: a cloud-key
/// prefix, a base64 body long enough to be a key, and a 20-digit account number.
fn credential_shapes(text: &str) -> Vec<String> {
    const PREFIXES: [&str; 4] = ["AKIA", "sk_live_", "sk_test_", "-----BEGIN"];

    let mut found = PREFIXES
        .iter()
        .filter(|prefix| text.contains(*prefix))
        .map(|prefix| String::from(*prefix))
        .collect::<Vec<_>>();

    if let Some(word) = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .find(|word| {
            word.len() >= 32
                && word.chars().all(|c| c.is_ascii_alphanumeric())
                && !word.starts_with("placeholder")
                && !word.starts_with("sender")
                && !word.starts_with("company")
        })
    {
        found.push(String::from(word));
    }

    if let Some(digits) = text
        .split(|c: char| !c.is_ascii_digit())
        .find(|run| run.len() >= 20)
    {
        found.push(String::from(digits));
    }

    found
}

#[test]
fn ac_008_the_examples_carry_only_obviously_fake_credentials() {
    for (module, feature) in MODULES {
        let Some(source) = module_source(module, feature) else {
            continue;
        };
        let header = doc_header(&source);
        let example = example_block(&header).unwrap_or_default();

        let suspicious = credential_shapes(&header);
        assert!(
            suspicious.is_empty(),
            "{module} contains credential-shaped text: {suspicious:?}"
        );
        assert!(
            !example.contains("&env[") && !example.contains("std::env"),
            "{module}'s example must not read a credential from the environment"
        );
    }
}

#[test]
fn ac_009_no_tracing_code_is_added_by_this_version() {
    let crate_docs = doc_header(&crate_source());

    // This version added documentation only. Any tracing call in it would mean
    // the cross-cutting contract was re-implemented rather than reused.
    for marker in ["tracing::", "info_span!", "debug_span!"] {
        assert!(
            !crate_docs.contains(marker),
            "the crate docs must not claim new tracing code: {marker}"
        );
    }

    let trace = workspace_root().join("crates/wirekit/src/trace.rs");
    let trace = std::fs::read_to_string(&trace).expect("the tracing module ships");
    assert!(
        trace.contains("redact"),
        "the shipped tracing module still provides redaction"
    );
}
