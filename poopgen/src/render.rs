mod accessories;
mod body;
mod eyes;
mod mouth;

use std::fmt::Write as _;

use crate::attributes::Attributes;
use crate::errors::ParseRgbError;

const CANVAS: u16 = 400;
const CENTER: u16 = CANVAS / 2;

/// An RGB color with 8-bit red, green, and blue channels.
///
/// Accepts six-digit hexadecimal strings with an optional `#` prefix
/// when parsing. Both uppercase and lowercase digits are supported.
///
/// Formats as six uppercase hexadecimal digits without a `#` prefix.
/// With the `serde` feature, serialization uses the same string as
/// [`Display`](std::fmt::Display) and deserialization uses the same parsing
/// rules as [`FromStr`](std::str::FromStr).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl std::str::FromStr for Rgb {
    type Err = ParseRgbError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let hex = input.strip_prefix('#').unwrap_or(input);

        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ParseRgbError);
        }

        Ok(Self {
            r: u8::from_str_radix(&hex[0..2], 16).map_err(|_| ParseRgbError)?,
            g: u8::from_str_radix(&hex[2..4], 16).map_err(|_| ParseRgbError)?,
            b: u8::from_str_radix(&hex[4..6], 16).map_err(|_| ParseRgbError)?,
        })
    }
}

impl std::fmt::Display for Rgb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Rgb {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Rgb {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let input = String::deserialize(deserializer)?;

        input.parse::<Rgb>().map_err(serde::de::Error::custom)
    }
}

/// Canvas presentation options.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub(crate) struct RenderOptions {
    /// Canvas fill. The default (`None`) leaves the canvas transparent.
    pub(crate) background: Option<Rgb>,
}

/// Render a standalone SVG deterministically from the supplied inputs.
///
/// Assumes all attributes are within their supported ranges.
pub(crate) fn render_svg(attributes: &Attributes, options: &RenderOptions) -> String {
    let mut svg = String::new();
    writeln!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{CANVAS}" height="{CANVAS}" viewBox="0 0 {CANVAS} {CANVAS}">"#
    )
    .unwrap();
    if let Some(Rgb { r, g, b }) = options.background {
        writeln!(
            svg,
            r##"<rect class="background" width="{CANVAS}" height="{CANVAS}" fill="#{r:02x}{g:02x}{b:02x}"/>"##
        )
        .unwrap();
    }
    let width = percent(attributes.width);
    let height = percent(attributes.height);
    let tilt = attributes.tilt;
    writeln!(
        svg,
        r#"<g transform="translate({CENTER} {CENTER}) rotate({tilt}) scale({width:.2} {height:.2})">"#
    )
    .unwrap();
    let accessories = accessories::Accessories::select(&attributes.accessories);
    let eyes = eyes::Eyes::new(attributes);
    accessories.behind_body(&mut svg);
    body::render(&mut svg, attributes);
    eyes.render(&mut svg, attributes);
    let mouth_y = if accessories.mustache {
        if attributes.mouth_shape == crate::MouthShape::TongueOut {
            59
        } else {
            64
        }
    } else {
        54
    };
    mouth::render(&mut svg, attributes, mouth_y);
    accessories.foreground(&mut svg, &eyes, width, height);
    svg.push_str("</g>\n</svg>\n");
    svg
}

fn face_ink(attributes: &Attributes) -> &'static str {
    if attributes.lightness < 20 {
        "#e6bdab"
    } else {
        "#4a2520"
    }
}

fn percent(value: u8) -> f64 {
    f64::from(value) / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use rstest_reuse::{self, apply, template};

    #[template]
    #[rstest]
    #[case::black(Rgb { r: 0, g: 0, b: 0 }, "000000")]
    #[case::white(Rgb { r: 255, g: 255, b: 255 }, "FFFFFF")]
    #[case::red(Rgb { r: 255, g: 0, b: 0 }, "FF0000")]
    #[case::green(Rgb { r: 0, g: 255, b: 0 }, "00FF00")]
    #[case::blue(Rgb { r: 0, g: 0, b: 255 }, "0000FF")]
    #[case::orange(Rgb { r: 255, g: 128, b: 0 }, "FF8000")]
    #[case::leading_zeros(Rgb { r: 1, g: 2, b: 3 }, "010203")]
    fn rgb_cases(#[case] rgb: Rgb, #[case] hex: &str) {}

    #[apply(rgb_cases)]
    fn display(#[case] rgb: Rgb, #[case] hex: &str) {
        assert_eq!(rgb.to_string(), hex);
    }

    #[apply(rgb_cases)]
    #[case::lowercase(Rgb { r: 255, g: 255, b: 255 }, "ffffff")]
    #[case::prefixed(Rgb { r: 255, g: 255, b: 255 }, "#FFFFFF")]
    #[case::prefixed_lowercase(Rgb { r: 255, g: 255, b: 255 }, "#ffffff")]
    #[case::mixed_case(Rgb { r: 171, g: 205, b: 239 }, "aBcDeF")]
    fn from_str(#[case] rgb: Rgb, #[case] hex: &str) {
        assert_eq!(hex.parse::<Rgb>().unwrap(), rgb);
    }

    #[rstest]
    #[case::empty("")]
    #[case::prefix_only("#")]
    #[case::too_short("FFFFF")]
    #[case::too_long("FFFFFFF")]
    #[case::shorthand("FFF")]
    #[case::alpha_channel("FFFFFFFF")]
    #[case::invalid_character("GGGGGG")]
    #[case::double_prefix("##FFFFFF")]
    #[case::leading_whitespace(" FFFFFF")]
    #[case::trailing_whitespace("FFFFFF ")]
    #[case::positive_sign("+F0000")]
    #[case::negative_sign("-F0000")]
    #[case::unicode("é1234")]
    #[case::unicode_across_byte_boundary("1é123")]
    fn from_str_invalid(#[case] hex: &str) {
        assert_eq!(hex.parse::<Rgb>(), Err(ParseRgbError));
    }
}
