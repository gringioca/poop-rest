use crate::poop::Poop;
use poopgen::{Accessory, EyeShape, MouthShape, Rgb};
use serde::{Deserialize, Deserializer, de};
use utoipa::IntoParams;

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
        let mut new_poop = Poop {
            svg_url: String::default(),
            png_url: String::default(),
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
        };
        new_poop.add_urls(poop);
        new_poop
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
