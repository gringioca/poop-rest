#[path = "support/files.rs"]
mod files;

use poopgen::{Attributes, RenderOptions, render_svg};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let svg = render_svg(&Attributes::default(), &RenderOptions::default())?;
    files::write("default.svg", &svg)?;
    Ok(())
}
