#![doc = include_str!("../README.md")]

mod attributes;
mod error;
mod render;

pub use attributes::{Accessory, Attributes, EyeShape, MouthShape};
pub use error::Error;
pub use render::{RenderOptions, Rgb, render_svg};
