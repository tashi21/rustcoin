use {std::result::Result, thiserror::Error};

#[derive(Debug, Error)]
pub enum ScriptError {
    #[error("Script parsing failed: expected {exp} bytes, got {got}")]
    ParseFailed { exp: usize, got: usize },

    #[error("Encountered disabled opcode {0}.")]
    DisabledOpCode(u8),

    #[error("Invalid opcode {0}.")]
    InvalidOpCode(u8),

    #[error("Script evaluation error: {0}.")]
    EvaluationError(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

pub type ScriptResult<T> = Result<T, ScriptError>;
