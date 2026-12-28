use poopgen::{Accessory, EyeShape, MouthShape, Poop};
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
