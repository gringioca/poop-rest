#![doc = include_str!("../README.md")]

mod attributes;
mod error;
pub mod limits;
mod poop;
mod render;

pub use attributes::{Accessory, Attributes, EyeShape, MouthShape};
pub use error::Error;
pub use poop::Poop;
pub use render::{RenderOptions, Rgb, render_svg};
