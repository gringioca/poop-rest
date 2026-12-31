use std::error::Error;
use std::fmt::{Display, Formatter, Result};

/// Error returned when parsing an invalid hexadecimal RGB color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseRgbError;

impl Display for ParseRgbError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str("expected a six-digit hexadecimal RGB color with an optional '#' prefix")
    }
}

impl Error for ParseRgbError {}

/// Error returned when one or more deserialized attributes
/// fall outside their allowable ranges.
#[cfg(feature = "serde")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PoopValidationError {
    pub(crate) violations: Vec<RangeViolation>,
}

#[cfg(feature = "serde")]
impl Display for PoopValidationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        for (i, violation) in self.violations.iter().enumerate() {
            if i > 0 {
                f.write_str("; ")?;
            }

            write!(f, "{violation}")?;
        }

        Ok(())
    }
}

#[cfg(feature = "serde")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RangeViolation {
    pub(crate) field: &'static str,
    pub(crate) value: i32,
    pub(crate) min: i32,
    pub(crate) max: i32,
}

/// Describes an attribute value outside its inclusive allowable range.
#[cfg(feature = "serde")]
impl Display for RangeViolation {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(
            f,
            "{} must be between {} and {}, got {}",
            self.field, self.min, self.max, self.value
        )
    }
}

#[cfg(feature = "serde")]
impl Error for PoopValidationError {}
