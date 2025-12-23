use thiserror::Error;

#[derive(Debug, Error)]
pub enum ScriptError {
    #[error("Script parsing failed: expected {exp} bytes, got {got}")]
    ParseFailed { exp: usize, got: usize },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
