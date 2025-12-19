use {num_bigint::BigUint, thiserror::Error};

#[derive(Debug, Error)]
pub enum EccError {
    #[error(transparent)]
    Field(#[from] FieldError),

    #[error(transparent)]
    Point(#[from] PointError),
}

#[derive(Debug, Error)]
pub enum FieldError {
    #[error("Number {n} is not in field range [0, {p}).", n = num.to_str_radix(16), p = prime.to_str_radix(16))]
    NumNotInField { num: BigUint, prime: BigUint },
}

#[derive(Debug, Error)]
pub enum PointError {}
