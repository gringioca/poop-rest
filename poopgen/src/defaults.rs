use crate::{Accessory, EyeShape, MouthShape};

pub const WIDTH: u8 = 100;
pub const HEIGHT: u8 = 100;
pub const LAYERS: u8 = 3;
pub const LAYER_LINES: bool = false;
pub const TILT: i8 = 0;
pub const HUE: u16 = 25;
pub const SATURATION: u8 = 60;
pub const LIGHTNESS: u8 = 40;
pub const EYE_SHAPE: EyeShape = EyeShape::Normal;
pub const EYE_WIDTH: u8 = 100;
pub const EYE_HEIGHT: u8 = 100;
pub const EYE_SPACING: u8 = 100;
pub const PUPIL_SIZE: u8 = 100;
pub const MOUTH_SHAPE: MouthShape = MouthShape::Smile;
pub const MOUTH_WIDTH: u8 = 100;
pub const MOUTH_HEIGHT: u8 = 100;
pub const ACCESSORIES: Vec<Accessory> = Vec::new();
