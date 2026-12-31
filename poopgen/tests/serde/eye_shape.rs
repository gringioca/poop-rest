use super::common::invalid_string_cases;
use poopgen::EyeShape;
use rstest::rstest;
use rstest_reuse::{self, apply, template};

#[template]
#[rstest]
#[case::normal(EyeShape::Normal, r#""normal""#)]
#[case::happy(EyeShape::Happy, r#""happy""#)]
#[case::sleepy(EyeShape::Sleepy, r#""sleepy""#)]
#[case::angry(EyeShape::Angry, r#""angry""#)]
#[case::surprised(EyeShape::Surprised, r#""surprised""#)]
#[case::closed(EyeShape::Closed, r#""closed""#)]
#[case::crossed(EyeShape::Crossed, r#""crossed""#)]
fn eye_shape_cases(#[case] eye_shape: EyeShape, #[case] serialized: &str) {}

#[apply(eye_shape_cases)]
fn serialize(#[case] eye_shape: EyeShape, #[case] serialized: &str) {
    assert_eq!(serde_json::to_string(&eye_shape).unwrap(), serialized);
}

#[apply(eye_shape_cases)]
fn deserialize(#[case] eye_shape: EyeShape, #[case] serialized: &str) {
    assert_eq!(
        serde_json::from_str::<EyeShape>(serialized).unwrap(),
        eye_shape
    );
}

#[test]
fn deserialize_externally_tagged() {
    assert_eq!(
        serde_json::from_str::<EyeShape>(r#"{"normal": null}"#).unwrap(),
        EyeShape::Normal
    );
}

#[apply(invalid_string_cases)]
#[case::uppercase(r#""Normal""#)]
fn deserialize_invalid(#[case] input: &str) {
    assert!(serde_json::from_str::<EyeShape>(input).is_err());
}
