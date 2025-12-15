use crate::{decode, encode, validate, SignalingEnvelope, SignalingKind};
use uuid::Uuid;

fn envelope_with_kind(kind: SignalingKind) -> SignalingEnvelope {
    SignalingEnvelope {
        id: Uuid::new_v4(),
        from: "caller".to_string(),
        to: "callee".to_string(),
        ts_ms: 1,
        kind,
    }
}

#[test]
fn invalid_json_fails() {
    let result = decode("{");
    assert!(result.is_err());
}

#[test]
fn missing_fields_fails() {
    let json = r#"{"id":"550e8400-e29b-41d4-a716-446655440000","from":"caller","ts_ms":1,"kind":{"Offer":{"sdp":"v=0"}}}"#;
    let result = decode(json);
    assert!(result.is_err());
}

#[test]
fn empty_sdp_rejected() {
    let envelope = envelope_with_kind(SignalingKind::Offer { sdp: String::new() });
    let validation = validate(&envelope);
    assert!(validation.is_err());
    let encoded = encode(&envelope);
    assert!(encoded.is_err());
}

#[test]
fn empty_candidate_rejected() {
    let envelope = envelope_with_kind(SignalingKind::IceCandidate {
        candidate: String::new(),
        sdp_mid: None,
        sdp_mline_index: None,
    });
    let validation = validate(&envelope);
    assert!(validation.is_err());
}

#[test]
fn oversized_identifier_rejected() {
    let mut envelope = envelope_with_kind(SignalingKind::Answer {
        sdp: "v=0".to_string(),
    });
    envelope.from = "x".repeat(65);
    let validation = validate(&envelope);
    assert!(validation.is_err());
    envelope.from = "caller".to_string();
    envelope.to = "y".repeat(65);
    let second_validation = validate(&envelope);
    assert!(second_validation.is_err());
}
