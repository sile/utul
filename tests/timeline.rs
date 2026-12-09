fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

#[test]
fn a_timeline_shows_pictures_one_after_another() {
    let json = parse(
        r#"{"name": "walk", "frames": [{"item": "walk-1", "duration": 2}, {"item": "walk-2"}]}"#,
    );
    let timeline = utul::Timeline::try_from(json.value()).expect("the timeline is valid");

    assert_eq!(timeline.name.as_str(), "walk");
    assert_eq!(timeline.frames.len(), 2);
    assert_eq!(timeline.frames[0].item.name().as_str(), "walk-1");
    assert_eq!(timeline.frames[0].start, utul::Ticks::new(0));
    assert_eq!(timeline.frames[0].duration, utul::Ticks::new(2));
    assert_eq!(timeline.frames[1].duration, utul::Ticks::new(1));
}

#[test]
fn start_and_duration_may_be_written_out() {
    let json =
        parse(r#"{"name": "walk", "frames": [{"item": "idle", "start": 1, "duration": 0}]}"#);
    let timeline = utul::Timeline::try_from(json.value()).expect("the timeline is valid");

    assert_eq!(timeline.frames[0].start.get(), 1);
    assert_eq!(timeline.frames[0].duration.get(), 0);
}

#[test]
fn a_frame_may_name_a_picture_of_another_document() {
    let json = parse(r#"{"name": "walk", "frames": [{"item": "walk-1@common.json"}]}"#);
    let timeline = utul::Timeline::try_from(json.value()).expect("the timeline is valid");
    let item = &timeline.frames[0].item;

    assert_eq!(item.name().as_str(), "walk-1");
    assert_eq!(item.path().expect("it is external").as_str(), "common.json");
}

#[test]
fn an_empty_timeline_is_allowed() {
    let json = parse(r#"{"name": "walk", "frames": []}"#);
    let timeline = utul::Timeline::try_from(json.value()).expect("there is no frame");

    assert!(timeline.frames.is_empty());
}

#[test]
fn name_and_frames_are_required() {
    for text in [r#"{"frames": [{"item": "walk-1"}]}"#, r#"{"name": "walk"}"#] {
        let json = parse(text);
        utul::Timeline::try_from(json.value()).expect_err("a member is missing");
    }
}

#[test]
fn a_frame_must_name_a_picture() {
    let json = parse(r#"{"name": "walk", "frames": [{"duration": 2}]}"#);
    utul::Timeline::try_from(json.value()).expect_err("a frame has no `item`");
}

#[test]
fn a_timeline_may_not_hold_a_member_it_does_not_define() {
    let json = parse(r#"{"name": "walk", "frames": [], "length": 2}"#);
    utul::Timeline::try_from(json.value()).expect_err("a timeline has no `length` of its own");
}

#[test]
fn a_frame_may_not_hold_a_member_it_does_not_define() {
    let json = parse(r#"{"name": "walk", "frames": [{"item": "walk-1", "end": 2}]}"#);
    utul::Timeline::try_from(json.value()).expect_err("a frame has no `end`");
}

#[test]
fn a_repeated_member_is_an_error() {
    let json = parse(r#"{"name": "walk", "frames": [{"item": "walk-1", "item": "walk-2"}]}"#);
    utul::Timeline::try_from(json.value()).expect_err("`item` is written twice");
}

#[test]
fn a_timeline_is_written_back_as_it_was_read() {
    for text in [
        r#"{"name":"walk","frames":[]}"#,
        r#"{"name":"walk","frames":[{"item":"walk-1","duration":2},{"item":"idle","start":1,"duration":3},{"item":"walk-2@common.json"}]}"#,
        r#"{"name":"walk","frames":[{"item":"idle","duration":0}]}"#,
    ] {
        let json = parse(text);
        let timeline = utul::Timeline::try_from(json.value()).expect("the timeline is valid");

        assert_eq!(nojson::json(|f| f.value(&timeline)).to_string(), text);
    }
}
