use thiserror::Error;

/// Typed error taxonomy for the MongrelDB-backed Mindfall experiment registry.
#[derive(Debug, Error)]
pub enum TrialDbError {
    #[error("mongreldb core error: {0}")]
    Core(#[from] mongreldb_core::MongrelError),

    #[error("mongreldb query error: {0}")]
    Query(#[from] mongreldb_query::MongrelQueryError),

    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("arrow conversion error: {0}")]
    Arrow(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("public-repo hygiene violation: {0}")]
    HygieneViolation(String),

    #[error("pre-launch guard blocked run: {0}")]
    DedupBlocked(String),

    #[error("record not found: {0}")]
    NotFound(String),
}

pub type Result<T> = std::result::Result<T, TrialDbError>;
