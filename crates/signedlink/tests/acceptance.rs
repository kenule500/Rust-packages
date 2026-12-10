//! Acceptance suite for signedlink 0.1, one test per acceptance criterion.
//!
//! Every test names its AC in the function name and asserts the observable
//! contract, not an internal detail.

use std::time::Duration;

use signedlink::{
    generate_with, Code, LinkError, LinkStore, MemoryLinkStore, SignedPayload, SignedUrl, Signer,
    SigningKey, TenantId, Utm, CLAIM_FORMAT_VERSION, DEFAULT_CODE_LENGTH, MIN_CODE_LENGTH,
};
use url::Url;

const NOW: i64 = 1_800_000_000;

fn key() -> SigningKey {
    SigningKey::new(b"acceptance-key-with-32-bytes-ok").expect("key")
}

fn signer() -> Signer {
    Signer::new(key(), Duration::from_secs(3_600), Duration::from_secs(30)).expect("signer")
}

fn claims_for(target: &str) -> SignedPayload {
    SignedPayload::new(
        Url::parse(target).expect("target"),
        TenantId::generate(),
        Duration::from_secs(86_400),
    )
    .expect("claims")
}

fn code() -> Code {
    Code::new("Ab3dEf9hJk").expect("code")
}

#[test]
fn ac_001_sign_returns_a_verifiable_signed_url() {
    let claims = claims_for("https://shop.example.com/landing");
    let token = signer().sign(&claims, NOW).expect("sign");
    let base = Url::parse("https://links.example.com/l").expect("base");
    let url = SignedUrl::new(&base, &code(), &token).expect("url");
    let parsed = Url::parse(url.expose_url()).expect("parse");
    let token_param: Vec<String> = parsed
        .query_pairs()
        .filter(|(k, _)| k == "t")
        .map(|(_, v)| v.into_owned())
        .collect();
    assert_eq!(token_param.len(), 1, "exactly one token parameter");
    assert!(token_param[0]
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.'));
    let verified = signer().verify(&token_param[0], NOW).expect("verify");
    // The signer stamps issued_at and expires_at, so compare every other claim.
    assert_eq!(verified.target, claims.target);
    assert_eq!(verified.tenant, claims.tenant);
    assert_eq!(verified.campaign, claims.campaign);
    assert_eq!(verified.utm, claims.utm);
    assert_eq!(verified.attribution_window, claims.attribution_window);
    assert_eq!(verified.single_use, claims.single_use);
    assert_eq!(verified.issued_at, NOW);
    assert_eq!(verified.expires_at, NOW + 3_600);
}

#[test]
fn ac_002_existing_query_parameters_survive_signing() {
    let target = "https://shop.example.com/checkout?ref=affiliate&step=2";
    let claims = claims_for(target);
    let token = signer().sign(&claims, NOW).expect("sign");
    let verified = signer().verify(token.expose_token(), NOW).expect("verify");
    assert_eq!(verified.target.as_str(), target);
    let pairs: Vec<(String, String)> = verified
        .target
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    assert_eq!(pairs.len(), 2, "no parameter is duplicated");
    let base = Url::parse("https://links.example.com/l").expect("base");
    let url = SignedUrl::new(&base, &code(), &token).expect("url");
    assert_eq!(url.expose_url().matches("t=").count(), 1);
}

#[test]
fn ac_003_verification_returns_every_claim() {
    let utm =
        Utm::from_pairs([("utm_source", "newsletter"), ("utm_medium", "email")]).expect("utm");
    let claims = claims_for("https://shop.example.com/spring")
        .with_campaign("spring")
        .expect("campaign")
        .with_utm(utm)
        .expect("utm")
        .with_single_use(true);
    let token = signer().sign(&claims, NOW).expect("sign");
    let verified = signer().verify(token.expose_token(), NOW).expect("verify");
    assert_eq!(verified.target, claims.target);
    assert_eq!(verified.campaign.as_deref(), Some("spring"));
    assert_eq!(verified.tenant, claims.tenant);
    assert_eq!(verified.utm.get("utm_source"), Some("newsletter"));
    assert_eq!(verified.attribution_window, Duration::from_secs(86_400));
    assert!(verified.single_use);
    assert_eq!(verified.format_version, CLAIM_FORMAT_VERSION);
}

#[test]
fn ac_004_one_byte_tamper_is_a_typed_integrity_error() {
    let token = signer()
        .sign(&claims_for("https://shop.example.com/x"), NOW)
        .expect("sign");
    let mut bytes = token.expose_token().to_string().into_bytes();
    let last = bytes.len() - 1;
    bytes[last] = if bytes[last] == b'A' { b'B' } else { b'A' };
    let tampered = String::from_utf8(bytes).expect("utf8");
    match signer().verify(&tampered, NOW) {
        Err(LinkError::Tampered) | Err(LinkError::InvalidToken { .. }) => {}
        other => panic!("expected an integrity error, got {other:?}"),
    }
}

#[test]
fn ac_005_expired_token_fails_closed() {
    let token = signer()
        .sign(&claims_for("https://shop.example.com/x"), NOW)
        .expect("sign");
    let late = NOW + 3_600 + 30 + 1;
    assert!(matches!(
        signer().verify(token.expose_token(), late),
        Err(LinkError::Expired { .. })
    ));
}

#[test]
fn ac_006_clock_skew_is_bounded_both_ways() {
    let token = signer()
        .sign(&claims_for("https://shop.example.com/x"), NOW)
        .expect("sign");
    assert!(signer().verify(token.expose_token(), NOW - 30).is_ok());
    assert!(matches!(
        signer().verify(token.expose_token(), NOW - 31),
        Err(LinkError::NotYetValid { .. })
    ));
    assert!(signer()
        .verify(token.expose_token(), NOW + 3_600 + 30)
        .is_ok());
    assert!(matches!(
        signer().verify(token.expose_token(), NOW + 3_600 + 31),
        Err(LinkError::Expired { .. })
    ));
}

struct CollidingStore;

impl LinkStore for CollidingStore {
    async fn put(&self, _code: &Code, _claims: &SignedPayload) -> Result<(), LinkError> {
        Ok(())
    }

    async fn get(&self, _code: &Code) -> Result<Option<SignedPayload>, LinkError> {
        Ok(None)
    }

    async fn revoke(&self, _code: &Code) -> Result<bool, LinkError> {
        Ok(false)
    }

    async fn consume(&self, _code: &Code) -> Result<bool, LinkError> {
        Ok(false)
    }

    async fn is_revoked(&self, _code: &Code) -> Result<bool, LinkError> {
        Ok(true)
    }
}

#[tokio::test]
async fn ac_007_code_generation_retries_then_reports_exhaustion() {
    match generate_with(&CollidingStore, 10, 3).await {
        Err(LinkError::CodeExhausted { attempts }) => assert_eq!(attempts, 3),
        other => panic!("expected exhaustion, got {other:?}"),
    }
}

#[tokio::test]
async fn ac_008_codes_are_base62_within_the_documented_bounds() {
    let store = MemoryLinkStore::new();
    let generated = signedlink::generate(&store).await.expect("generate");
    assert_eq!(generated.as_str().len(), DEFAULT_CODE_LENGTH);
    assert!(generated
        .as_str()
        .bytes()
        .all(|b| signedlink::CODE_ALPHABET.contains(&b)));
    assert!(Code::new("a".repeat(MIN_CODE_LENGTH - 1)).is_err());
    assert!(Code::new("a".repeat(10)).is_ok());
}

#[test]
fn ac_009_utm_normalisation_keeps_the_closed_set_in_order() {
    let utm = Utm::from_pairs([
        ("UTM_SOURCE", "newsletter"),
        ("utm_medium", "email"),
        ("utm_campaign", "spring"),
        ("utm_term", "links"),
        ("utm_content", "hero"),
    ])
    .expect("utm");
    let keys: Vec<&str> = utm.iter().map(|(key, _)| key).collect();
    assert_eq!(
        keys,
        vec![
            "utm_campaign",
            "utm_content",
            "utm_medium",
            "utm_source",
            "utm_term"
        ]
    );
    assert!(matches!(
        Utm::from_pairs([("utm_bogus", "x")]),
        Err(LinkError::InvalidUtmKey { .. })
    ));
}

#[test]
fn ac_010_empty_utm_stays_empty() {
    let token = signer()
        .sign(&claims_for("https://shop.example.com/x"), NOW)
        .expect("sign");
    let verified = signer().verify(token.expose_token(), NOW).expect("verify");
    assert!(verified.utm.is_empty());
    assert_eq!(verified.utm.iter().count(), 0);
}

#[tokio::test]
async fn ac_011_revoked_code_fails_closed_with_the_store() {
    let store = MemoryLinkStore::new();
    let claims = claims_for("https://shop.example.com/x");
    let token = signer().sign(&claims, NOW).expect("sign");
    let code = code();
    // The store holds the signed claims, which carry the stamped instants.
    store.put(&code, token.claims()).await.expect("put");
    assert!(signer()
        .verify_with_store(token.expose_token(), &code, NOW, &store)
        .await
        .is_ok());
    store.revoke(&code).await.expect("revoke");
    assert!(matches!(
        signer()
            .verify_with_store(token.expose_token(), &code, NOW, &store)
            .await,
        Err(LinkError::Revoked)
    ));
    assert!(store.get(&code).await.expect("get").is_none());
}

#[tokio::test]
async fn ac_012_single_use_is_consumed_by_the_first_caller() {
    let store = MemoryLinkStore::new();
    let claims = claims_for("https://shop.example.com/x").with_single_use(true);
    let token = signer().sign(&claims, NOW).expect("sign");
    let code = code();
    store.put(&code, token.claims()).await.expect("put");
    assert!(signer()
        .verify_with_store(token.expose_token(), &code, NOW, &store)
        .await
        .is_ok());
    assert!(matches!(
        signer()
            .verify_with_store(token.expose_token(), &code, NOW, &store)
            .await,
        Err(LinkError::Consumed)
    ));
    assert!(store.is_consumed(&code).await.expect("consumed"));
}

struct FailingStore;

impl LinkStore for FailingStore {
    async fn put(&self, _code: &Code, _claims: &SignedPayload) -> Result<(), LinkError> {
        Ok(())
    }

    async fn get(&self, _code: &Code) -> Result<Option<SignedPayload>, LinkError> {
        Ok(None)
    }

    async fn revoke(&self, _code: &Code) -> Result<bool, LinkError> {
        Ok(false)
    }

    async fn consume(&self, _code: &Code) -> Result<bool, LinkError> {
        Ok(false)
    }

    async fn is_revoked(&self, _code: &Code) -> Result<bool, LinkError> {
        Err(LinkError::Store {
            detail: "backend unavailable".to_string(),
        })
    }
}

#[tokio::test]
async fn ac_013_stateless_verify_ignores_the_store_and_propagates_errors() {
    let store = MemoryLinkStore::new();
    let claims = claims_for("https://shop.example.com/x").with_single_use(true);
    let token = signer().sign(&claims, NOW).expect("sign");
    let code = code();
    store.put(&code, &claims).await.expect("put");
    store.revoke(&code).await.expect("revoke");
    // Stateless verification knows nothing about revocation or single use.
    assert!(signer().verify(token.expose_token(), NOW).is_ok());
    assert!(matches!(
        signer()
            .verify_with_store(token.expose_token(), &code, NOW, &FailingStore)
            .await,
        Err(LinkError::Store { .. })
    ));
}

#[cfg(feature = "axum")]
#[tokio::test]
async fn ac_014_redirect_handler_verifies_and_sets_headers() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use signedlink::redirect::{router, RedirectState};
    use tower::ServiceExt;

    static CLICKS: AtomicUsize = AtomicUsize::new(0);

    fn count_click(_code: &Code) {
        CLICKS.fetch_add(1, Ordering::SeqCst);
    }

    let store = Arc::new(MemoryLinkStore::new());
    let claims = claims_for("https://shop.example.com/landing");
    // The handler reads the system clock, so the fixture is signed at now.
    let now = signedlink::redirect::unix_now();
    let token = signer().sign(&claims, now).expect("sign");
    let code = code();
    store.put(&code, token.claims()).await.expect("put");
    assert!(
        signer()
            .verify_with_store(token.expose_token(), &code, now, store.as_ref())
            .await
            .is_ok(),
        "the fixture itself must verify before the handler runs"
    );
    let mut state = RedirectState::new(Arc::new(signer()), store.clone());
    state.on_click = Some(count_click);
    let app = router(Arc::new(state));
    let request = Request::builder()
        .uri(format!("/l/{}?t={}", code.as_str(), token.expose_token()))
        .body(Body::empty())
        .expect("request");
    let response = app.oneshot(request).await.expect("response");
    assert_eq!(response.status(), StatusCode::FOUND);
    assert_eq!(
        response
            .headers()
            .get(axum::http::header::LOCATION)
            .expect("location"),
        "https://shop.example.com/landing"
    );
    assert_eq!(
        response
            .headers()
            .get(axum::http::header::REFERRER_POLICY)
            .expect("referrer policy"),
        "no-referrer"
    );
    assert_eq!(CLICKS.load(Ordering::SeqCst), 1);
    assert_eq!(
        response
            .headers()
            .get(axum::http::header::CACHE_CONTROL)
            .expect("cache control"),
        "no-store"
    );
}

