#![cfg(feature = "serde")]

use poopgen::EyeShape;

mod eye_shape {
    use super::*;

    #[test]
    fn serialize() {
        assert_eq!(
            serde_json::to_string(&EyeShape::Happy).unwrap(),
            r#""happy""#
        );
    }

    #[test]
    fn deserialize() {
        assert_eq!(
            serde_json::from_str::<EyeShape>(r#""happy""#).unwrap(),
            EyeShape::Happy
        );
    }

    #[test]
    fn reject_unknown_variant() {
        assert!(serde_json::from_str::<EyeShape>(r#""invalid""#).is_err());
    }
}
