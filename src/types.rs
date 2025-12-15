use serde::{Deserialize, Deserializer, Serialize, Serializer};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignalingEnvelope {
    pub id: Uuid,
    pub from: String,
    pub to: String,
    pub ts_ms: u64,
    pub kind: SignalingKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignalingKind {
    Offer { sdp: String },
    Answer { sdp: String },
    IceCandidate {
        candidate: String,
        sdp_mid: Option<String>,
        sdp_mline_index: Option<u16>,
    },
    Hangup { reason: Option<String> },
    Error { code: String, message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OfferPayload {
    sdp: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct IceCandidatePayload {
    candidate: String,
    sdp_mid: Option<String>,
    sdp_mline_index: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HangupPayload {
    reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ErrorPayload {
    code: String,
    message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum TaggedKind {
    Offer(OfferPayload),
    Answer(OfferPayload),
    IceCandidate(IceCandidatePayload),
    Hangup(HangupPayload),
    Error(ErrorPayload),
}

impl From<TaggedKind> for SignalingKind {
    fn from(value: TaggedKind) -> Self {
        match value {
            TaggedKind::Offer(payload) => SignalingKind::Offer { sdp: payload.sdp },
            TaggedKind::Answer(payload) => SignalingKind::Answer { sdp: payload.sdp },
            TaggedKind::IceCandidate(payload) => SignalingKind::IceCandidate {
                candidate: payload.candidate,
                sdp_mid: payload.sdp_mid,
                sdp_mline_index: payload.sdp_mline_index,
            },
            TaggedKind::Hangup(payload) => SignalingKind::Hangup {
                reason: payload.reason,
            },
            TaggedKind::Error(payload) => SignalingKind::Error {
                code: payload.code,
                message: payload.message,
            },
        }
    }
}

impl From<&SignalingKind> for TaggedKind {
    fn from(value: &SignalingKind) -> Self {
        match value {
            SignalingKind::Offer { sdp } => TaggedKind::Offer(OfferPayload { sdp: sdp.clone() }),
            SignalingKind::Answer { sdp } => TaggedKind::Answer(OfferPayload { sdp: sdp.clone() }),
            SignalingKind::IceCandidate {
                candidate,
                sdp_mid,
                sdp_mline_index,
            } => TaggedKind::IceCandidate(IceCandidatePayload {
                candidate: candidate.clone(),
                sdp_mid: sdp_mid.clone(),
                sdp_mline_index: *sdp_mline_index,
            }),
            SignalingKind::Hangup { reason } => TaggedKind::Hangup(HangupPayload {
                reason: reason.clone(),
            }),
            SignalingKind::Error { code, message } => TaggedKind::Error(ErrorPayload {
                code: code.clone(),
                message: message.clone(),
            }),
        }
    }
}

impl Serialize for SignalingKind {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let tagged = TaggedKind::from(self);
        tagged.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for SignalingKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let tagged = TaggedKind::deserialize(deserializer)?;
        Ok(SignalingKind::from(tagged))
    }
}
