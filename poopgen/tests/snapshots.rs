use insta::assert_snapshot;
use poopgen::{Accessory, EyeShape, MouthShape, Poop, Rgb};
use rstest::rstest;

#[rstest]
#[case("default", Poop::new())]
#[case(
    "happy_grin",
    Poop::new()
.with_eye_shape(EyeShape::Happy)
.with_mouth_shape(MouthShape::Grin)
)]
#[case(
    "layer_separation",
    Poop::new()
.with_layers(5)
.with_layer_lines(true)
)]
#[case(
    "clock_necklace",
    Poop::new()
.with_accessory(Accessory::ClockNecklace)
)]
#[case(
    "accessory_combination",
    Poop::new()
.with_accessories(vec![Accessory::TopHat, Accessory::Glasses, Accessory::BowTie, Accessory::Mustache])
)]
#[case(
    "colored_background",
    Poop::new().with_background(Rgb { r: 213, g: 235, b: 227 })
)]
#[case(
    "wide_extreme",
    Poop::new()
.with_width(140)
.with_height(60)
.with_layers(2)
.with_tilt(30)
.with_hue(310)
.with_saturation(100)
.with_eye_width(150)
.with_eye_height(150)
.with_eye_spacing(60)
.with_pupil_size(150)
.with_mouth_width(150)
.with_mouth_height(150)
.with_mouth_shape(MouthShape::TongueOut)
.with_accessories(vec![Accessory::Horns, Accessory::Sunglasses, Accessory::ClockNecklace])
)]
#[case(
    "tall_extreme",
    Poop::new()
.with_width(60)
.with_height(140)
.with_layers(5)
.with_tilt(-30)
.with_lightness(6)
.with_eye_shape(EyeShape::Angry)
.with_mouth_shape(MouthShape::Frown)
.with_eye_spacing(140)
.with_eye_width(50)
.with_eye_height(50)
.with_accessory(Accessory::Halo)
)]
fn svg_snapshots(#[case] name: &str, #[case] poop: Poop) {
    assert_snapshot!(name, poop.to_svg());
}