#[cfg(not(feature = "axum"))]
#[test]
fn ac_015_the_crate_compiles_without_the_axum_feature() {
    let output = std::process::Command::new("cargo")
        .args([
            "check",
            "-p",
            "signedlink",
            "--no-default-features",
            "--offline",
        ])
        .output()
        .expect("cargo check runs");
    assert!(
        output.status.success(),
        "cargo check failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let tree = std::process::Command::new("cargo")
        .args([
            "tree",
            "-p",
            "signedlink",
            "--no-default-features",
            "--offline",
            "-e",
            "normal",
        ])
        .output()
        .expect("cargo tree runs");
    assert!(tree.status.success());
    let graph = String::from_utf8_lossy(&tree.stdout);
    assert!(
        !graph.lines().any(|line| line.contains("axum")),
        "axum must not be in the default graph"
    );
}

#[test]
fn ac_016_display_and_debug_redact_secrets() {
    let token = signer()
        .sign(&claims_for("https://shop.example.com/x"), NOW)
        .expect("sign");
    let base = Url::parse("https://links.example.com/l").expect("base");
    let url = SignedUrl::new(&base, &code(), &token).expect("url");
    let secret = String::from_utf8(key().expose_secret().to_vec()).expect("utf8");
    assert!(!format!("{:?}", key()).contains(&secret));
    assert!(!format!("{}", key()).contains(&secret));
    assert!(!format!("{:?}", token).contains(token.expose_token()));
    assert!(!format!("{}", token).contains(token.expose_token()));
    assert!(!format!("{:?}", url).contains(token.expose_token()));
    assert!(!format!("{}", url).contains(token.expose_token()));
    assert!(format!("{:?}", url).contains("t=***"));
    assert_eq!(format!("{}", key()), "***");
}

#[test]
fn ac_017_oversized_and_malformed_inputs_are_typed_errors() {
    assert!(matches!(
        signer().verify(&"a".repeat(9_000), NOW),
        Err(LinkError::InvalidToken { .. })
    ));
    assert!(matches!(
        signer().verify("not-a-token", NOW),
        Err(LinkError::InvalidToken { .. })
    ));
    assert!(matches!(
        Code::new("naughty code!"),
        Err(LinkError::InvalidCode { .. })
    ));
    let long_target = format!("https://example.com/{}", "a".repeat(2_100));
    let target = Url::parse(&long_target).expect("url");
    assert!(matches!(
        SignedPayload::new(target, TenantId::generate(), Duration::from_secs(60)),
        Err(LinkError::InvalidTarget { .. })
    ));
}

#[test]
fn ac_018_http_targets_need_an_explicit_opt_in() {
    let claims = claims_for("http://localhost:8080/landing");
    assert!(matches!(
        signer().sign(&claims, NOW),
        Err(LinkError::InvalidTarget { .. })
    ));
    let relaxed = Signer::new(key(), Duration::from_secs(60), Duration::from_secs(0))
        .expect("signer")
        .with_insecure_targets();
    assert!(relaxed.sign(&claims, NOW).is_ok());
}
