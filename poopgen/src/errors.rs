use std::error;
use std::fmt;

/// Error returned when parsing an invalid hexadecimal RGB color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseRgbError;

impl fmt::Display for ParseRgbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected a six-digit hexadecimal RGB color with an optional '#' prefix")
    }
}

impl error::Error for ParseRgbError {}
