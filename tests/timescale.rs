fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

#[test]
fn a_timescale_is_read_and_written_back() {
    let json = parse("8");
    let timescale = utul::Timescale::try_from(json.value()).expect("8 is a timescale");

    assert_eq!(timescale.get(), 8);
    assert_eq!(nojson::json(|f| f.value(timescale)).to_string(), "8");
}

#[test]
fn a_timescale_of_zero_is_an_error() {
    let json = parse("0");
    utul::Timescale::try_from(json.value()).expect_err("a tick would take no time");
}

#[test]
fn new_refuses_a_timescale_of_zero() {
    assert_eq!(utul::Timescale::new(0), None);
    assert_eq!(utul::Timescale::new(1).map(utul::Timescale::get), Some(1));
}

#[test]
fn from_non_zero_takes_what_a_non_zero_holds() {
    let non_zero = std::num::NonZeroU16::new(24).expect("24 is not 0");
    let timescale = utul::Timescale::from_non_zero(non_zero);

    assert_eq!(timescale.get(), 24);
    assert_eq!(nojson::json(|f| f.value(timescale)).to_string(), "24");
}

#[test]
fn the_default_timescale_is_eight() {
    assert_eq!(utul::Timescale::default_val().get(), 8);
}

#[test]
fn a_negative_timescale_is_an_error() {
    let json = parse("-1");
    utul::Timescale::try_from(json.value()).expect_err("a timescale is not negative");
}

#[test]
fn a_timescale_that_does_not_fit_is_an_error() {
    let json = parse("65536");
    utul::Timescale::try_from(json.value()).expect_err("65536 does not fit in a u16");
}

#[test]
fn a_string_is_not_a_timescale() {
    let json = parse(r#""8""#);
    utul::Timescale::try_from(json.value()).expect_err("a timescale is a number");
}
