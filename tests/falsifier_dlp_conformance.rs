//! Protocol conformance & Mayo negative-control integration tests for the
//! `aimem.envelope.v1` Popperian falsification gate and DLP hygiene boundary.

use aimem_open_spec::{
    canonical_envelope_sha256, detect_sensitive_material, validate_envelope, Derivation,
    EpistemicLevel, GateError, MemoryEnvelope, MemoryKind, SCHEMA_VERSION,
};

fn valid_verified_envelope() -> MemoryEnvelope {
    MemoryEnvelope {
        id: "conformance-001".to_string(),
        kind: MemoryKind::Semantic,
        epistemic: EpistemicLevel::Verified,
        derivation: Derivation::Measured,
        falsifier: Some(
            "Refuted if `cargo test --release` reports any non-zero exit code on host".to_string(),
        ),
        body: "Loopback retrieval stays under 5 ms with zero external network egress.".to_string(),
    }
}

#[test]
fn accepts_valid_verified_proven_and_consensus_envelopes_with_stable_sha256() {
    assert_eq!(SCHEMA_VERSION, "aimem.envelope.v1");
    for level in [
        EpistemicLevel::Verified,
        EpistemicLevel::Proven,
        EpistemicLevel::Consensus,
    ] {
        let mut env = valid_verified_envelope();
        env.epistemic = level;
        let digest = validate_envelope(&env).expect("valid high-confidence envelope must pass");
        assert_eq!(digest.len(), 64);
        assert_eq!(digest, canonical_envelope_sha256(&env));
    }
}

#[test]
fn rejects_missing_or_tautological_falsifiers_fail_closed() {
    let mut missing = valid_verified_envelope();
    missing.falsifier = None;
    assert_eq!(validate_envelope(&missing), Err(GateError::MissingFalsifier));

    for bad in [
        "none",
        "TBD",
        "too short",
        "This claim is unfalsifiable by construction",
        "Refuted if this is wrong in practice",
        "Always holds because true by definition here",
    ] {
        let mut env = valid_verified_envelope();
        env.falsifier = Some(bad.to_string());
        assert!(
            matches!(validate_envelope(&env), Err(GateError::WeakOrTautologicalFalsifier(_))),
            "expected weak/tautological falsifier rejection for: {bad}"
        );
    }
}

#[test]
fn rejects_speculation_derivation_overclaim_on_high_confidence_levels() {
    let mut env = valid_verified_envelope();
    env.epistemic = EpistemicLevel::Proven;
    env.derivation = Derivation::Speculation;
    assert_eq!(
        validate_envelope(&env),
        Err(GateError::EpistemicDerivationOverclaim)
    );
}

#[test]
fn dlp_blocks_private_keys_tokens_and_german_ibans_in_body_and_falsifier() {
    let cases = [
        ("-----BEGIN PRIVATE KEY-----\nMIIE", "pem-private-key"),
        ("token=ghp_1234567890abcdef1234567890", "api-token"),
        ("key=sk-ant-api03-example", "api-token"),
        ("IBAN DE89 3704 0044 0532 0130 00", "de-iban"),
    ];

    for (secret, expected_kind) in cases {
        assert_eq!(detect_sensitive_material(secret), Some(expected_kind));

        let mut in_body = valid_verified_envelope();
        in_body.body = format!("Config note containing {secret}");
        assert_eq!(
            validate_envelope(&in_body),
            Err(GateError::DlpSecretDetected(expected_kind))
        );

        let mut in_falsifier = valid_verified_envelope();
        in_falsifier.falsifier = Some(format!("Falsified if {secret} leaks into index"));
        assert_eq!(
            validate_envelope(&in_falsifier),
            Err(GateError::DlpSecretDetected(expected_kind))
        );
    }
}

#[test]
fn rejects_empty_id_and_empty_body_and_allows_low_confidence_without_falsifier() {
    let mut empty_id = valid_verified_envelope();
    empty_id.id = "   ".to_string();
    assert_eq!(validate_envelope(&empty_id), Err(GateError::EmptyId));

    let mut empty_body = valid_verified_envelope();
    empty_body.body = "\n\t ".to_string();
    assert_eq!(validate_envelope(&empty_body), Err(GateError::EmptyBody));

    let low = MemoryEnvelope {
        id: "draft-001".to_string(),
        kind: MemoryKind::Episodic,
        epistemic: EpistemicLevel::Speculative,
        derivation: Derivation::Speculation,
        falsifier: None,
        body: "Working hypothesis logged prior to benchmark.".to_string(),
    };
    assert!(validate_envelope(&low).is_ok());
}
