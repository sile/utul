fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn document(text: &str) -> utul::Document {
    let text = format!("[{{\"utul\":\"0.1\"}},{text}]");
    utul::Document::parse(path("a.json"), &text).expect("the test document is valid JSON")
}

fn composition(text: &str) -> utul::Composition {
    let document = document(&format!(r#"{{"type":"composition",{text}}}"#));
    let utul::Item::Composition(composition) = document.items()[0].clone() else {
        panic!("the item is a composition")
    };
    composition
}

#[test]
fn a_composition_places_pictures() {
    let composition = composition(
        r#""name": "cat", "width": 16, "height": 8, "placements": [{"item": "body"}, {"item": "tail", "x": -2, "y": 3}]"#,
    );

    assert_eq!(composition.name.local_name(), "cat");
    assert_eq!(composition.size, utul::Size::new(16, 8));
    assert_eq!(composition.placements.len(), 2);
    assert_eq!(composition.placements[0].position.x, 0);
    assert_eq!(composition.placements[0].position.y, 0);
    assert_eq!(composition.placements[1].position.x, -2);
    assert_eq!(composition.placements[1].position.y, 3);
}

#[test]
fn placements_are_required_but_may_be_empty() {
    let composition = composition(r#""name": "cat", "width": 2, "height": 2, "placements": []"#);

    assert!(composition.placements.is_empty());

    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"composition\",\"name\": \"cat\", \"width\": 2, \"height\": 2}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("`placements` is required");
}

#[test]
fn an_empty_placements_is_still_written_out() {
    let text = r#"[{"utul":"0.1"},{"type":"composition","name":"cat","width":2,"height":2,"placements":[]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the composition is valid");

    assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
}

#[test]
fn a_negative_size_is_an_error() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"composition\",\"name\": \"cat\", \"width\": -1, \"height\": 2, \"placements\": []}}]"
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("the width is negative");

    assert!(!err.to_string().is_empty());
}

#[test]
fn a_composition_wider_than_the_limit_is_an_error() {
    let max = utul::Size::MAX;
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"composition\",\"name\": \"cat\", \"width\": {}, \"height\": 2, \"placements\": []}}]",
        max + 1
    );
    let err =
        utul::Document::parse(path("a.json"), &text).expect_err("the width is over the limit");

    assert!(err.to_string().contains(&max.to_string()), "{err}");
}

#[test]
fn a_composition_of_the_limit_is_read() {
    let max = utul::Size::MAX;
    let composition = composition(&format!(
        r#""name": "cat", "width": {max}, "height": {max}, "placements": []"#
    ));

    assert_eq!(composition.size, utul::Size::new(max, max));
}

#[test]
fn a_composition_may_not_hold_a_member_it_does_not_define() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"composition\",\"name\": \"cat\", \"width\": 2, \"height\": 2, \"placements\": [], \"classes\": []}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("a composition has no `classes`");
}

#[test]
fn a_placement_may_not_hold_a_member_it_does_not_define() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"composition\",\"name\": \"cat\", \"width\": 2, \"height\": 2, \"placements\": [{{\"item\": \"tail\", \"z\": 1}}]}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("a placement has no `z`");
}

#[test]
fn a_composition_writes_each_placement_on_one_line() {
    let text = r#"[{"utul":"0.1"},{"type":"composition","name":"cat","width":16,"height":8,"placements":[{"item":"body"},{"item":"tail","x":-2,"y":3}]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the composition is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    assert_eq!(
        written,
        "[\n  { \"utul\": \"0.1\" },\n  {\n    \"type\": \"composition\",\n    \"name\": \"cat\",\n    \"width\": 16,\n    \"height\": 8,\n    \"placements\": [\n      { \"item\": \"body\" },\n      { \"item\": \"tail\", \"x\": -2, \"y\": 3 }\n    ]\n  }\n]"
    );
    let reread = utul::Document::parse(path("a.json"), &written).expect("the item is still valid");
    assert_eq!(reread, document);
}

#[test]
fn a_composition_is_written_back_as_it_was_read() {
    let text = r#"[{"utul":"0.1"},{"type":"composition","name":"cat","width":16,"height":8,"placements":[{"item":"body"},{"item":"tail","x":-2,"y":3}]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the composition is valid");

    assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
}
