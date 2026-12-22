fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn document(text: &str) -> utul::Document {
    let text = format!("[{{\"utul\":\"0.1\"}},{text}]");
    utul::Document::parse(path("a.json"), &text).expect("the test document is valid JSON")
}

fn timeline(text: &str) -> utul::Timeline {
    let document = document(&format!(r#"{{"type":"timeline",{text}}}"#));
    let utul::Item::Timeline(timeline) = document.items()[0].clone() else {
        panic!("the item is a timeline")
    };
    timeline
}

#[test]
fn a_timeline_shows_pictures_one_after_another() {
    let timeline = timeline(
        r#""name": "walk", "frames": [{"item": "walk-1", "duration": 2}, {"item": "walk-2"}]"#,
    );

    assert_eq!(timeline.name.local_name(), "walk");
    assert_eq!(timeline.frames.len(), 2);
    assert_eq!(timeline.frames[0].item.name().local_name(), "walk-1");
    assert_eq!(timeline.frames[0].start, utul::Ticks::new(0));
    assert_eq!(timeline.frames[0].duration, utul::Ticks::new(2));
    assert_eq!(timeline.frames[1].duration, utul::Ticks::new(1));
}

#[test]
fn start_and_duration_may_be_written_out() {
    let timeline =
        timeline(r#""name": "walk", "frames": [{"item": "idle", "start": 1, "duration": 0}]"#);

    assert_eq!(timeline.frames[0].start.get(), 1);
    assert_eq!(timeline.frames[0].duration.get(), 0);
}

#[test]
fn a_frame_may_name_a_picture_of_another_document() {
    let timeline = timeline(r#""name": "walk", "frames": [{"item": "walk-1@common.json"}]"#);
    let item = &timeline.frames[0].item;

    assert_eq!(item.name().local_name(), "walk-1");
    assert_eq!(item.path().as_str(), "common.json");
}

#[test]
fn an_empty_timeline_is_allowed() {
    let timeline = timeline(r#""name": "walk", "frames": []"#);

    assert!(timeline.frames.is_empty());
}

#[test]
fn name_and_frames_are_required() {
    for text in [
        r#"[{"utul":"0.1"},{"type":"timeline","frames": [{"item": "walk-1"}]}]"#,
        r#"[{"utul":"0.1"},{"type":"timeline","name": "walk"}]"#,
    ] {
        utul::Document::parse(path("a.json"), text).expect_err("a member is missing");
    }
}

#[test]
fn a_frame_must_name_a_picture() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"timeline\",\"name\": \"walk\", \"frames\": [{{\"duration\": 2}}]}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("a frame has no `item`");
}

#[test]
fn a_timeline_may_not_hold_a_member_it_does_not_define() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"timeline\",\"name\": \"walk\", \"frames\": [], \"length\": 2}}]"
    );
    utul::Document::parse(path("a.json"), &text)
        .expect_err("a timeline has no `length` of its own");
}

#[test]
fn a_frame_may_not_hold_a_member_it_does_not_define() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"timeline\",\"name\": \"walk\", \"frames\": [{{\"item\": \"walk-1\", \"end\": 2}}]}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("a frame has no `end`");
}

#[test]
fn a_repeated_member_is_an_error() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"timeline\",\"name\": \"walk\", \"frames\": [{{\"item\": \"walk-1\", \"item\": \"walk-2\"}}]}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("`item` is written twice");
}

#[test]
fn a_timeline_is_written_back_as_it_was_read() {
    for text in [
        r#"[{"utul":"0.1"},{"type":"timeline","name":"walk","frames":[]}]"#,
        r#"[{"utul":"0.1"},{"type":"timeline","name":"walk","frames":[{"item":"walk-1","duration":2},{"item":"idle","start":1,"duration":3},{"item":"walk-2@common.json"}]}]"#,
        r#"[{"utul":"0.1"},{"type":"timeline","name":"walk","frames":[{"item":"idle","duration":0}]}]"#,
    ] {
        let document = utul::Document::parse(path("a.json"), text).expect("the timeline is valid");

        assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
    }
}

#[test]
fn a_timeline_writes_each_frame_on_one_line() {
    let text = r#"[{"utul":"0.1"},{"type":"timeline","name":"walk","frames":[{"item":"walk-1","duration":2},{"item":"idle","start":1,"duration":3},{"item":"walk-2"}]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the timeline is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    assert_eq!(
        written,
        "[\n  { \"utul\": \"0.1\" },\n  {\n    \"type\": \"timeline\",\n    \"name\": \"walk\",\n    \"frames\": [\n      { \"item\": \"walk-1\", \"duration\": 2 },\n      { \"item\": \"idle\", \"start\": 1, \"duration\": 3 },\n      { \"item\": \"walk-2\" }\n    ]\n  }\n]"
    );
    let reread = utul::Document::parse(path("a.json"), &written).expect("the item is still valid");
    assert_eq!(reread, document);
}
