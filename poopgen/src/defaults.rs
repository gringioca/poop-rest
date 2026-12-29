//! Default attribute values for poop generation.

use crate::{Accessory, EyeShape, MouthShape};

/// Default body width.
pub const WIDTH: u8 = 100;

/// Default body height.
pub const HEIGHT: u8 = 100;

/// Default number of body layers.
pub const LAYERS: u8 = 3;

/// Whether lines separating body layers are displayed by default.
pub const LAYER_LINES: bool = false;

/// Default body tilt in degrees.
pub const TILT: i8 = 0;

/// Default body color hue in degrees.
pub const HUE: u16 = 25;

/// Default body color saturation as a percentage.
pub const SATURATION: u8 = 60;

/// Default body color lightness as a percentage.
pub const LIGHTNESS: u8 = 40;

/// Default eye shape.
pub const EYE_SHAPE: EyeShape = EyeShape::Normal;

/// Default relative eye width.
pub const EYE_WIDTH: u8 = 100;

/// Default relative eye height.
pub const EYE_HEIGHT: u8 = 100;

/// Default relative spacing between the eyes.
pub const EYE_SPACING: u8 = 100;

/// Default relative pupil size.
pub const PUPIL_SIZE: u8 = 100;

/// Default mouth shape.
pub const MOUTH_SHAPE: MouthShape = MouthShape::Smile;

/// Default relative mouth width.
pub const MOUTH_WIDTH: u8 = 100;

/// Default relative mouth height.
pub const MOUTH_HEIGHT: u8 = 100;

/// Default collection of accessories (empty).
pub const ACCESSORIES: Vec<Accessory> = Vec::new();
