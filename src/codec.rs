use crate::error::{Result, SignalingError};
use crate::types::{SignalingEnvelope, SignalingKind};

fn validate_id(value: &str, field: &str) -> Result<()> {
    if value.is_empty() {
        return Err(SignalingError::InvalidField {
            field: field.to_string(),
            reason: "cannot be empty".to_string(),
        });
    }
    if value.len() > 64 {
        return Err(SignalingError::InvalidField {
            field: field.to_string(),
            reason: "exceeds 64 characters".to_string(),
        });
    }
    Ok(())
}

fn validate_payload(kind: &SignalingKind) -> Result<()> {
    match kind {
        SignalingKind::Offer { sdp } | SignalingKind::Answer { sdp } => {
            if sdp.is_empty() {
                return Err(SignalingError::InvalidField {
                    field: "sdp".to_string(),
                    reason: "cannot be empty".to_string(),
                });
            }
        }
        SignalingKind::IceCandidate { candidate, .. } => {
            if candidate.is_empty() {
                return Err(SignalingError::InvalidField {
                    field: "candidate".to_string(),
                    reason: "cannot be empty".to_string(),
                });
            }
        }
        SignalingKind::Hangup { .. } => {}
        SignalingKind::Error { .. } => {}
    }
    Ok(())
}

pub fn validate(envelope: &SignalingEnvelope) -> Result<()> {
    validate_id(&envelope.from, "from")?;
    validate_id(&envelope.to, "to")?;
    if envelope.ts_ms == 0 {
        return Err(SignalingError::InvalidField {
            field: "ts_ms".to_string(),
            reason: "must be greater than zero".to_string(),
        });
    }
    validate_payload(&envelope.kind)
}

pub fn encode(envelope: &SignalingEnvelope) -> Result<String> {
    validate(envelope)?;
    serde_json::to_string(envelope).map_err(SignalingError::from)
}

pub fn decode(input: &str) -> Result<SignalingEnvelope> {
    let envelope: SignalingEnvelope = serde_json::from_str(input).map_err(SignalingError::from)?;
    validate(&envelope)?;
    Ok(envelope)
}
