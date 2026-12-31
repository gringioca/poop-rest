#![doc = include_str!("../README.md")]

mod attributes;
pub mod defaults;
pub mod errors;
pub mod limits;
mod poop;
mod render;
mod rgb;

pub use attributes::{Accessory, EyeShape, MouthShape};
pub use poop::Poop;
pub use rgb::Rgb;
