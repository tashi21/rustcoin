use {num_bigint::BigUint, thiserror::Error};

#[derive(Debug, Error)]
pub enum SerialisationError {
    #[error("Cannot compress point at infinity.")]
    CannotSerialiseInf,

    #[error("Need length of {0} byte(s) not {1} byte(s).")]
    InvalidLength(usize, usize),

    #[error("Invalid input. Point not on curve.")]
    InvalidInput,

    #[error("Invalid prefix marker {0:x}")]
    InvalidPrefix(u8),
}

#[derive(Debug, Error)]
pub enum SignatureError {
    #[error("Scalar {0}: {1} not in range [1, n-1].")]
    InvalidScalar(String, BigUint),

    #[error("s is greater than half of order.")]
    VulnerableSignature,

    #[error("Invalid DER.")]
    InvalidDer,

    #[error("Invalid DER length. Got {got} bytes, expected {expected} bytes.")]
    InvalidDerLen { got: usize, expected: usize },
}

#[derive(Debug, Error)]
pub enum PrivateKeyError {
    #[error("{0} not in range [1, n-1].")]
    InvalidSecret(BigUint),
}

#[derive(Debug, Error)]
pub enum BitcoinError {
    #[error(transparent)]
    Signature(#[from] SignatureError),

    #[error(transparent)]
    PrivateKey(#[from] PrivateKeyError),

    #[error(transparent)]
    Serialisation(#[from] SerialisationError),
}
