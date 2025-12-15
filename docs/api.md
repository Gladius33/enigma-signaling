# API

Crate exports three functions and the envelope types.

Functions
- `validate(envelope: &SignalingEnvelope) -> Result<()>` checks structural rules and payload content.
- `encode(envelope: &SignalingEnvelope) -> Result<String>` validates then renders JSON.
- `decode(input: &str) -> Result<SignalingEnvelope>` parses JSON with unknown fields rejected and applies validation.

Types
- `SignalingEnvelope` combines routing metadata and a `SignalingKind` payload.
- `SignalingKind` variants: `Offer`, `Answer`, `IceCandidate`, `Hangup`, `Error`.

Errors
The crate returns `SignalingError` variants for validation failures and serialization issues.
