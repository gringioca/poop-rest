mod accessories;
mod body;
mod eyes;
mod mouth;

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::{Attributes, Error};

const CANVAS: u16 = 400;
const CENTER: u16 = CANVAS / 2;

/// An RGB color with 8-bit red, green, and blue channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rgb {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

/// Canvas presentation options.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RenderOptions {
    /// Canvas fill. The default (`None`) leaves the canvas transparent.
    pub background: Option<Rgb>,
}

/// Render a standalone SVG deterministically from the supplied inputs.
///
/// # Errors
///
/// Returns an error when an attribute falls outside its valid range.
pub fn render_svg(attributes: &Attributes, options: &RenderOptions) -> Result<String, Error> {
    attributes.validate()?;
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
    Ok(svg)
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
