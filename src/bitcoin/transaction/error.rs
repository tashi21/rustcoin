use {
    crate::bitcoin::ScriptError, hex::FromHexError, std::array::TryFromSliceError, thiserror::Error,
};

#[derive(Debug, Error)]
pub enum TransactionError {
    #[error("Transaction ID mismatch: got {got}, expected {expected}")]
    IdMismatch { got: String, expected: String },

    #[error("Script error: {0}")]
    Script(#[from] ScriptError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Hex error: {0}")]
    HexError(#[from] FromHexError),

    #[error("Array error: {0}")]
    ArrayError(#[from] TryFromSliceError),

    #[error("Transaction cache mutex poisoned.")]
    CachePoisoned,
}
