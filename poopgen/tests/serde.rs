#![cfg(feature = "serde")]

use poopgen::{Accessory, MouthShape};

mod common {
    use rstest_reuse::template;

    #[template]
    #[rstest]
    #[case::unknown(r#""unknown""#)]
    #[case::empty(r#""""#)]
    #[case::number("42")]
    #[case::boolean("true")]
    #[case::null("null")]
    #[case::array("[]")]
    #[case::object("{}")]
    fn invalid_enum_cases(#[case] input: &str) {}
}

mod eye_shape {
    use super::common::invalid_enum_cases;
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

    #[apply(invalid_enum_cases)]
    #[case::uppercase(r#""Normal""#)]
    fn deserialize_invalid(#[case] input: &str) {
        assert!(serde_json::from_str::<EyeShape>(input).is_err());
    }
}

mod mouth_shape {
    use super::*;

    #[test]
    fn serialize() {
        assert_eq!(
            serde_json::to_string(&MouthShape::TongueOut).unwrap(),
            r#""tongue_out""#
        );
    }

    #[test]
    fn deserialize() {
        assert_eq!(
            serde_json::from_str::<MouthShape>(r#""tongue_out""#).unwrap(),
            MouthShape::TongueOut
        );
    }

    #[test]
    fn reject_unknown_variant() {
        assert!(serde_json::from_str::<MouthShape>(r#""invalid""#).is_err());
    }
}

mod accessory {
    use super::*;

    #[test]
    fn serialize() {
        assert_eq!(
            serde_json::to_string(&Accessory::TopHat).unwrap(),
            r#""top_hat""#
        );
    }

    #[test]
    fn deserialize() {
        assert_eq!(
            serde_json::from_str::<Accessory>(r#""top_hat""#).unwrap(),
            Accessory::TopHat
        );
    }

    #[test]
    fn reject_unknown_variant() {
        assert!(serde_json::from_str::<Accessory>(r#""invalid""#).is_err());
    }
}
