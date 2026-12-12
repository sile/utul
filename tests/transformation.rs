fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

#[test]
fn a_transformation_clips_its_picture() {
    let json = parse(
        r#"{"name": "tail", "item": "cat-tail", "ops": [{"op": "clip", "x": 1, "y": 2, "width": 3, "height": 4}]}"#,
    );
    let transformation =
        utul::Transformation::try_from(json.value()).expect("the transformation is valid");

    assert_eq!(transformation.name.as_str(), "tail");
    assert_eq!(transformation.item.name().as_str(), "cat-tail");
    assert_eq!(
        transformation.ops,
        [utul::Op::Clip(utul::Clip {
            x: 1,
            y: 2,
            size: utul::Size {
                width: 3,
                height: 4
            },
        })]
    );
}

#[test]
fn ops_may_be_empty() {
    let json = parse(r#"{"name": "tail", "item": "cat-tail", "ops": []}"#);
    let transformation =
        utul::Transformation::try_from(json.value()).expect("an empty ops is allowed");

    assert!(transformation.ops.is_empty());
}

#[test]
fn ops_and_item_are_required() {
    for text in [
        r#"{"name": "tail", "ops": []}"#,
        r#"{"name": "tail", "item": "cat-tail"}"#,
    ] {
        let json = parse(text);
        utul::Transformation::try_from(json.value()).expect_err("a member is missing");
    }
}

#[test]
fn an_unknown_op_is_an_error() {
    let json = parse(r#"{"name": "tail", "item": "cat-tail", "ops": [{"op": "flip"}]}"#);
    let err = utul::Transformation::try_from(json.value()).expect_err("`flip` is not an op");

    assert!(err.to_string().contains("flip"), "{err}");
}

#[test]
fn a_negative_clip_corner_is_allowed() {
    let json = parse(
        r#"{"name": "tail", "item": "cat-tail", "ops": [{"op": "clip", "x": -1, "y": -2, "width": 1, "height": 1}]}"#,
    );
    let transformation =
        utul::Transformation::try_from(json.value()).expect("the corner may be negative");

    assert_eq!(
        transformation.ops,
        [utul::Op::Clip(utul::Clip {
            x: -1,
            y: -2,
            size: utul::Size {
                width: 1,
                height: 1
            },
        })]
    );
}

#[test]
fn a_clip_may_not_hold_a_member_it_does_not_define() {
    let json = parse(
        r#"{"name": "tail", "item": "cat-tail", "ops": [{"op": "clip", "x": 0, "y": 0, "width": 1, "height": 1, "angle": 90}]}"#,
    );
    utul::Transformation::try_from(json.value()).expect_err("a clip has no `angle`");
}

#[test]
fn a_transformation_may_not_hold_a_member_it_does_not_define() {
    let json = parse(r#"{"name": "tail", "item": "cat-tail", "ops": [], "classes": []}"#);
    utul::Transformation::try_from(json.value()).expect_err("a transformation has no `classes`");
}

#[test]
fn a_transformation_is_written_back_as_it_was_read() {
    let text = r#"{"name":"tail","item":"cat-tail","ops":[{"op":"clip","x":0,"y":0,"width":2,"height":1}]}"#;
    let json = parse(text);
    let transformation =
        utul::Transformation::try_from(json.value()).expect("the transformation is valid");

    assert_eq!(nojson::json(|f| f.value(&transformation)).to_string(), text);
}
