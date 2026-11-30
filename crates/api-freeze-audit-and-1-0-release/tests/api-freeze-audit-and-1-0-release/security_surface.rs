//! AC-014..AC-018: the audit records the security-relevant surface, and the
//! code still behaves the way the record says it does.

mod support;

use std::fs;

use support::{baseline, crate_sources, path_of, read};

fn con_row<'a>(inventory: &'a str, id: &str) -> &'a str {
    inventory
        .lines()
        .find(|line| line.starts_with("| CON-") && line.contains(id))
        .unwrap_or_else(|| panic!("the inventory has no row for {id}"))
}

fn mentions(row: &str, needles: &[&str]) {
    for needle in needles {
        assert!(row.contains(needle), "the row does not mention {needle}");
    }
}

#[test]
fn ac_014_auth_surface_is_pkce_only_and_secrets_redact() {
    let inventory = read("docs/src/api-freeze-inventory.md");
    mentions(
        con_row(&inventory, "CON-511"),
        &[
            "wirekit::auth::{ApiKeyHeader, HmacAuth, OAuth2ClientCredentials}",
            "wirekit::google_oauth",
            "PKCE",
            "S256",
            "[REDACTED]",
            "Serialize",
        ],
    );

    // The browser flow is PKCE with S256; plain challenges would make the
    // verifier replayable.
    let google = read("crates/wirekit/src/google_oauth.rs");
    assert!(
        google.contains("\"S256\""),
        "the google_oauth flow must use the S256 challenge method"
    );
    assert!(
        !google.contains("\"plain\""),
        "the google_oauth flow must not offer the plain challenge method"
    );

    // Neither secret wrapper is serialisable, and both redact when printed.
    let platform_secret = read("crates/platform-core/src/token.rs");
    assert!(platform_secret.contains("[REDACTED]"));
    assert!(platform_secret.contains("does not implement"));
    let wirekit_secret = read("crates/wirekit/src/secret.rs");
    assert!(wirekit_secret.contains("***"));

    for (krate, name) in [
        ("wirekit", "wirekit::secret::Secret"),
        ("platform-core", "platform_core::Secret"),
    ] {
        assert!(
            !baseline("1.0.0", krate)
                .iter()
                .any(|line| line.contains(name) && line.contains("Serialize")),
            "{name} must not implement Serialize"
        );
    }
}

#[test]
fn ac_015_tenant_and_capability_audit_covers_the_scoped_surface() {
    let inventory = read("docs/src/api-freeze-inventory.md");
    mentions(
        con_row(&inventory, "CON-512"),
        &[
            "platform_core::{Registry, Capability, TenantId, ProviderId}",
            "bypass",
        ],
    );

    // The store is the tenant-scoped surface: both identifiers are arguments, so
    // a lookup cannot be widened to another tenant by dropping one.
    let token = read("crates/platform-core/src/token.rs");
    assert!(token.contains("keyed by tenant and provider"));
    assert!(token.contains("tenant: TenantId"));
    assert!(token.contains("provider: ProviderId"));

    let capability = read("crates/platform-core/src/capability.rs");
    assert!(capability.contains("pub struct Capability"));
    assert!(capability.contains("pub mode: ProvisioningMode"));
    assert!(capability.contains("Unsupported"));

    // No public entry point takes a flag that skips the identification.
    let surface = baseline("1.0.0", "platform-core");
    assert!(
        !surface.iter().any(|line| line.contains("bypass")
            || line.contains("skip_tenant")
            || line.contains("unchecked")),
        "the frozen surface exposes a bypass argument"
    );
}

