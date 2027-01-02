use crate::defaults;
use strum::{Display, EnumString, VariantArray};

/// Visual characteristics of the poop.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub(crate) struct Attributes {
    /// Body width in percent (60–140, default 100).
    pub(crate) width: u8,
    /// Body height in percent (60–140, default 100).
    pub(crate) height: u8,
    /// Number of body layers (2–5, default 3).
    pub(crate) layers: u8,
    /// Draw curved lines at the layer seams (default false).
    pub(crate) layer_lines: bool,
    /// Clockwise tilt in degrees (−30–30, default 0).
    pub(crate) tilt: i8,
    /// HSL hue in degrees (0–359, default 25).
    pub(crate) hue: u16,
    /// HSL saturation in percent (0–100, default 60).
    pub(crate) saturation: u8,
    /// HSL lightness in percent (0–100, default 40).
    pub(crate) lightness: u8,
    /// Expression of the eyes (default [`EyeShape::Normal`]).
    pub(crate) eye_shape: EyeShape,
    /// Eye width in percent (50–150, default 100).
    pub(crate) eye_width: u8,
    /// Eye height in percent (50–150, default 100).
    pub(crate) eye_height: u8,
    /// Eye spacing in percent (60–140, default 100).
    pub(crate) eye_spacing: u8,
    /// Pupil size in percent when pupils are visible (50–150, default 100).
    pub(crate) pupil_size: u8,
    /// Expression of the mouth (default [`MouthShape::Smile`]).
    pub(crate) mouth_shape: MouthShape,
    /// Mouth width in percent (50–150, default 100).
    pub(crate) mouth_width: u8,
    /// Mouth height in percent (50–150, default 100).
    pub(crate) mouth_height: u8,
    /// Accessories to render. The first item in each conflicting group wins.
    pub(crate) accessories: Vec<Accessory>,
}

/// Eye expression. Happy and closed eyes have no pupils.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Display, EnumString, VariantArray)]
#[strum(serialize_all = "snake_case")]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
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

impl EyeShape {
    pub const ALL: &'static [Self] = &[
        EyeShape::Normal,
        EyeShape::Happy,
        EyeShape::Sleepy,
        EyeShape::Angry,
        EyeShape::Surprised,
        EyeShape::Closed,
        EyeShape::Crossed,
    ];
}

/// Mouth expression. Height scales the contours, including those of the line expressions.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Display, EnumString, VariantArray)]
#[strum(serialize_all = "snake_case")]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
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

impl MouthShape {
    pub const ALL: &'static [Self] = &[
        MouthShape::Smile,
        MouthShape::Grin,
        MouthShape::Neutral,
        MouthShape::Frown,
        MouthShape::Surprised,
        MouthShape::Smirk,
        MouthShape::TongueOut,
    ];
}

/// Wearable decorations. Repeated items render once. The conflicts are glasses
/// and sunglasses, the four kinds of headwear, and the bow tie and clock necklace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, EnumString, VariantArray)]
#[strum(serialize_all = "snake_case")]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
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

impl Accessory {
    pub const ALL: &'static [Self] = &[
        Accessory::Glasses,
        Accessory::Sunglasses,
        Accessory::TopHat,
        Accessory::Crown,
        Accessory::BowTie,
        Accessory::Mustache,
        Accessory::Halo,
        Accessory::Horns,
        Accessory::ClockNecklace,
    ];
}

impl Default for Attributes {
    fn default() -> Self {
        Self {
            width: defaults::WIDTH,
            height: defaults::HEIGHT,
            layers: defaults::LAYERS,
            layer_lines: defaults::LAYER_LINES,
            tilt: defaults::TILT,
            hue: defaults::HUE,
            saturation: defaults::SATURATION,
            lightness: defaults::LIGHTNESS,
            eye_shape: defaults::EYE_SHAPE,
            eye_width: defaults::EYE_WIDTH,
            eye_height: defaults::EYE_HEIGHT,
            eye_spacing: defaults::EYE_SPACING,
            pupil_size: defaults::PUPIL_SIZE,
            mouth_shape: defaults::MOUTH_SHAPE,
            mouth_width: defaults::MOUTH_WIDTH,
            mouth_height: defaults::MOUTH_HEIGHT,
            accessories: defaults::ACCESSORIES,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eye_shape_all_contains_every_variant() {
        assert_eq!(EyeShape::ALL, EyeShape::VARIANTS);
    }

    #[test]
    fn mouth_shape_all_contains_every_variant() {
        assert_eq!(MouthShape::ALL, MouthShape::VARIANTS);
    }

    #[test]
    fn accessory_all_contains_every_variant() {
        assert_eq!(Accessory::ALL, Accessory::VARIANTS);
    }
}
