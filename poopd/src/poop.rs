use poopgen::{Accessory, EyeShape, MouthShape, Rgb};
use serde::Serialize;
use std::fmt::{Display, Write};
use utoipa::ToSchema;

const DEFAULT_POOP_URL: &str = "https://poop.rest/api/poop";

#[derive(Serialize, ToSchema)]
pub(crate) struct Poop {
    pub(crate) svg_url: String,
    pub(crate) png_url: String,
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
            svg_url: format!("{DEFAULT_POOP_URL}.svg"),
            png_url: format!("{DEFAULT_POOP_URL}.png"),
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

    pub(crate) fn add_urls(&mut self, base: &Poop) {
        self.svg_url = self.to_url(".svg", base);
        self.png_url = self.to_url(".png", base);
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

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const BASE_URL: &str = "https://poop.rest/api/poop";

    #[rstest]
    #[case::width(
        Poop { width: 120, ..Poop::default() },
        "?width=120"
    )]
    #[case::height(
        Poop { height: 80, ..Poop::default() },
        "?height=80"
    )]
    #[case::layers(
        Poop { layers: 4, ..Poop::default() },
        "?layers=4"
    )]
    #[case::layer_lines(
        Poop { layer_lines: true, ..Poop::default() },
        "?layer_lines=true"
    )]
    #[case::tilt(
        Poop { tilt: -15, ..Poop::default() },
        "?tilt=-15"
    )]
    #[case::hue(
        Poop { hue: 240, ..Poop::default() },
        "?hue=240"
    )]
    #[case::saturation(
        Poop { saturation: 80, ..Poop::default() },
        "?saturation=80"
    )]
    #[case::lightness(
        Poop { lightness: 60, ..Poop::default() },
        "?lightness=60"
    )]
    #[case::eye_shape(
        Poop { eye_shape: EyeShape::Happy, ..Poop::default() },
        "?eye_shape=happy"
    )]
    #[case::eye_width(
        Poop { eye_width: 120, ..Poop::default() },
        "?eye_width=120"
    )]
    #[case::eye_height(
        Poop { eye_height: 80, ..Poop::default() },
        "?eye_height=80"
    )]
    #[case::eye_spacing(
        Poop { eye_spacing: 120, ..Poop::default() },
        "?eye_spacing=120"
    )]
    #[case::pupil_size(
        Poop { pupil_size: 80, ..Poop::default() },
        "?pupil_size=80"
    )]
    #[case::mouth_shape(
        Poop { mouth_shape: MouthShape::TongueOut, ..Poop::default() },
        "?mouth_shape=tongue_out"
    )]
    #[case::mouth_width(
        Poop { mouth_width: 120, ..Poop::default() },
        "?mouth_width=120"
    )]
    #[case::mouth_height(
        Poop { mouth_height: 80, ..Poop::default() },
        "?mouth_height=80"
    )]
    #[case::single_accessory(
        Poop {
            accessories: vec![Accessory::Glasses],
            ..Poop::default()
            },
        "?accessories=glasses"
    )]
    #[case::multiple_accessories(
        Poop {
            accessories: vec![
                Accessory::Glasses,
                Accessory::TopHat,
                Accessory::BowTie,
            ],
            ..Poop::default()
            },
        "?accessories=glasses,top_hat,bow_tie"
    )]
    #[case::background(
        Poop {
            background: Some(Rgb { r: 255, g: 128, b: 0 }),
            ..Poop::default()
            },
        "?background=FF8000"
    )]
    #[case::background_leading_zeros(
        Poop {
            background: Some(Rgb { r: 1, g: 2, b: 3 }),
            ..Poop::default()
            },
        "?background=010203"
    )]
    fn to_url_single_attribute(#[case] poop: Poop, #[case] expected_query: &str) {
        assert_eq!(
            poop.to_url("", &Poop::default()),
            format!("{BASE_URL}{expected_query}")
        );
    }

    #[rstest]
    #[case::json("")]
    #[case::svg(".svg")]
    #[case::png(".png")]
    fn to_url_default_poop(#[case] extension: &str) {
        assert_eq!(
            Poop::default().to_url(extension, &Poop::default()),
            format!("{BASE_URL}{extension}")
        );
    }

    #[rstest]
    #[case::json("")]
    #[case::svg(".svg")]
    #[case::png(".png")]
    fn to_url_with_extension_and_query(#[case] extension: &str) {
        let poop = Poop {
            width: 120,
            ..Poop::default()
        };

        assert_eq!(
            poop.to_url(extension, &Poop::default()),
            format!("{BASE_URL}{extension}?width=120")
        );
    }

    #[test]
    fn to_url_multiple_attributes() {
        let poop = Poop {
            width: 120,
            height: 80,
            tilt: -15,
            eye_shape: EyeShape::Happy,
            accessories: vec![Accessory::Glasses, Accessory::TopHat],
            background: Some(Rgb { r: 0, g: 0, b: 255 }),
            ..Poop::default()
        };

        assert_eq!(
            poop.to_url(".svg", &Poop::default()),
            concat!(
                "https://poop.rest/api/poop.svg",
                "?width=120",
                "&height=80",
                "&tilt=-15",
                "&eye_shape=happy",
                "&accessories=glasses,top_hat",
                "&background=0000FF",
            )
        );
    }

    #[test]
    fn to_url_all_attributes() {
        let poop = Poop {
            svg_url: format!("{DEFAULT_POOP_URL}.svg"),
            png_url: format!("{DEFAULT_POOP_URL}.png"),
            width: 120,
            height: 80,
            layers: 4,
            layer_lines: true,
            tilt: -15,
            hue: 240,
            saturation: 80,
            lightness: 60,
            eye_shape: EyeShape::Happy,
            eye_width: 120,
            eye_height: 80,
            eye_spacing: 120,
            pupil_size: 80,
            mouth_shape: MouthShape::TongueOut,
            mouth_width: 120,
            mouth_height: 80,
            accessories: vec![Accessory::Glasses, Accessory::TopHat],
            background: Some(Rgb {
                r: 255,
                g: 128,
                b: 0,
            }),
        };

        assert_eq!(
            poop.to_url(".svg", &Poop::default()),
            concat!(
                "https://poop.rest/api/poop.svg",
                "?width=120",
                "&height=80",
                "&layers=4",
                "&layer_lines=true",
                "&tilt=-15",
                "&hue=240",
                "&saturation=80",
                "&lightness=60",
                "&eye_shape=happy",
                "&eye_width=120",
                "&eye_height=80",
                "&eye_spacing=120",
                "&pupil_size=80",
                "&mouth_shape=tongue_out",
                "&mouth_width=120",
                "&mouth_height=80",
                "&accessories=glasses,top_hat",
                "&background=FF8000",
            )
        );
    }

    #[test]
    fn to_url_identical_to_base() {
        let poop = Poop {
            width: 120,
            height: 80,
            layer_lines: true,
            eye_shape: EyeShape::Happy,
            accessories: vec![Accessory::Glasses],
            background: Some(Rgb { r: 255, g: 0, b: 0 }),
            ..Poop::default()
        };

        assert_eq!(poop.to_url("", &poop), BASE_URL);
    }

    #[test]
    fn to_url_different_from_base() {
        let poop = Poop {
            width: 120,
            height: 80,
            ..Poop::default()
        };

        let base = Poop {
            width: 120,
            ..Poop::default()
        };

        assert_eq!(poop.to_url("", &base), format!("{BASE_URL}?height=80"));
    }

    #[test]
    fn to_url_reset_to_defaults() {
        let base = Poop {
            width: 120,
            layer_lines: true,
            eye_shape: EyeShape::Happy,
            ..Poop::default()
        };

        assert_eq!(
            Poop::default().to_url("", &base),
            format!("{BASE_URL}?width=100&layer_lines=false&eye_shape=normal")
        );
    }

    #[test]
    fn to_url_replace_accessories() {
        let base = Poop {
            accessories: vec![Accessory::Glasses],
            ..Poop::default()
        };

        let poop = Poop {
            accessories: vec![Accessory::TopHat, Accessory::BowTie],
            ..Poop::default()
        };

        assert_eq!(
            poop.to_url("", &base),
            format!("{BASE_URL}?accessories=top_hat,bow_tie")
        );
    }

    #[test]
    fn to_url_reorder_accessories() {
        let base = Poop {
            accessories: vec![Accessory::Glasses, Accessory::TopHat],
            ..Poop::default()
        };

        let poop = Poop {
            accessories: vec![Accessory::TopHat, Accessory::Glasses],
            ..Poop::default()
        };

        assert_eq!(
            poop.to_url("", &base),
            format!("{BASE_URL}?accessories=top_hat,glasses")
        );
    }

    #[test]
    fn to_url_remove_accessories() {
        let base = Poop {
            accessories: vec![Accessory::Glasses],
            ..Poop::default()
        };

        assert_eq!(
            Poop::default().to_url("", &base),
            format!("{BASE_URL}?accessories=")
        );
    }

    #[test]
    fn to_url_replace_background() {
        let base = Poop {
            background: Some(Rgb { r: 255, g: 0, b: 0 }),
            ..Poop::default()
        };

        let poop = Poop {
            background: Some(Rgb { r: 0, g: 255, b: 0 }),
            ..Poop::default()
        };

        assert_eq!(
            poop.to_url("", &base),
            format!("{BASE_URL}?background=00FF00")
        );
    }

    #[test]
    fn to_url_remove_background() {
        let base = Poop {
            background: Some(Rgb { r: 255, g: 0, b: 0 }),
            ..Poop::default()
        };

        assert_eq!(
            Poop::default().to_url("", &base),
            format!("{BASE_URL}?background=none")
        );
    }

    #[test]
    fn to_url_remove_accessories_and_background() {
        let base = Poop {
            accessories: vec![Accessory::Glasses],
            background: Some(Rgb { r: 255, g: 0, b: 0 }),
            ..Poop::default()
        };

        assert_eq!(
            Poop::default().to_url("", &base),
            format!("{BASE_URL}?accessories=&background=none")
        );
    }

    #[test]
    fn to_url_remove_accessories_and_replace_background() {
        let base = Poop {
            accessories: vec![Accessory::Glasses],
            ..Poop::default()
        };

        let poop = Poop {
            background: Some(Rgb { r: 255, g: 0, b: 0 }),
            ..Poop::default()
        };

        assert_eq!(
            poop.to_url("", &base),
            format!("{BASE_URL}?accessories=&background=FF0000")
        );
    }
}
