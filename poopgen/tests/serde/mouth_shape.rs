use super::common::invalid_enum_cases;
use poopgen::MouthShape;
use rstest::rstest;
use rstest_reuse::{self, apply, template};

#[template]
#[rstest]
#[case::smile(MouthShape::Smile, r#""smile""#)]
#[case::grin(MouthShape::Grin, r#""grin""#)]
#[case::neutral(MouthShape::Neutral, r#""neutral""#)]
#[case::frown(MouthShape::Frown, r#""frown""#)]
#[case::surprised(MouthShape::Surprised, r#""surprised""#)]
#[case::smirk(MouthShape::Smirk, r#""smirk""#)]
#[case::tongue_out(MouthShape::TongueOut, r#""tongue_out""#)]
fn mouth_shape_cases(#[case] mouth_shape: MouthShape, #[case] serialized: &str) {}

#[apply(mouth_shape_cases)]
fn serialize(#[case] mouth_shape: MouthShape, #[case] serialized: &str) {
    assert_eq!(serde_json::to_string(&mouth_shape).unwrap(), serialized);
}

#[apply(mouth_shape_cases)]
fn deserialize(#[case] mouth_shape: MouthShape, #[case] serialized: &str) {
    assert_eq!(
        serde_json::from_str::<MouthShape>(serialized).unwrap(),
        mouth_shape
    );
}

#[apply(invalid_enum_cases)]
#[case::uppercase(r#""Smile""#)]
#[case::camel_case(r#""tongueOut""#)]
fn deserialize_invalid(#[case] input: &str) {
    assert!(serde_json::from_str::<MouthShape>(input).is_err());
}
