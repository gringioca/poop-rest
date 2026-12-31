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
