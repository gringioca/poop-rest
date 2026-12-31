#![cfg(feature = "serde")]

use poopgen::{Accessory, MouthShape};

mod eye_shape {
    use poopgen::EyeShape;
    use rstest::rstest;

    #[rstest]
    #[case::normal(EyeShape::Normal, r#""normal""#)]
    #[case::happy(EyeShape::Happy, r#""happy""#)]
    #[case::sleepy(EyeShape::Sleepy, r#""sleepy""#)]
    #[case::angry(EyeShape::Angry, r#""angry""#)]
    #[case::surprised(EyeShape::Surprised, r#""surprised""#)]
    #[case::closed(EyeShape::Closed, r#""closed""#)]
    #[case::crossed(EyeShape::Crossed, r#""crossed""#)]
    fn serialize(#[case] eye_shape: EyeShape, #[case] serialized: &str) {
        assert_eq!(serde_json::to_string(&eye_shape).unwrap(), serialized);
    }

    #[rstest]
    #[case::normal(EyeShape::Normal, r#""normal""#)]
    #[case::happy(EyeShape::Happy, r#""happy""#)]
    #[case::sleepy(EyeShape::Sleepy, r#""sleepy""#)]
    #[case::angry(EyeShape::Angry, r#""angry""#)]
    #[case::surprised(EyeShape::Surprised, r#""surprised""#)]
    #[case::closed(EyeShape::Closed, r#""closed""#)]
    #[case::crossed(EyeShape::Crossed, r#""crossed""#)]
    fn deserialize(#[case] eye_shape: EyeShape, #[case] serialized: &str) {
        assert_eq!(
            serde_json::from_str::<EyeShape>(serialized).unwrap(),
            eye_shape
        );
    }

    #[rstest]
    #[case::unknown(r#""unknown""#)]
    #[case::uppercase(r#""Normal""#)]
    #[case::empty(r#""""#)]
    #[case::number("42")]
    #[case::null("null")]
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
