use crate::{decode, encode, SignalingEnvelope, SignalingKind};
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

fn assert_roundtrip(kind: SignalingKind) {
    let envelope = envelope_with_kind(kind.clone());
    let json = encode(&envelope).expect("encode should succeed");
    let decoded = decode(&json).expect("decode should succeed");
    assert_eq!(decoded, envelope);
}

#[test]
fn offer_roundtrip() {
    assert_roundtrip(SignalingKind::Offer {
        sdp: "v=0".to_string(),
    });
}

#[test]
fn answer_roundtrip() {
    assert_roundtrip(SignalingKind::Answer {
        sdp: "v=0".to_string(),
    });
}

#[test]
fn ice_candidate_roundtrip() {
    assert_roundtrip(SignalingKind::IceCandidate {
        candidate: "candidate:0 1 UDP 1 0.0.0.0 9 typ host".to_string(),
        sdp_mid: Some("0".to_string()),
        sdp_mline_index: Some(0),
    });
}

#[test]
fn hangup_roundtrip() {
    assert_roundtrip(SignalingKind::Hangup {
        reason: Some("done".to_string()),
    });
}

#[test]
fn error_roundtrip() {
    assert_roundtrip(SignalingKind::Error {
        code: "500".to_string(),
        message: "failure".to_string(),
    });
}
