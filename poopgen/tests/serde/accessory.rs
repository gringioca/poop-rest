use super::common::invalid_string_cases;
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

#[test]
fn deserialize_externally_tagged() {
    assert_eq!(
        serde_json::from_str::<Accessory>(r#"{"glasses": null}"#).unwrap(),
        Accessory::Glasses
    );
}

#[apply(invalid_string_cases)]
#[case::uppercase(r#""Glasses""#)]
#[case::camel_case(r#""bowTie""#)]
fn deserialize_invalid(#[case] input: &str) {
    assert!(serde_json::from_str::<Accessory>(input).is_err());
}
