fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn document(text: &str) -> utul::Document {
    let text = format!("[{{\"utul\":\"0.1\"}},{text}]");
    utul::Document::parse(path("a.json"), &text).expect("the test document is valid JSON")
}

fn transformation(text: &str) -> utul::Transformation {
    let document = document(&format!(r#"{{"type":"transformation",{text}}}"#));
    let utul::Item::Transformation(transformation) = document.items()[0].clone() else {
        panic!("the item is a transformation")
    };
    transformation
}

#[test]
fn a_transformation_clips_its_picture() {
    let transformation = transformation(
        r#""name": "tail", "item": "cat-tail", "ops": [{"op": "clip", "x": 1, "y": 2, "width": 3, "height": 4}]"#,
    );

    assert_eq!(transformation.name.local_name(), "tail");
    assert_eq!(transformation.item.name().local_name(), "cat-tail");
    assert_eq!(
        transformation.ops,
        [utul::Op::Clip(utul::Clip {
            position: utul::Position { x: 1, y: 2 },
            size: utul::Size::new(3, 4),
        })]
    );
}

#[test]
fn ops_may_be_empty() {
    let transformation = transformation(r#""name": "tail", "item": "cat-tail", "ops": []"#);

    assert!(transformation.ops.is_empty());
}

#[test]
fn ops_and_item_are_required() {
    for text in [
        r#"[{"utul":"0.1"},{"type":"transformation","name": "tail", "ops": []}]"#,
        r#"[{"utul":"0.1"},{"type":"transformation","name": "tail", "item": "cat-tail"}]"#,
    ] {
        utul::Document::parse(path("a.json"), text).expect_err("a member is missing");
    }
}

#[test]
fn an_unknown_op_is_an_error() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"transformation\",\"name\": \"tail\", \"item\": \"cat-tail\", \"ops\": [{{\"op\": \"flip\"}}]}}]"
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("`flip` is not an op");

    assert!(err.to_string().contains("flip"), "{err}");
}

#[test]
fn a_negative_clip_corner_is_allowed() {
    let transformation = transformation(
        r#""name": "tail", "item": "cat-tail", "ops": [{"op": "clip", "x": -1, "y": -2, "width": 1, "height": 1}]"#,
    );

    assert_eq!(
        transformation.ops,
        [utul::Op::Clip(utul::Clip {
            position: utul::Position { x: -1, y: -2 },
            size: utul::Size::new(1, 1),
        })]
    );
}

#[test]
fn a_clip_may_not_hold_a_member_it_does_not_define() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"transformation\",\"name\": \"tail\", \"item\": \"cat-tail\", \"ops\": [{{\"op\": \"clip\", \"x\": 0, \"y\": 0, \"width\": 1, \"height\": 1, \"angle\": 90}}]}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("a clip has no `angle`");
}

#[test]
fn a_transformation_may_not_hold_a_member_it_does_not_define() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"transformation\",\"name\": \"tail\", \"item\": \"cat-tail\", \"ops\": [], \"classes\": []}}]"
    );
    utul::Document::parse(path("a.json"), &text)
        .expect_err("a transformation has no `classes`");
}

#[test]
fn a_transformation_is_written_back_as_it_was_read() {
    let text = r#"[{"utul":"0.1"},{"type":"transformation","name":"tail","item":"cat-tail","ops":[{"op":"clip","width":2,"height":1}]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the transformation is valid");

    assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
}

#[test]
fn a_clip_wider_than_the_limit_is_an_error() {
    let max = utul::Size::MAX;
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"transformation\",\"name\": \"tail\", \"item\": \"cat-tail\", \"ops\": [{{\"op\": \"clip\", \"width\": {}, \"height\": 1}}]}}]",
        max + 1
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("the clip is over the limit");

    assert!(err.to_string().contains(&max.to_string()), "{err}");
}
