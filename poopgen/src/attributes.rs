use serde::{Deserialize, Serialize};

use crate::Error;

/// Visual characteristics of the poop. Omitted fields deserialize to their defaults.
///
/// Call [`Self::validate`] to check numeric ranges independently of rendering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Attributes {
    /// Body width in percent (60–140, default 100).
    pub width: u8,
    /// Body height in percent (60–140, default 100).
    pub height: u8,
    /// Number of body layers (2–5, default 3).
    pub layers: u8,
    /// Draw curved lines at the layer seams (default false).
    pub layer_lines: bool,
    /// Clockwise tilt in degrees (−30–30, default 0).
    pub tilt: i8,
    /// HSL hue in degrees (0–359, default 25).
    pub hue: u16,
    /// HSL saturation in percent (0–100, default 60).
    pub saturation: u8,
    /// HSL lightness in percent (0–100, default 40).
    pub lightness: u8,
    /// Expression of the eyes (default [`EyeShape::Normal`]).
    pub eye_shape: EyeShape,
    /// Eye width in percent (50–150, default 100).
    pub eye_width: u8,
    /// Eye height in percent (50–150, default 100).
    pub eye_height: u8,
    /// Eye spacing in percent (60–140, default 100).
    pub eye_spacing: u8,
    /// Pupil size in percent when pupils are visible (50–150, default 100).
    pub pupil_size: u8,
    /// Expression of the mouth (default [`MouthShape::Smile`]).
    pub mouth_shape: MouthShape,
    /// Mouth width in percent (50–150, default 100).
    pub mouth_width: u8,
    /// Mouth height in percent (50–150, default 100).
    pub mouth_height: u8,
    /// Accessories to render. The first item in each conflicting group wins.
    pub accessories: Vec<Accessory>,
}

/// Eye expression. Happy and closed eyes have no pupils.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EyeShape {
    #[default]
    Normal,
    Happy,
    Sleepy,
    Angry,
    Surprised,
    Closed,
    Crossed,
}

/// Mouth expression. Height scales the contours, including those of the line expressions.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouthShape {
    #[default]
    Smile,
    Grin,
    Neutral,
    Frown,
    Surprised,
    Smirk,
    TongueOut,
}

/// Wearable decorations. Repeated items render once. The conflicts are glasses
/// and sunglasses, the four kinds of headwear, and the bow tie and clock necklace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Accessory {
    Glasses,
    Sunglasses,
    TopHat,
    Crown,
    BowTie,
    Mustache,
    Halo,
    Horns,
    ClockNecklace,
}

impl Default for Attributes {
    fn default() -> Self {
        Self {
            width: 100,
            height: 100,
            layers: 3,
            layer_lines: false,
            tilt: 0,
            hue: 25,
            saturation: 60,
            lightness: 40,
            eye_shape: EyeShape::Normal,
            eye_width: 100,
            eye_height: 100,
            eye_spacing: 100,
            pupil_size: 100,
            mouth_shape: MouthShape::Smile,
            mouth_width: 100,
            mouth_height: 100,
            accessories: Vec::new(),
        }
    }
}

impl Attributes {
    /// Check every numeric range.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] for the first invalid field in declaration order.
    pub fn validate(&self) -> Result<(), Error> {
        for (attribute, value, min, max) in [
            ("width", self.width.into(), 60, 140),
            ("height", self.height.into(), 60, 140),
            ("layers", self.layers.into(), 2, 5),
            ("tilt", self.tilt.into(), -30, 30),
            ("hue", self.hue.into(), 0, 359),
            ("saturation", self.saturation.into(), 0, 100),
            ("lightness", self.lightness.into(), 0, 100),
            ("eye_width", self.eye_width.into(), 50, 150),
            ("eye_height", self.eye_height.into(), 50, 150),
            ("eye_spacing", self.eye_spacing.into(), 60, 140),
            ("pupil_size", self.pupil_size.into(), 50, 150),
            ("mouth_width", self.mouth_width.into(), 50, 150),
            ("mouth_height", self.mouth_height.into(), 50, 150),
        ] {
            if !(min..=max).contains(&value) {
                return Err(Error::OutOfRange {
                    attribute,
                    value,
                    min,
                    max,
                });
            }
        }
        Ok(())
    }
}
