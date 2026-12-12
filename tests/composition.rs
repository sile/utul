fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

#[test]
fn a_composition_places_pictures() {
    let json = parse(
        r#"{"name": "cat", "width": 16, "height": 8, "placements": [{"item": "body"}, {"item": "tail", "x": -2, "y": 3}]}"#,
    );
    let composition = utul::Composition::try_from(json.value()).expect("the composition is valid");

    assert_eq!(composition.name.as_str(), "cat");
    assert_eq!(
        composition.size,
        utul::Size {
            width: 16,
            height: 8
        }
    );
    assert_eq!(composition.placements.len(), 2);
    assert_eq!(composition.placements[0].x, 0);
    assert_eq!(composition.placements[0].y, 0);
    assert_eq!(composition.placements[1].x, -2);
    assert_eq!(composition.placements[1].y, 3);
}

#[test]
fn placements_are_required_but_may_be_empty() {
    let json = parse(r#"{"name": "cat", "width": 2, "height": 2, "placements": []}"#);
    let composition = utul::Composition::try_from(json.value()).expect("the composition is valid");

    assert!(composition.placements.is_empty());

    let json = parse(r#"{"name": "cat", "width": 2, "height": 2}"#);
    utul::Composition::try_from(json.value()).expect_err("`placements` is required");
}

#[test]
fn an_empty_placements_is_still_written_out() {
    let text = r#"{"name":"cat","width":2,"height":2,"placements":[]}"#;
    let json = parse(text);
    let composition = utul::Composition::try_from(json.value()).expect("the composition is valid");

    assert_eq!(nojson::json(|f| f.value(&composition)).to_string(), text);
}

#[test]
fn a_negative_size_is_an_error() {
    let json = parse(r#"{"name": "cat", "width": -1, "height": 2, "placements": []}"#);
    let err = utul::Composition::try_from(json.value()).expect_err("the width is negative");

    assert!(!err.to_string().is_empty());
}

#[test]
fn a_composition_may_not_hold_a_member_it_does_not_define() {
    let json =
        parse(r#"{"name": "cat", "width": 2, "height": 2, "placements": [], "classes": []}"#);
    utul::Composition::try_from(json.value()).expect_err("a composition has no `classes`");
}

#[test]
fn a_placement_may_not_hold_a_member_it_does_not_define() {
    let json = parse(
        r#"{"name": "cat", "width": 2, "height": 2, "placements": [{"item": "tail", "z": 1}]}"#,
    );
    utul::Composition::try_from(json.value()).expect_err("a placement has no `z`");
}

#[test]
fn a_composition_is_written_back_as_it_was_read() {
    let text = r#"{"name":"cat","width":16,"height":8,"placements":[{"item":"body"},{"item":"tail","x":-2,"y":3}]}"#;
    let json = parse(text);
    let composition = utul::Composition::try_from(json.value()).expect("the composition is valid");

    assert_eq!(nojson::json(|f| f.value(&composition)).to_string(), text);
}
