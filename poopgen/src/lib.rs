#![doc = include_str!("../README.md")]

mod attributes;
pub mod limits;
mod poop;
mod render;

pub use attributes::{Accessory, Attributes, EyeShape, MouthShape};
pub use poop::Poop;
pub use render::{RenderOptions, Rgb, render_svg};
