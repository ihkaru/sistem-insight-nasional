use thiserror::Error;

/// Semantic exit codes following Agent-Ready CLI best practices.
pub const EXIT_OK: i32 = 0;
pub const EXIT_USAGE_OR_VALIDATION: i32 = 2;
pub const EXIT_POLICY_OR_GATE_BLOCKED: i32 = 3;
pub const EXIT_DRIFT_OR_NOT_FOUND: i32 = 4;
pub const EXIT_EXTERNAL_OR_IO: i32 = 5;

#[derive(Debug, Error)]
pub enum SinError {
    #[error("validation error: {0}")]
    Validation(String),

    #[error("policy or privacy guardrail blocked execution: {0}")]
    PolicyBlocked(String),

    #[error("resource not found or drift detected: {0}")]
    NotFound(String),

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("HTTP/API error: {0}")]
    Http(String),

    #[error("format parse error ({format}): {message}")]
    Parse { format: String, message: String },
}

impl SinError {
    pub fn exit_code(&self) -> i32 {
        match self {
            SinError::Validation(_) | SinError::Parse { .. } | SinError::Json(_) => {
                EXIT_USAGE_OR_VALIDATION
            }
            SinError::PolicyBlocked(_) => EXIT_POLICY_OR_GATE_BLOCKED,
            SinError::NotFound(_) => EXIT_DRIFT_OR_NOT_FOUND,
            SinError::Database(_) | SinError::Io(_) | SinError::Http(_) => EXIT_EXTERNAL_OR_IO,
        }
    }

    pub fn code_name(&self) -> &'static str {
        match self {
            SinError::Validation(_) => "VALIDATION_ERROR",
            SinError::PolicyBlocked(_) => "POLICY_BLOCKED",
            SinError::NotFound(_) => "NOT_FOUND",
            SinError::Database(_) => "DATABASE_ERROR",
            SinError::Io(_) => "IO_ERROR",
            SinError::Json(_) => "JSON_ERROR",
            SinError::Http(_) => "HTTP_ERROR",
            SinError::Parse { .. } => "PARSE_ERROR",
        }
    }
}

pub type SinResult<T> = Result<T, SinError>;
