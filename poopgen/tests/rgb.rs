#[cfg(feature = "serde")]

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
