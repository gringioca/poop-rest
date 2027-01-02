use poopgen::{Accessory, EyeShape, MouthShape, Rgb};
use serde::Serialize;
use std::fmt::{Display, Write};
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

fn append_non_default_param<T: Display + PartialEq>(
    url: &mut String,
    name: &str,
    value: T,
    default: T,
) {
    if value != default {
        append_param(url, name, value)
    }
}

fn append_param(url: &mut String, name: &str, value: impl Display) {
    let separator = if url.contains('?') { '&' } else { '?' };

    write!(url, "{separator}{name}={value}").unwrap();
}

fn append_param_list(url: &mut String, name: &str, values: &[impl Display]) {
    if let Some((first, rest)) = values.split_first() {
        append_param(url, name, first);

        for val in rest {
            write!(url, ",{val}").unwrap();
        }
    } else {
        append_param(url, name, "");
    }
}

impl Poop {
    //TODO: Remove once to_url is used.
    #[allow(dead_code)]
    fn to_url(&self, extension: &str, base: &Poop) -> String {
        let mut url = format!("https://poop.rest/api/poop{extension}");

        append_non_default_param(&mut url, "width", self.width, base.width);
        append_non_default_param(&mut url, "height", self.height, base.height);
        append_non_default_param(&mut url, "layers", self.layers, base.layers);
        append_non_default_param(&mut url, "layer_lines", self.layer_lines, base.layer_lines);
        append_non_default_param(&mut url, "tilt", self.tilt, base.tilt);
        append_non_default_param(&mut url, "hue", self.hue, base.hue);
        append_non_default_param(&mut url, "saturation", self.saturation, base.saturation);
        append_non_default_param(&mut url, "lightness", self.lightness, base.lightness);
        append_non_default_param(&mut url, "eye_shape", self.eye_shape, base.eye_shape);
        append_non_default_param(&mut url, "eye_width", self.eye_width, base.eye_width);
        append_non_default_param(&mut url, "eye_height", self.eye_height, base.eye_height);
        append_non_default_param(&mut url, "eye_spacing", self.eye_spacing, base.eye_spacing);
        append_non_default_param(&mut url, "pupil_size", self.pupil_size, base.pupil_size);
        append_non_default_param(&mut url, "mouth_shape", self.mouth_shape, base.mouth_shape);
        append_non_default_param(&mut url, "mouth_width", self.mouth_width, base.mouth_width);
        append_non_default_param(
            &mut url,
            "mouth_height",
            self.mouth_height,
            base.mouth_height,
        );
        if self.accessories != base.accessories {
            append_param_list(&mut url, "accessories", &self.accessories);
        }

        if self.background != base.background {
            match self.background {
                Some(background) => append_param(&mut url, "background", background),
                None => append_param(&mut url, "background", "none"),
            }
        }

        url
    }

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
