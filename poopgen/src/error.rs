use std::fmt;

/// An invalid input supplied to the renderer.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A numeric attribute was outside its inclusive range.
    OutOfRange {
        /// Name of the attribute.
        attribute: &'static str,
        /// Value supplied by the caller.
        value: i32,
        /// Minimum accepted value.
        min: i32,
        /// Maximum accepted value.
        max: i32,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange {
                attribute,
                value,
                min,
                max,
            } => write!(f, "{attribute} must be in {min}..={max}, got {value}"),
        }
    }
}

impl std::error::Error for Error {}
