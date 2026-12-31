#![cfg(feature = "serde")]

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
}

mod accessory {
    use super::common::invalid_enum_cases;
    use poopgen::Accessory;
    use rstest::rstest;
    use rstest_reuse::{self, apply, template};

    #[template]
    #[rstest]
    #[case::glasses(Accessory::Glasses, r#""glasses""#)]
    #[case::sunglasses(Accessory::Sunglasses, r#""sunglasses""#)]
    #[case::top_hat(Accessory::TopHat, r#""top_hat""#)]
    #[case::crown(Accessory::Crown, r#""crown""#)]
    #[case::bow_tie(Accessory::BowTie, r#""bow_tie""#)]
    #[case::mustache(Accessory::Mustache, r#""mustache""#)]
    #[case::halo(Accessory::Halo, r#""halo""#)]
    #[case::horns(Accessory::Horns, r#""horns""#)]
    #[case::clock_necklace(Accessory::ClockNecklace, r#""clock_necklace""#)]
    fn accessory_cases(#[case] accessory: Accessory, #[case] serialized: &str) {}

    #[apply(accessory_cases)]
    fn serialize(#[case] accessory: Accessory, #[case] serialized: &str) {
        assert_eq!(serde_json::to_string(&accessory).unwrap(), serialized);
    }

    #[apply(accessory_cases)]
    fn deserialize(#[case] accessory: Accessory, #[case] serialized: &str) {
        assert_eq!(
            serde_json::from_str::<Accessory>(serialized).unwrap(),
            accessory
        );
    }

    #[apply(invalid_enum_cases)]
    #[case::uppercase(r#""Glasses""#)]
    #[case::camel_case(r#""bowTie""#)]
    fn deserialize_invalid(#[case] input: &str) {
        assert!(serde_json::from_str::<Accessory>(input).is_err());
    }
}

mod rgb {
    use poopgen::Rgb;
    use rstest::rstest;
    use rstest_reuse::{self, apply, template};

    #[template]
    #[rstest]
    #[case::black(Rgb { r: 0, g: 0, b: 0 }, r#""000000""#)]
    #[case::white(Rgb { r: 255, g: 255, b: 255 }, r#""FFFFFF""#)]
    #[case::red(Rgb { r: 255, g: 0, b: 0 }, r#""FF0000""#)]
    #[case::green(Rgb { r: 0, g: 255, b: 0 }, r#""00FF00""#)]
    #[case::blue(Rgb { r: 0, g: 0, b: 255 }, r#""0000FF""#)]
    #[case::leading_zeros(Rgb { r: 1, g: 2, b: 3 }, r#""010203""#)]
    fn rgb_cases(#[case] rgb: Rgb, #[case] serialized: &str) {}

    #[apply(rgb_cases)]
    fn serialize(#[case] rgb: Rgb, #[case] serialized: &str) {
        assert_eq!(serde_json::to_string(&rgb).unwrap(), serialized);
    }

    #[apply(rgb_cases)]
    #[case::lowercase(Rgb { r: 255, g: 255, b: 255 }, r#""ffffff""#)]
    #[case::prefixed(Rgb { r: 255, g: 255, b: 255 }, r##""#FFFFFF""##)]
    #[case::prefixed_lowercase(Rgb { r: 255, g: 255, b: 255 }, r##""#ffffff""##)]
    #[case::mixed_case(Rgb { r: 171, g: 205, b: 239 }, r#""aBcDeF""#)]
    fn deserialize(#[case] rgb: Rgb, #[case] serialized: &str) {
        assert_eq!(serde_json::from_str::<Rgb>(serialized).unwrap(), rgb);
    }

    #[rstest]
    #[case::empty(r#""""#)]
    #[case::too_short(r#""FFFFF""#)]
    #[case::too_long(r#""FFFFFFF""#)]
    #[case::invalid_character(r#""GGGGGG""#)]
    #[case::number("42")]
    #[case::boolean("true")]
    #[case::null("null")]
    #[case::array("[255, 255, 255]")]
    #[case::object(r#"{"r":255,"g":255,"b":255}"#)]
    fn deserialize_invalid(#[case] serialized: &str) {
        assert!(serde_json::from_str::<Rgb>(serialized).is_err());
    }
}
