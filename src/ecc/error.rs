use {num_bigint::BigUint, thiserror::Error};

#[derive(Debug, Error)]
pub enum PointError {
    #[error("Point ({x}, {y}) is not on curve y² = x³ + {a}x + {b} for Field Prime {p}")]
    NotOnCurve {
        x: BigUint,
        y: BigUint,
        a: BigUint,
        b: BigUint,
        p: BigUint,
    },
}
