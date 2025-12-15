# Testing

Run the full suite:
```
cargo test
```

Coverage
- Roundtrip encode/decode for each signaling kind
- Invalid JSON and missing fields rejection
- Validation failures for empty SDP/candidate and oversized identifiers
