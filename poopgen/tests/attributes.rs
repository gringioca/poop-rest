use poopgen::{Accessory, Attributes, Error, EyeShape, MouthShape};
use rstest::rstest;
use serde_json::{Value, json};

#[test]
fn default_attributes() {
    assert_eq!(
        serde_json::to_value(Attributes::default()).unwrap(),
        json!({
            "width": 100, "height": 100, "layers": 3, "layer_lines": false, "tilt": 0,
            "hue": 25, "saturation": 60, "lightness": 40,
            "eye_shape": "normal", "eye_width": 100, "eye_height": 100,
            "eye_spacing": 100, "pupil_size": 100,
            "mouth_shape": "smile", "mouth_width": 100, "mouth_height": 100,
            "accessories": []
        })
    );
}

#[test]
fn partial_serialization_and_round_trip() {
    let attributes: Attributes = serde_json::from_value(json!({
        "width": 95, "eye_shape": "sleepy", "mouth_shape": "tongue_out",
        "accessories": ["clock_necklace", "halo"]
    }))
    .unwrap();
    assert_eq!(
        attributes,
        Attributes {
            width: 95,
            eye_shape: EyeShape::Sleepy,
            mouth_shape: MouthShape::TongueOut,
            accessories: vec![Accessory::ClockNecklace, Accessory::Halo],
            ..Attributes::default()
        }
    );
    let serialized = serde_json::to_string(&attributes).unwrap();
    assert_eq!(
        serde_json::from_str::<Attributes>(&serialized).unwrap(),
        attributes
    );
}

#[rstest]
#[case::eye("eye_shape", json!("wide"))]
#[case::mouth("mouth_shape", json!("flat"))]
#[case::accessory("accessories", json!(["monocle"]))]
fn invalid_enum_values(#[case] field: &str, #[case] value: Value) {
    assert!(serde_json::from_value::<Attributes>(json!({field: value})).is_err());
}

#[rstest]
#[case::width("width", 60, 140)]
#[case::height("height", 60, 140)]
#[case::layers("layers", 2, 5)]
#[case::tilt("tilt", -30, 30)]
#[case::hue("hue", 0, 359)]
#[case::saturation("saturation", 0, 100)]
#[case::lightness("lightness", 0, 100)]
#[case::eye_width("eye_width", 50, 150)]
#[case::eye_height("eye_height", 50, 150)]
#[case::eye_spacing("eye_spacing", 60, 140)]
#[case::pupil_size("pupil_size", 50, 150)]
#[case::mouth_width("mouth_width", 50, 150)]
#[case::mouth_height("mouth_height", 50, 150)]
fn numeric_ranges(#[case] attribute: &'static str, #[case] min: i32, #[case] max: i32) {
    let parse = |value| serde_json::from_value::<Attributes>(json!({attribute: value}));
    assert_eq!(parse(min).unwrap().validate(), Ok(()));
    assert_eq!(parse(max).unwrap().validate(), Ok(()));
    if min == 0 {
        assert!(parse(min - 1).is_err());
    } else {
        assert_eq!(
            parse(min - 1).unwrap().validate(),
            Err(Error::OutOfRange {
                attribute,
                value: min - 1,
                min,
                max
            })
        );
    }
    assert_eq!(
        parse(max + 1).unwrap().validate(),
        Err(Error::OutOfRange {
            attribute,
            value: max + 1,
            min,
            max
        })
    );
}

#[test]
fn unknown_attributes_are_rejected() {
    assert!(serde_json::from_value::<Attributes>(json!({"ey_width": 125})).is_err());
}
