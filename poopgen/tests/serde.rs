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

mod poop {
    use poopgen::{Accessory, EyeShape, MouthShape, Poop, Rgb, limits};
    use rstest::rstest;
    use rstest_reuse::{apply, template};
    use serde_json::{Value, json};

    fn default_json() -> Value {
        json!({
            "width": 100,
            "height": 100,
            "layers": 3,
            "layer_lines": false,
            "tilt": 0,
            "hue": 25,
            "saturation": 60,
            "lightness": 40,
            "eye_shape": "normal",
            "eye_width": 100,
            "eye_height": 100,
            "eye_spacing": 100,
            "pupil_size": 100,
            "mouth_shape": "smile",
            "mouth_width": 100,
            "mouth_height": 100,
            "accessories": [],
            "background": null
        })
    }

    fn custom_json() -> Value {
        json!({
            "width": 120,
            "height": 90,
            "layers": 4,
            "layer_lines": true,
            "tilt": -15,
            "hue": 123,
            "saturation": 80,
            "lightness": 50,
            "eye_shape": "happy",
            "eye_width": 110,
            "eye_height": 90,
            "eye_spacing": 110,
            "pupil_size": 80,
            "mouth_shape": "grin",
            "mouth_width": 120,
            "mouth_height": 80,
            "accessories": ["glasses", "top_hat"],
            "background": "FF8000"
        })
    }

    fn custom_poop() -> Poop {
        Poop::new()
            .with_width(120)
            .with_height(90)
            .with_layers(4)
            .with_layer_lines(true)
            .with_tilt(-15)
            .with_hue(123)
            .with_saturation(80)
            .with_lightness(50)
            .with_eye_shape(EyeShape::Happy)
            .with_eye_width(110)
            .with_eye_height(90)
            .with_eye_spacing(110)
            .with_pupil_size(80)
            .with_mouth_shape(MouthShape::Grin)
            .with_mouth_width(120)
            .with_mouth_height(80)
            .with_accessories(vec![Accessory::Glasses, Accessory::TopHat])
            .with_background(Rgb {
                r: 255,
                g: 128,
                b: 0,
            })
    }

    // Complete Poop configurations

