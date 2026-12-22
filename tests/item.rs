fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn parse(text: &str) -> utul::Document {
    let text = format!("[{{\"utul\":\"0.1\"}},{text}]");
    utul::Document::parse(path("a.json"), &text).expect("the test document is valid")
}

fn sprite(kind: &str) -> String {
    format!(r#"{{"type":"{kind}","name":"cat","pixels":["⬛⬜"]}}"#)
}

#[test]
fn a_sprite_is_read_as_an_item() {
    let document = parse(&sprite("sprite"));
    let item = &document.items()[0];

    let utul::Item::Sprite(sprite) = item else {
        panic!("the item is a sprite")
    };
    assert_eq!(sprite.name.local_name(), "cat");
}

#[test]
fn an_unknown_type_is_an_error() {
    let text = format!("[{{\"utul\":\"0.1\"}},{}]", sprite("picture"));
    let err =
        utul::Document::parse(path("a.json"), &text).expect_err("`picture` is not an item type");

    assert!(err.to_string().contains("picture"), "{err}");
}

#[test]
fn an_item_without_a_type_is_an_error() {
    let text = format!("[{{\"utul\":\"0.1\"}},{{\"name\": \"cat\", \"pixels\": [\"⬛\"]}}]");
    let err = utul::Document::parse(path("a.json"), &text).expect_err("an item has a type");

    assert!(err.to_string().contains("type"), "{err}");
}

#[test]
fn a_key_the_item_type_does_not_define_is_an_error() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\": \"sprite\", \"name\": \"cat\", \"colours\": []}}]"
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("`colours` is not defined");

    assert!(err.to_string().contains("colours"), "{err}");
}

#[test]
fn an_item_is_written_back_with_its_type_first() {
    let text = r#"[{"utul":"0.1"},{"type":"sprite","name":"cat","pixels":["⬛⬜"]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the item is valid");

    assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
}

#[test]
fn a_tint_is_written_with_the_caller_s_formatter() {
    let text = r#"[{"utul":"0.1"},{"type":"tint","name":"night","item":"cat"}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the tint is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    assert_eq!(
        written,
        "[\n  { \"utul\": \"0.1\" },\n  {\n    \"type\": \"tint\",\n    \"name\": \"night\",\n    \"item\": \"cat\"\n  }\n]"
    );
}

#[test]
fn an_item_is_written_pretty_with_the_rest_indented_from_the_type() {
    let text = r#"[{"utul":"0.1"},{"type":"composition","name":"scene","width":2,"height":1,"placements":[]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the item is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    assert_eq!(
        written,
        "[\n  { \"utul\": \"0.1\" },\n  {\n    \"type\": \"composition\",\n    \"name\": \"scene\",\n    \"width\": 2,\n    \"height\": 1,\n    \"placements\": []\n  }\n]"
    );
}
