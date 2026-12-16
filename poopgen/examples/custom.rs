#[path = "support/files.rs"]
mod files;

use poopgen::{Accessory, Attributes, EyeShape, MouthShape, RenderOptions, Rgb, render_svg};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let attributes = Attributes {
        width: 111,
        layers: 4,
        tilt: -9,
        hue: 278,
        saturation: 44,
        lightness: 42,
        eye_shape: EyeShape::Sleepy,
        mouth_shape: MouthShape::Smirk,
        accessories: vec![Accessory::Sunglasses, Accessory::ClockNecklace],
        ..Attributes::default()
    };
    let options = RenderOptions {
        background: Some(Rgb {
            r: 249,
            g: 229,
            b: 188,
        }),
    };
    let svg = render_svg(&attributes, &options)?;
    files::write("custom.svg", &svg)?;
    Ok(())
}
