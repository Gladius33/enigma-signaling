# Message format

Envelopes serialize to JSON with a flat structure and strict field set. Unknown fields are rejected.

Envelope fields
- `id`: UUID v4 string
- `from`: sender identifier (1..=64 chars)
- `to`: recipient identifier (1..=64 chars)
- `ts_ms`: positive integer timestamp in milliseconds
- `kind`: tagged object describing the signaling payload

Kinds
- `{"Offer":{"sdp": "..."}}`
- `{"Answer":{"sdp": "..."}}`
- `{"IceCandidate":{"candidate": "...", "sdp_mid": "...", "sdp_mline_index": 0}}`
- `{"Hangup":{"reason": "..."}}`
- `{"Error":{"code": "...", "message": "..."}}`

Example envelope
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "from": "caller",
  "to": "callee",
  "ts_ms": 1710000000000,
  "kind": {
    "Offer": {
      "sdp": "v=0..."
    }
  }
}
```
