fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

#[test]
fn a_tick_count_is_read_and_written_back() {
    let json = parse("3");
    let ticks = utul::Ticks::try_from(json.value()).expect("the count is valid");

    assert_eq!(ticks.get(), 3);
    assert_eq!(nojson::json(|f| f.value(ticks)).to_string(), "3");
}

#[test]
fn a_negative_count_is_an_error() {
    let json = parse("-1");
    utul::Ticks::try_from(json.value()).expect_err("a count is not negative");
}

#[test]
fn a_fraction_is_an_error() {
    let json = parse("1.5");
    utul::Ticks::try_from(json.value()).expect_err("a count is a whole number");
}

#[test]
fn a_string_is_not_a_count() {
    let json = parse(r#""2""#);
    utul::Ticks::try_from(json.value()).expect_err("a count is a number");
}