    #[template]
    #[rstest]
    #[case::default(Poop::new(), default_json())]
    #[case::custom(custom_poop(), custom_json())]
    fn poop_cases(#[case] poop: Poop, #[case] serialized: Value) {}

    #[apply(poop_cases)]
    fn serialize(#[case] poop: Poop, #[case] serialized: Value) {
        assert_eq!(
            serde_json::to_value(&poop).unwrap(),
            serialized
        );
    }

    #[apply(poop_cases)]
    fn deserialize(#[case] poop: Poop, #[case] serialized: Value) {
        assert_eq!(
            serde_json::from_value::<Poop>(serialized).unwrap(),
            poop
        );
    }

    #[apply(poop_cases)]
    fn round_trip(#[case] poop: Poop, #[case] serialized: Value) {
        let json = serde_json::to_string(&poop).unwrap();

        assert_eq!(
            serde_json::from_str::<Value>(&json).unwrap(),
            serialized
        );

        assert_eq!(
            serde_json::from_str::<Poop>(&json).unwrap(),
            poop
        );
    }

    // Required fields

    #[template]
    #[rstest]
    #[case::width("width")]
    #[case::height("height")]
    #[case::layers("layers")]
    #[case::layer_lines("layer_lines")]
    #[case::tilt("tilt")]
    #[case::hue("hue")]
    #[case::saturation("saturation")]
    #[case::lightness("lightness")]
    #[case::eye_shape("eye_shape")]
    #[case::eye_width("eye_width")]
    #[case::eye_height("eye_height")]
    #[case::eye_spacing("eye_spacing")]
    #[case::pupil_size("pupil_size")]
    #[case::mouth_shape("mouth_shape")]
    #[case::mouth_width("mouth_width")]
    #[case::mouth_height("mouth_height")]
    #[case::accessories("accessories")]
    #[case::background("background")]
    fn required_fields(#[case] field: &str) {}

    #[apply(required_fields)]
    fn deserialize_missing_field(#[case] field: &str) {
        let mut serialized = default_json();

        serialized.as_object_mut().unwrap().remove(field);

        assert!(
            serde_json::from_value::<Poop>(serialized).is_err()
        );
    }

    #[apply(required_fields)]
    fn deserialize_duplicate_field(#[case] field: &str) {
        let serialized = default_json();
        let value = &serialized[field];
        let json = serialized.to_string();

        let duplicate = format!(
            "{},\"{}\":{}}}",
            json.strip_suffix('}').unwrap(),
            field,
            value
        );

        assert!(
            serde_json::from_str::<Poop>(&duplicate).is_err()
        );
    }

    // Attribute range validation

    #[template]
    #[rstest]
    #[case::width("width", limits::MIN_WIDTH.into(), limits::MAX_WIDTH.into())]
    #[case::height("height", limits::MIN_HEIGHT.into(), limits::MAX_HEIGHT.into())]
    #[case::layers("layers", limits::MIN_LAYERS.into(), limits::MAX_LAYERS.into())]
    #[case::tilt("tilt", limits::MIN_TILT.into(), limits::MAX_TILT.into())]
    #[case::hue("hue", limits::MIN_HUE.into(), limits::MAX_HUE.into())]
    #[case::saturation("saturation", limits::MIN_SATURATION.into(), limits::MAX_SATURATION.into())]
    #[case::lightness("lightness", limits::MIN_LIGHTNESS.into(), limits::MAX_LIGHTNESS.into())]
    #[case::eye_width("eye_width", limits::MIN_EYE_WIDTH.into(), limits::MAX_EYE_WIDTH.into())]
    #[case::eye_height("eye_height", limits::MIN_EYE_HEIGHT.into(), limits::MAX_EYE_HEIGHT.into())]
    #[case::eye_spacing("eye_spacing", limits::MIN_EYE_SPACING.into(), limits::MAX_EYE_SPACING.into())]
    #[case::pupil_size("pupil_size", limits::MIN_PUPIL_SIZE.into(), limits::MAX_PUPIL_SIZE.into())]
    #[case::mouth_width("mouth_width", limits::MIN_MOUTH_WIDTH.into(), limits::MAX_MOUTH_WIDTH.into())]
    #[case::mouth_height("mouth_height", limits::MIN_MOUTH_HEIGHT.into(), limits::MAX_MOUTH_HEIGHT.into())]
    fn bounded_fields(
        #[case] field: &str,
        #[case] min: i32,
        #[case] max: i32,
    ) {}

    #[apply(bounded_fields)]
    fn deserialize_minimum(
        #[case] field: &str,
        #[case] min: i32,
        #[case] _max: i32,
    ) {
        let mut serialized = default_json();
        serialized[field] = json!(min);

        let poop =
            serde_json::from_value::<Poop>(serialized).unwrap();

        assert_eq!(
            serde_json::to_value(&poop).unwrap()[field],
            json!(min)
        );
    }

    #[apply(bounded_fields)]
    fn deserialize_maximum(
        #[case] field: &str,
        #[case] _min: i32,
        #[case] max: i32,
    ) {
        let mut serialized = default_json();
        serialized[field] = json!(max);

        let poop =
            serde_json::from_value::<Poop>(serialized).unwrap();

        assert_eq!(
            serde_json::to_value(&poop).unwrap()[field],
            json!(max)
        );
    }

    #[apply(bounded_fields)]
    fn deserialize_below_minimum(
        #[case] field: &str,
        #[case] min: i32,
        #[case] _max: i32,
    ) {
        let mut serialized = default_json();
        serialized[field] = json!(min - 1);

        assert!(
            serde_json::from_value::<Poop>(serialized).is_err()
        );
    }

    #[apply(bounded_fields)]
    fn deserialize_above_maximum(
        #[case] field: &str,
        #[case] _min: i32,
        #[case] max: i32,
    ) {
        let mut serialized = default_json();
        serialized[field] = json!(max + 1);

        assert!(
            serde_json::from_value::<Poop>(serialized).is_err()
        );
    }

    // Invalid field values and types

    #[rstest]
    #[case::width_string("width", json!("100"))]
    #[case::width_fraction("width", json!(100.5))]
    #[case::width_overflow("width", json!(256))]
    #[case::width_negative("width", json!(-1))]
    #[case::width_null("width", Value::Null)]
    #[case::tilt_overflow("tilt", json!(128))]
    #[case::tilt_underflow("tilt", json!(-129))]
    #[case::hue_overflow("hue", json!(65536))]
    #[case::layer_lines_number("layer_lines", json!(1))]
    #[case::layer_lines_string("layer_lines", json!("true"))]
    #[case::invalid_eye_shape("eye_shape", json!("invalid"))]
    #[case::invalid_mouth_shape("mouth_shape", json!("invalid"))]
    #[case::invalid_accessory("accessories", json!(["invalid"]))]
    #[case::accessories_string("accessories", json!("invalid"))]
    #[case::accessories_null("accessories", Value::Null)]
    #[case::background_invalid("background", json!("GGGGGG"))]
    #[case::background_number("background", json!(123456))]
    #[case::background_object("background", json!({"r": 255, "g": 0, "b": 0}))]
    fn deserialize_invalid_field(
        #[case] field: &str,
        #[case] value: Value,
    ) {
        let mut serialized = default_json();
        serialized[field] = value;

        assert!(
            serde_json::from_value::<Poop>(serialized).is_err()
        );
    }

    // Unknown fields

    #[rstest]
    #[case::unknown("unknown", json!(123))]
    #[case::misspelled("widht", json!(100))]
    #[case::nested_attributes("attributes", json!({}))]
    #[case::nested_render_options("render_options", json!({}))]
    fn deserialize_unknown_field(
        #[case] field: &str,
        #[case] value: Value,
    ) {
        let mut serialized = default_json();
        serialized[field] = value;

        assert!(
            serde_json::from_value::<Poop>(serialized).is_err()
        );
    }

    // Invalid top-level values

    #[rstest]
    #[case::empty_object(json!({}))]
    #[case::empty_array(json!([]))]
    #[case::null(Value::Null)]
    #[case::string(json!("poop"))]
    #[case::number(json!(42))]
    #[case::boolean(json!(true))]
    fn deserialize_invalid(#[case] serialized: Value) {
        assert!(
            serde_json::from_value::<Poop>(serialized).is_err()
        );
    }

    // Background handling

    #[rstest]
    #[case::uppercase("FF8000")]
    #[case::lowercase("ff8000")]
    #[case::prefixed("#FF8000")]
    #[case::prefixed_lowercase("#ff8000")]
    fn deserialize_background(#[case] background: &str) {
        let mut serialized = default_json();
        serialized["background"] = json!(background);

        let poop =
            serde_json::from_value::<Poop>(serialized).unwrap();

        assert_eq!(
            poop.background(),
            Some(Rgb {
                r: 255,
                g: 128,
                b: 0,
            })
        );
    }

    #[test]
    fn deserialize_transparent_background() {
        let poop =
            serde_json::from_value::<Poop>(default_json()).unwrap();

        assert_eq!(poop.background(), None);
    }

    // Aggregate validation

    #[test]
    fn deserialize_multiple_range_violations() {
        let mut serialized = default_json();

        let width = i32::from(limits::MAX_WIDTH) + 1;
        let height = i32::from(limits::MIN_HEIGHT) - 1;
        let hue = i32::from(limits::MAX_HUE) + 1;

        serialized["width"] = json!(width);
        serialized["height"] = json!(height);
        serialized["hue"] = json!(hue);

        let error = serde_json::from_value::<Poop>(serialized)
            .unwrap_err()
            .to_string();

        assert!(error.contains(&format!(
            "width must be between {} and {}, got {}",
            limits::MIN_WIDTH,
            limits::MAX_WIDTH,
            width
        )));

        assert!(error.contains(&format!(
            "height must be between {} and {}, got {}",
            limits::MIN_HEIGHT,
            limits::MAX_HEIGHT,
            height
        )));

        assert!(error.contains(&format!(
            "hue must be between {} and {}, got {}",
            limits::MIN_HUE,
            limits::MAX_HUE,
            hue
        )));
    }
}
