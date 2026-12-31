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
