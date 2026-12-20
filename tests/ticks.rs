fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

fn ticks(count: u32) -> utul::Ticks {
    utul::Ticks::new(count)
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

#[test]
fn a_tick_shorter_than_the_picture_is_left_as_it_is() {
    assert_eq!(ticks(0).wrapped_to(ticks(4)), ticks(0));
    assert_eq!(ticks(3).wrapped_to(ticks(4)), ticks(3));
}

#[test]
fn a_tick_at_or_past_the_length_comes_round_to_zero() {
    assert_eq!(ticks(4).wrapped_to(ticks(4)), ticks(0));
    assert_eq!(ticks(9).wrapped_to(ticks(4)), ticks(1));
}

#[test]
fn a_tick_folded_into_length_zero_is_zero() {
    assert_eq!(ticks(5).wrapped_to(ticks(0)), ticks(0));
}

#[test]
fn the_lcm_of_two_counts_is_the_shortest_turn_they_share() {
    assert_eq!(ticks(2).lcm(ticks(3)), Some(ticks(6)));
    assert_eq!(ticks(4).lcm(ticks(6)), Some(ticks(12)));
    assert_eq!(ticks(1).lcm(ticks(5)), Some(ticks(5)));
    assert_eq!(ticks(5).lcm(ticks(5)), Some(ticks(5)));
}

#[test]
fn an_lcm_with_zero_is_zero() {
    assert_eq!(ticks(0).lcm(ticks(3)), Some(ticks(0)));
    assert_eq!(ticks(3).lcm(ticks(0)), Some(ticks(0)));
}

#[test]
fn an_lcm_that_does_not_fit_is_none() {
    assert_eq!(ticks(u32::MAX).lcm(ticks(2)), None);
}

#[test]
fn the_lcm_of_many_is_the_shortest_turn_they_all_share() {
    assert_eq!(
        utul::Ticks::lcm_all([ticks(2), ticks(3), ticks(4)]),
        Some(ticks(12))
    );
    assert_eq!(utul::Ticks::lcm_all([ticks(5)]), Some(ticks(5)));
    assert_eq!(
        utul::Ticks::lcm_all(vec![ticks(4), ticks(6)]),
        Some(ticks(12))
    );
}

#[test]
fn a_count_of_zero_is_left_out_of_the_multiple() {
    assert_eq!(
        utul::Ticks::lcm_all([ticks(0), ticks(3), ticks(0)]),
        Some(ticks(3))
    );
}

#[test]
fn nothing_that_lasts_is_one_turn_long() {
    let nothing: [utul::Ticks; 0] = [];
    assert_eq!(utul::Ticks::lcm_all(nothing), Some(ticks(1)));
    assert_eq!(utul::Ticks::lcm_all([ticks(0)]), Some(ticks(1)));
}

#[test]
fn an_lcm_of_many_that_does_not_fit_is_none() {
    assert_eq!(utul::Ticks::lcm_all([ticks(u32::MAX), ticks(2)]), None);
}
