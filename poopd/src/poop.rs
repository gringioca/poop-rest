use poopgen::{Accessory, EyeShape, MouthShape, Rgb};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub(crate) struct Poop {
    pub(crate) width: u8,
    pub(crate) height: u8,
    pub(crate) layers: u8,
    pub(crate) layer_lines: bool,
    pub(crate) tilt: i8,
    pub(crate) hue: u16,
    pub(crate) saturation: u8,
    pub(crate) lightness: u8,
    pub(crate) eye_shape: EyeShape,
    pub(crate) eye_width: u8,
    pub(crate) eye_height: u8,
    pub(crate) eye_spacing: u8,
    pub(crate) pupil_size: u8,
    pub(crate) mouth_shape: MouthShape,
    pub(crate) mouth_width: u8,
    pub(crate) mouth_height: u8,
    pub(crate) accessories: Vec<Accessory>,
    pub(crate) background: Option<Rgb>,
}

impl From<poopgen::Poop> for Poop {
    fn from(value: poopgen::Poop) -> Self {
        Self {
            width: value.width(),
            height: value.height(),
            layers: value.layers(),
            layer_lines: value.layer_lines(),
            tilt: value.tilt(),
            hue: value.hue(),
            saturation: value.saturation(),
            lightness: value.lightness(),
            eye_shape: value.eye_shape(),
            eye_width: value.eye_width(),
            eye_height: value.eye_height(),
            eye_spacing: value.eye_spacing(),
            pupil_size: value.pupil_size(),
            mouth_shape: value.mouth_shape(),
            mouth_width: value.mouth_width(),
            mouth_height: value.mouth_height(),
            accessories: value.accessories().to_owned(),
            background: value.background(),
        }
    }
}

impl Default for Poop {
    fn default() -> Self {
        Self::from(poopgen::Poop::default())
    }
}

impl Poop {
    // TODO: Remove once this is used in an endpoint (/api/poop.svg planned first)
    #[allow(dead_code)]
    fn to_poopgen(&self) -> poopgen::Poop {
        let poop = poopgen::Poop::new()
            .with_width(self.width)
            .with_height(self.height)
            .with_layers(self.layers)
            .with_layer_lines(self.layer_lines)
            .with_tilt(self.tilt)
            .with_hue(self.hue)
            .with_saturation(self.saturation)
            .with_lightness(self.lightness)
            .with_eye_shape(self.eye_shape)
            .with_eye_width(self.eye_width)
            .with_eye_height(self.eye_height)
            .with_eye_spacing(self.eye_spacing)
            .with_pupil_size(self.pupil_size)
            .with_mouth_shape(self.mouth_shape)
            .with_mouth_width(self.mouth_width)
            .with_mouth_height(self.mouth_height)
            .with_accessories(self.accessories.to_owned());
        match self.background {
            Some(background) => poop.with_background(background),
            None => poop,
        }
    }
}
