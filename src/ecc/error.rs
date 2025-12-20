use thiserror::Error;

#[derive(Debug, Error)]
pub enum PointError {
    #[error("Point ({x}, {y}) is not on curve y² = x³ + {a}x + {b} for Field Prime {p}")]
    NotOnCurve {
        x: String,
        y: String,
        a: String,
        b: String,
        p: String,
    },
}
