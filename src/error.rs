use thiserror::Error;

#[derive(Debug, Error)]
pub enum SignalingError {
    #[error("invalid field {field}: {reason}")]
    InvalidField { field: String, reason: String },
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, SignalingError>;
