use insta::assert_snapshot;
use poopgen::{Accessory, Attributes, EyeShape, MouthShape, RenderOptions, Rgb, render_svg};
use rstest::rstest;

#[rstest]
#[case("default", Attributes::default(), RenderOptions::default())]
#[case(
    "happy_grin",
    Attributes { eye_shape: EyeShape::Happy, mouth_shape: MouthShape::Grin, ..Attributes::default() },
    RenderOptions::default()
)]
#[case(
    "layer_separation",
    Attributes { layers: 5, layer_lines: true, ..Attributes::default() },
    RenderOptions::default()
)]
#[case(
    "clock_necklace",
    Attributes { accessories: vec![Accessory::ClockNecklace], ..Attributes::default() },
    RenderOptions::default()
)]
#[case(
    "accessory_combination",
    Attributes {
        accessories: vec![Accessory::TopHat, Accessory::Glasses, Accessory::BowTie, Accessory::Mustache],
        ..Attributes::default()
    },
    RenderOptions::default()
)]
#[case(
    "colored_background",
    Attributes::default(),
    RenderOptions { background: Some(Rgb { r: 213, g: 235, b: 227 }) }
)]
#[case(
    "wide_extreme",
    Attributes {
        width: 140, height: 60, layers: 2, tilt: 30, hue: 310, saturation: 100,
        eye_width: 150, eye_height: 150, eye_spacing: 60, pupil_size: 150,
        mouth_width: 150, mouth_height: 150, mouth_shape: MouthShape::TongueOut,
        accessories: vec![Accessory::Horns, Accessory::Sunglasses, Accessory::ClockNecklace],
        ..Attributes::default()
    },
    RenderOptions::default()
)]
#[case(
    "tall_extreme",
    Attributes {
        width: 60, height: 140, layers: 5, tilt: -30, lightness: 6,
        eye_shape: EyeShape::Angry, mouth_shape: MouthShape::Frown,
        eye_spacing: 140, eye_width: 50, eye_height: 50,
        accessories: vec![Accessory::Halo],
        ..Attributes::default()
    },
    RenderOptions::default()
)]
fn svg_snapshots(
    #[case] name: &str,
    #[case] attributes: Attributes,
    #[case] options: RenderOptions,
) {
    assert_snapshot!(name, render_svg(&attributes, &options).unwrap());
}
