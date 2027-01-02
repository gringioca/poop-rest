use crate::poop::Poop;
use poopgen::{Accessory, EyeShape, limits, MouthShape, Rgb};
use serde::{Deserialize, Deserializer, de};
use utoipa::IntoParams;
use std::fmt::Display;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub(super) struct PoopQuery {
    pub(super) width: Option<u8>,
    pub(super) height: Option<u8>,
    pub(super) layers: Option<u8>,
    pub(super) layer_lines: Option<bool>,
    pub(super) tilt: Option<i8>,
    pub(super) hue: Option<u16>,
    pub(super) saturation: Option<u8>,
    pub(super) lightness: Option<u8>,
    pub(super) eye_shape: Option<EyeShape>,
    pub(super) eye_width: Option<u8>,
    pub(super) eye_height: Option<u8>,
    pub(super) eye_spacing: Option<u8>,
    pub(super) pupil_size: Option<u8>,
    pub(super) mouth_shape: Option<MouthShape>,
    pub(super) mouth_width: Option<u8>,
    pub(super) mouth_height: Option<u8>,
    /// Comma-separated accessories. An empty value removes all accessories.
    #[serde(default, deserialize_with = "deserialize_accessories")]
    #[param(value_type = Option<String>)]
    pub(super) accessories: Option<Vec<Accessory>>,
    /// Six-digit hexadecimal RGB color, or "none" for transparency.
    #[serde(default, deserialize_with = "deserialize_background")]
    #[param(value_type = Option<String>)]
    pub(super) background: Option<Option<Rgb>>,
}

impl PoopQuery {
    pub(super) fn apply_to(self, poop: &Poop) -> Poop {
        Poop {
            width: self.width.unwrap_or(poop.width),
            height: self.height.unwrap_or(poop.height),
            layers: self.layers.unwrap_or(poop.layers),
            layer_lines: self.layer_lines.unwrap_or(poop.layer_lines),
            tilt: self.tilt.unwrap_or(poop.tilt),
            hue: self.hue.unwrap_or(poop.hue),
            saturation: self.saturation.unwrap_or(poop.saturation),
            lightness: self.lightness.unwrap_or(poop.lightness),
            eye_shape: self.eye_shape.unwrap_or(poop.eye_shape),
            eye_width: self.eye_width.unwrap_or(poop.eye_width),
            eye_height: self.eye_height.unwrap_or(poop.eye_height),
            eye_spacing: self.eye_spacing.unwrap_or(poop.eye_spacing),
            pupil_size: self.pupil_size.unwrap_or(poop.pupil_size),
            mouth_shape: self.mouth_shape.unwrap_or(poop.mouth_shape),
            mouth_width: self.mouth_width.unwrap_or(poop.mouth_width),
            mouth_height: self.mouth_height.unwrap_or(poop.mouth_height),
            accessories: self.accessories.unwrap_or_else(|| poop.accessories.clone()),
            background: self.background.unwrap_or(poop.background),
        }
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        validate_range("width", self.width, limits::MIN_WIDTH, limits::MAX_WIDTH)?;
        validate_range("height", self.height, limits::MIN_HEIGHT, limits::MAX_HEIGHT)?;
        validate_range("layers", self.layers, limits::MIN_LAYERS, limits::MAX_LAYERS)?;
        validate_range("tilt", self.tilt, limits::MIN_TILT, limits::MAX_TILT)?;
        validate_range("hue", self.hue, limits::MIN_HUE, limits::MAX_HUE)?;
        validate_range("saturation", self.saturation, limits::MIN_SATURATION, limits::MAX_SATURATION)?;
        validate_range("lightness", self.lightness, limits::MIN_LIGHTNESS, limits::MAX_LIGHTNESS)?;
        validate_range("eye_width", self.eye_width, limits::MIN_EYE_WIDTH, limits::MAX_EYE_WIDTH)?;
        validate_range("eye_height", self.eye_height, limits::MIN_EYE_HEIGHT, limits::MAX_EYE_HEIGHT)?;
        validate_range("eye_spacing", self.eye_spacing, limits::MIN_EYE_SPACING, limits::MAX_EYE_SPACING)?;
        validate_range("pupil_size", self.pupil_size, limits::MIN_PUPIL_SIZE, limits::MAX_PUPIL_SIZE)?;
        validate_range("mouth_width", self.mouth_width, limits::MIN_MOUTH_WIDTH, limits::MAX_MOUTH_WIDTH)?;
        validate_range("mouth_height", self.mouth_height, limits::MIN_MOUTH_HEIGHT, limits::MAX_MOUTH_HEIGHT)?;

        Ok(())
    }
}

fn deserialize_accessories<'de, D>(deserializer: D) -> Result<Option<Vec<Accessory>>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = String::deserialize(deserializer)?;

    if value.is_empty() {
        return Ok(Some(Vec::new()));
    }

    value
        .split(',')
        .map(str::parse::<Accessory>)
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
        .map_err(de::Error::custom)
}

fn deserialize_background<'de, D>(deserializer: D) -> Result<Option<Option<Rgb>>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = String::deserialize(deserializer)?;

    if value == "none" {
        return Ok(Some(None));
    }

    value
        .parse::<Rgb>()
        .map(|rgb| Some(Some(rgb)))
        .map_err(de::Error::custom)
}

fn validate_range<T: Ord + Display>(
    name: &str,
    value: Option<T>,
    min: T,
    max: T,
) -> Result<(), String> {
    if let Some(value) = value {
        if value < min || value > max {
            return Err(format!(
                "{name} must be between {min} and {max}, got {value}"
            ));
        }
    }

    Ok(())
}
