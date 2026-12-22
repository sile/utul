fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn name(at: &str, text: &str) -> utul::ItemName {
    utul::ItemName::new(path(at), text).expect("no `@`")
}

fn document(text: &str) -> utul::Document {
    let text = format!("[{{\"utul\":\"0.1\"}},{text}]");
    utul::Document::parse(path("a.json"), &text).expect("the test document is valid JSON")
}

fn rendering(text: &str) -> utul::Rendering {
    let document = document(&format!(r#"{{"type":"rendering",{text}}}"#));
    let utul::Item::Rendering(rendering) = document.items()[0].clone() else {
        panic!("the item is a rendering")
    };
    rendering
}

#[test]
fn a_rendering_holds_a_picture_and_how_to_draw_it() {
    let rendering =
        rendering(r#""name": "main", "item": "scene", "palettes": ["warm"], "timescale": 12"#);

    assert_eq!(rendering.name.local_name(), "main");
    assert_eq!(rendering.item, utul::ItemRef::new(name("a.json", "scene")));
    assert_eq!(
        rendering.palettes,
        [utul::ItemRef::new(name("a.json", "warm"))]
    );
    assert_eq!(rendering.timescale.get(), 12);
}

#[test]
fn a_rendering_may_omit_its_palettes_and_timescale() {
    let rendering = rendering(r#""name": "main", "item": "scene""#);

    assert!(rendering.palettes.is_empty());
    assert_eq!(rendering.timescale.get(), 8);
}

#[test]
fn a_rendering_may_name_a_picture_and_palettes_of_another_document() {
    let rendering =
        rendering(r#""name": "main", "item": "scene@room.json", "palettes": ["warm@light.json"]"#);

    assert_eq!(rendering.item.path().as_str(), "room.json");
    assert_eq!(rendering.palettes[0].path().as_str(), "light.json");
}

#[test]
fn a_rendering_without_an_item_is_an_error() {
    let text = format!("[{{\"utul\":\"0.1\"}},{{\"type\":\"rendering\",\"name\": \"main\"}}]");
    let err =
        utul::Document::parse(path("a.json"), &text).expect_err("a rendering draws something");

    assert!(err.to_string().contains("item"), "{err}");
}

#[test]
fn a_rendering_without_a_name_is_an_error() {
    let text = format!("[{{\"utul\":\"0.1\"}},{{\"type\":\"rendering\",\"item\": \"scene\"}}]");
    let err = utul::Document::parse(path("a.json"), &text).expect_err("a rendering has a name");

    assert!(err.to_string().contains("name"), "{err}");
}

#[test]
fn a_timescale_of_zero_in_a_rendering_is_an_error() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"rendering\",\"name\": \"main\", \"item\": \"scene\", \"timescale\": 0}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("a tick would take no time");
}

#[test]
fn a_rendering_may_not_hold_a_repeat_member() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"rendering\",\"name\": \"main\", \"item\": \"scene\", \"repeat\": true}}]"
    );
    let err =
        utul::Document::parse(path("a.json"), &text).expect_err("a rendering has no `repeat`");

    assert!(err.to_string().contains("repeat"), "{err}");
}

#[test]
fn a_rendering_is_written_back_as_it_was_read() {
    let text = r#"[{"utul":"0.1"},{"type":"rendering","name":"main","item":"scene","palettes":["warm"],"timescale":12}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the rendering is valid");

    assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
}

#[test]
fn omitted_members_are_not_written_out() {
    let text = r#"[{"utul":"0.1"},{"type":"rendering","name":"main","item":"scene"}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the rendering is valid");

    assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
}

#[test]
fn a_rendering_is_read_as_an_item() {
    let document = document(r#"{"type":"rendering","name":"main","item":"scene"}"#);
    let utul::Item::Rendering(rendering) = &document.items()[0] else {
        panic!("the item is a rendering")
    };

    assert_eq!(rendering.name.local_name(), "main");
}

#[test]
fn an_item_holding_a_rendering_is_written_pretty_and_read_back() {
    let text =
        r#"[{"utul":"0.1"},{"type":"rendering","name":"main","item":"scene","palettes":["warm"]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the item is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    assert_eq!(
        written,
        "[\n  { \"utul\": \"0.1\" },\n  {\n    \"type\": \"rendering\",\n    \"name\": \"main\",\n    \"item\": \"scene\",\n    \"palettes\": [\n      \"warm\"\n    ]\n  }\n]"
    );
    let reread = utul::Document::parse(path("a.json"), &written).expect("the item is still valid");
    assert_eq!(reread, document);
}

#[test]
fn palettes_are_written_an_array_with_a_palette_to_a_line() {
    let text = r#"[{"utul":"0.1"},{"type":"rendering","name":"main","item":"scene","palettes":["warm","light"]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the rendering is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    assert_eq!(
        written,
        "[\n  { \"utul\": \"0.1\" },\n  {\n    \"type\": \"rendering\",\n    \"name\": \"main\",\n    \"item\": \"scene\",\n    \"palettes\": [\n      \"warm\",\n      \"light\"\n    ]\n  }\n]"
    );
    let reread = utul::Document::parse(path("a.json"), &written).expect("the item is still valid");
    assert_eq!(reread, document);
}
