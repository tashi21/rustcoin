use thiserror::Error;

#[derive(Debug, Error)]
pub enum EccError {
    #[error(transparent)]
    Point(#[from] PointError),
}

#[derive(Debug, Error)]
pub enum PointError {
    // #[error("({}, {}) is not on the curve.", .x.num(), .y.num())]
    // PointNotInCurve { x: FieldElement, y: FieldElement },
}
