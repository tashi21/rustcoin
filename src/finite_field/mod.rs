mod element;
mod error;

pub use {element::FieldElement, error::FieldError};

pub type Result<T> = std::result::Result<T, FieldError>;
