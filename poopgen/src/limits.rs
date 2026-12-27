//! Inclusive limits for numeric poop attributes.
//!
//! These bounds define the supported ranges used by the builders on
//! [`Poop`](crate::Poop).

/// Minimum body width as a percentage of the nominal body width.
pub const MIN_WIDTH: u8 = 60;
/// Maximum body width as a percentage of the nominal body width.
pub const MAX_WIDTH: u8 = 140;

/// Minimum body height as a percentage of the nominal body height.
pub const MIN_HEIGHT: u8 = 60;
/// Maximum body height as a percentage of the nominal body height.
pub const MAX_HEIGHT: u8 = 140;

/// Minimum number of body layers.
pub const MIN_LAYERS: u8 = 2;
/// Maximum number of body layers.
pub const MAX_LAYERS: u8 = 5;

/// Minimum tilt angle in degrees (negative values tilt counterclockwise).
pub const MIN_TILT: i8 = -30;
/// Maximum tilt angle in degrees (negative values tilt counterclockwise).
pub const MAX_TILT: i8 = 30;

/// Minimum HSL hue in degrees.
pub const MIN_HUE: u16 = 0;
/// Maximum HSL hue in degrees.
pub const MAX_HUE: u16 = 359;

/// Minimum HSL saturation as a percentage.
pub const MIN_SATURATION: u8 = 0;
/// Maximum HSL saturation as a percentage.
pub const MAX_SATURATION: u8 = 100;

/// Minimum HSL lightness as a percentage.
pub const MIN_LIGHTNESS: u8 = 0;
/// Maximum HSL lightness as a percentage.
pub const MAX_LIGHTNESS: u8 = 100;

/// Minimum eye width as a percentage of the nominal eye width.
pub const MIN_EYE_WIDTH: u8 = 50;
/// Maximum eye width as a percentage of the nominal eye width.
pub const MAX_EYE_WIDTH: u8 = 150;

/// Minimum eye height as a percentage of the nominal eye height.
pub const MIN_EYE_HEIGHT: u8 = 50;
/// Maximum eye height as a percentage of the nominal eye height.
pub const MAX_EYE_HEIGHT: u8 = 150;

/// Minimum eye spacing as a percentage of the nominal eye spacing.
pub const MIN_EYE_SPACING: u8 = 60;
/// Maximum eye spacing as a percentage of the nominal eye spacing.
pub const MAX_EYE_SPACING: u8 = 140;

/// Minimum pupil size as a percentage of the nominal pupil size.
pub const MIN_PUPIL_SIZE: u8 = 50;
/// Maximum pupil size as a percentage of the nominal pupil size.
pub const MAX_PUPIL_SIZE: u8 = 150;

/// Minimum mouth width as a percentage of the nominal mouth width.
pub const MIN_MOUTH_WIDTH: u8 = 50;
/// Maximum mouth width as a percentage of the nominal mouth width.
pub const MAX_MOUTH_WIDTH: u8 = 150;

/// Minimum mouth height as a percentage of the nominal mouth height.
pub const MIN_MOUTH_HEIGHT: u8 = 50;
/// Maximum mouth height as a percentage of the nominal mouth height.
pub const MAX_MOUTH_HEIGHT: u8 = 150;