#[test]
fn ac_016_rate_limit_surface_keeps_per_provider_overrides() {
    let inventory = read("docs/src/api-freeze-inventory.md");
    mentions(
        con_row(&inventory, "CON-514"),
        &["TokenBucket", "per-provider override", "ReserveOutcome"],
    );

    let client = read("crates/wirekit/src/client.rs");
    assert!(
        client.contains("pub fn rate_limit_for("),
        "the builder must expose a per-provider override"
    );

    let limiter = read("crates/wirekit/src/rate_limit.rs");
    assert!(limiter.contains("fn config_for"));
    assert!(limiter.contains("overrides.get(key)"));
    assert!(limiter.contains("split_once(':')"));

    // The quota decision stays a decision, not a boolean.
    let types = read("crates/quota-ledger/src/types.rs");
    assert!(types.contains("pub enum ReserveOutcome"));
    for variant in ["Reserved(", "Overage", "Denied(", "Degraded", "Queued"] {
        assert!(
            types.contains(variant),
            "ReserveOutcome is missing {variant}"
        );
    }

    let wirekit = baseline("1.0.0", "wirekit");
    assert!(
        wirekit.iter().any(|line| line.contains("rate_limit_for")),
        "the per-provider override is not in the frozen surface"
    );
    for disabling in ["disable", "unlimited", "no_limit"] {
        assert!(
            !wirekit
                .iter()
                .any(|line| line.contains("rate_limit") && line.contains(disabling)),
            "the frozen wirekit surface exposes a rate-limit {disabling} switch"
        );
    }
    assert!(baseline("1.0.0", "quota-ledger")
        .contains(&"pub enum quota_ledger::ReserveOutcome".to_string()));
}

#[test]
fn ac_017_parse_entry_points_return_typed_errors() {
    let inventory = read("docs/src/api-freeze-inventory.md");
    mentions(
        con_row(&inventory, "CON-515"),
        &["dado_yaml::yaml::from_str", "VerifyError", "WirekitError"],
    );
    mentions(
        con_row(&inventory, "CON-516"),
        &[
            "quota_ledger::{PostgresQuotaStore, RedisQuotaStore}",
            "bound parameters",
        ],
    );

    assert!(
        baseline("1.0.0", "dado-yaml")
            .iter()
            .any(|line| line.contains("pub fn dado_yaml::yaml::from_str")),
        "from_str is not in the frozen surface"
    );
    let yaml = read("crates/dado-yaml/src/yaml.rs");
    assert!(yaml.contains("pub fn from_str"));
    assert!(
        yaml.contains("-> Result<"),
        "from_str must return a typed result"
    );
    assert!(
        baseline("1.0.0", "hookgate")
            .iter()
            .any(|line| line.contains("pub trait hookgate::Verifier")),
        "the Verifier trait is not in the frozen surface"
    );

    // The query-shaped backend binds its parameters; building SQL with format!
    // would be the injection path the audit exists to rule out.
    let sql = read("crates/quota-ledger/src/postgres/mod.rs");
    assert!(
        sql.matches(".bind(").count() >= 10,
        "the postgres backed statements must bind their parameters"
    );
    for built in ["query(&format!(", "query(format!(", "push_str(&format!("] {
        assert!(!sql.contains(built), "SQL is built with format!: {built}");
    }
}

#[test]
fn ac_018_credentials_come_from_configuration_and_https_is_enforced() {
    let inventory = read("docs/src/api-freeze-inventory.md");
    mentions(
        con_row(&inventory, "CON-519"),
        &[
            "WirekitClientBuilder",
            "std::env::var",
            "no `.env` file is tracked",
        ],
    );
    mentions(
        con_row(&inventory, "CON-520"),
        &["Url::parse", "https", "client.rs"],
    );

    // The record says no library code reads the process environment. Hold it to
    // that: a credential that arrives through env::var is a silent fallback.
    for path in crate_sources() {
        let source = fs::read_to_string(&path).expect("read a crate source file");
        assert!(
            !source.contains("std::env::var"),
            "{} reads the process environment",
            path.display()
        );
    }
    assert!(!path_of(".env").exists(), "a .env file must not be tracked");

    let client = read("crates/wirekit/src/client.rs");
    assert!(
        client.contains("url.scheme() == \"https\""),
        "the client must reject a non-HTTPS request URL"
    );
}
