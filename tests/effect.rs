fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn document(text: &str) -> utul::Document {
    let text = format!("[{{\"utul\":\"0.1\"}},{text}]");
    utul::Document::parse(path("a.json"), &text).expect("the test document is valid JSON")
}

fn effect(text: &str) -> utul::Effect {
    let document = document(&format!(r#"{{"type":"effect",{text}}}"#));
    let utul::Item::Effect(effect) = document.items()[0].clone() else {
        panic!("the item is an effect")
    };
    effect
}

#[test]
fn an_effect_clips_its_picture() {
    let effect = effect(
        r#""name": "tail", "item": "cat-tail", "ops": [{"op": "clip", "x": 1, "y": 2, "width": 3, "height": 4}]"#,
    );

    assert_eq!(effect.name.local_name(), "tail");
    assert_eq!(effect.item.name().local_name(), "cat-tail");
    assert_eq!(
        effect.ops,
        [utul::Op::Clip(utul::Clip {
            position: utul::Position { x: 1, y: 2 },
            size: utul::Size::new(3, 4),
        })]
    );
}

#[test]
fn ops_may_be_empty() {
    let effect = effect(r#""name": "tail", "item": "cat-tail", "ops": []"#);

    assert!(effect.ops.is_empty());
}

#[test]
fn ops_and_item_are_required() {
    for text in [
        r#"[{"utul":"0.1"},{"type":"effect","name": "tail", "ops": []}]"#,
        r#"[{"utul":"0.1"},{"type":"effect","name": "tail", "item": "cat-tail"}]"#,
    ] {
        utul::Document::parse(path("a.json"), text).expect_err("a member is missing");
    }
}

#[test]
fn an_unknown_op_is_an_error() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"effect\",\"name\": \"tail\", \"item\": \"cat-tail\", \"ops\": [{{\"op\": \"flip\"}}]}}]"
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("`flip` is not an op");

    assert!(err.to_string().contains("flip"), "{err}");
}

#[test]
fn a_negative_clip_corner_is_allowed() {
    let effect = effect(
        r#""name": "tail", "item": "cat-tail", "ops": [{"op": "clip", "x": -1, "y": -2, "width": 1, "height": 1}]"#,
    );

    assert_eq!(
        effect.ops,
        [utul::Op::Clip(utul::Clip {
            position: utul::Position { x: -1, y: -2 },
            size: utul::Size::new(1, 1),
        })]
    );
}

#[test]
fn a_clip_may_not_hold_a_member_it_does_not_define() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"effect\",\"name\": \"tail\", \"item\": \"cat-tail\", \"ops\": [{{\"op\": \"clip\", \"x\": 0, \"y\": 0, \"width\": 1, \"height\": 1, \"angle\": 90}}]}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("a clip has no `angle`");
}

#[test]
fn an_effect_may_not_hold_a_member_it_does_not_define() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"effect\",\"name\": \"tail\", \"item\": \"cat-tail\", \"ops\": [], \"classes\": []}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("an effect has no `classes`");
}

#[test]
fn an_effect_is_written_back_as_it_was_read() {
    let text = r#"[{"utul":"0.1"},{"type":"effect","name":"tail","item":"cat-tail","ops":[{"op":"clip","width":2,"height":1}]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the effect is valid");

    assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
}

#[test]
fn an_effect_writes_its_ops_with_the_caller_s_formatter() {
    let text = r#"[{"utul":"0.1"},{"type":"effect","name":"tail","item":"cat-tail","ops":[{"op":"clip","x":1,"width":2,"height":1},{"op":"clip","width":1,"height":1}]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the effect is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    assert_eq!(
        written,
        "[\n  { \"utul\": \"0.1\" },\n  {\n    \"type\": \"effect\",\n    \"name\": \"tail\",\n    \"item\": \"cat-tail\",\n    \"ops\": [\n      {\n        \"op\": \"clip\",\n        \"x\": 1,\n        \"width\": 2,\n        \"height\": 1\n      },\n      {\n        \"op\": \"clip\",\n        \"width\": 1,\n        \"height\": 1\n      }\n    ]\n  }\n]"
    );
    let reread = utul::Document::parse(path("a.json"), &written).expect("the item is still valid");
    assert_eq!(reread, document);
}

#[test]
fn a_clip_wider_than_the_limit_is_an_error() {
    let max = utul::Size::MAX;
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"effect\",\"name\": \"tail\", \"item\": \"cat-tail\", \"ops\": [{{\"op\": \"clip\", \"width\": {}, \"height\": 1}}]}}]",
        max + 1
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("the clip is over the limit");

    assert!(err.to_string().contains(&max.to_string()), "{err}");
}
