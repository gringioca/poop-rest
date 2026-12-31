#![cfg(feature = "serde")]

use poopgen::{Accessory, EyeShape, MouthShape};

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
