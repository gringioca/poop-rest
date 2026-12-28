use poopgen::{Accessory, EyeShape, MouthShape, Poop, Rgb};
use rstest::rstest;

#[test]
fn default_attributes() {
    let poop = Poop::new();
    assert_eq!(poop.width(), 100);
    assert_eq!(poop.height(), 100);
    assert_eq!(poop.layers(), 3);
    assert!(!poop.layer_lines());
    assert_eq!(poop.tilt(), 0);
    assert_eq!(poop.hue(), 25);
    assert_eq!(poop.saturation(), 60);
    assert_eq!(poop.lightness(), 40);
    assert_eq!(poop.eye_shape(), EyeShape::Normal);
    assert_eq!(poop.eye_width(), 100);
    assert_eq!(poop.eye_height(), 100);
    assert_eq!(poop.eye_spacing(), 100);
    assert_eq!(poop.pupil_size(), 100);
    assert_eq!(poop.mouth_shape(), MouthShape::Smile);
    assert_eq!(poop.mouth_width(), 100);
    assert_eq!(poop.mouth_height(), 100);
    assert!(poop.accessories().is_empty());
}

#[rstest]
#[case::eye(serde_json::from_str::<EyeShape>(r#""wide""#).is_err())]
#[case::mouth(serde_json::from_str::<MouthShape>(r#""flat""#).is_err())]
#[case::accessory(serde_json::from_str::<Accessory>(r#""monocle""#).is_err())]
fn invalid_enum_values(#[case] rejected: bool) {
    assert!(rejected);
}

#[test]
fn builder_chains_and_preserves_attributes() {
    // Given
    let background = Rgb { r: 1, g: 2, b: 3 };

    // When
    let poop = Poop::new()
        .with_width(110)
        .with_height(120)
        .with_layers(4)
        .with_layer_lines(true)
        .with_tilt(-15)
        .with_hue(180)
        .with_saturation(75)
        .with_lightness(55)
        .with_eye_shape(EyeShape::Happy)
        .with_eye_width(80)
        .with_eye_height(90)
        .with_eye_spacing(115)
        .with_pupil_size(130)
        .with_mouth_shape(MouthShape::Grin)
        .with_mouth_width(140)
        .with_mouth_height(70)
        .with_accessories(vec![Accessory::Glasses, Accessory::TopHat])
        .with_accessory(Accessory::ClockNecklace)
        .with_background(background);

    // Then
    assert_eq!(110, poop.width());
    assert_eq!(120, poop.height());
    assert_eq!(4, poop.layers());
    assert!(poop.layer_lines());
    assert_eq!(-15, poop.tilt());
    assert_eq!(180, poop.hue());
    assert_eq!(75, poop.saturation());
    assert_eq!(55, poop.lightness());
    assert_eq!(EyeShape::Happy, poop.eye_shape());
    assert_eq!(80, poop.eye_width());
    assert_eq!(90, poop.eye_height());
    assert_eq!(115, poop.eye_spacing());
    assert_eq!(130, poop.pupil_size());
    assert_eq!(MouthShape::Grin, poop.mouth_shape());
    assert_eq!(140, poop.mouth_width());
    assert_eq!(70, poop.mouth_height());
    assert_eq!(
        &[
            Accessory::Glasses,
            Accessory::TopHat,
            Accessory::ClockNecklace,
        ],
        poop.accessories()
    );
    assert_eq!(Some(background), poop.background());

    // Verify that removing the background preserves every attribute.
    let poop = poop.without_background();

    assert_eq!(None, poop.background());
    assert_eq!(110, poop.width());
    assert_eq!(120, poop.height());
    assert_eq!(4, poop.layers());
    assert!(poop.layer_lines());
    assert_eq!(-15, poop.tilt());
    assert_eq!(180, poop.hue());
    assert_eq!(75, poop.saturation());
    assert_eq!(55, poop.lightness());
    assert_eq!(EyeShape::Happy, poop.eye_shape());
    assert_eq!(80, poop.eye_width());
    assert_eq!(90, poop.eye_height());
    assert_eq!(115, poop.eye_spacing());
    assert_eq!(130, poop.pupil_size());
    assert_eq!(MouthShape::Grin, poop.mouth_shape());
    assert_eq!(140, poop.mouth_width());
    assert_eq!(70, poop.mouth_height());
    assert_eq!(
        &[
            Accessory::Glasses,
            Accessory::TopHat,
            Accessory::ClockNecklace,
        ],
        poop.accessories()
    );
}
