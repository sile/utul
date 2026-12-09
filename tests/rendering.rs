fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

fn name(text: &str) -> utul::ItemName {
    utul::ItemName::new(text).expect("no `@`")
}

#[test]
fn a_rendering_holds_a_picture_and_how_to_draw_it() {
    let json = parse(
        r##"{"type": "rendering", "name": "main", "item": "scene", "palettes": ["warm"], "timescale": 12}"##,
    );
    let rendering = utul::Rendering::try_from(json.value()).expect("the rendering is valid");

    assert_eq!(rendering.name.as_str(), "main");
    assert_eq!(rendering.item, utul::ItemRef::Local(name("scene")));
    assert_eq!(rendering.palettes, [utul::ItemRef::Local(name("warm"))]);
    assert_eq!(rendering.timescale.get(), 12);
}

#[test]
fn a_rendering_may_omit_its_palettes_and_timescale() {
    let json = parse(r#"{"type": "rendering", "name": "main", "item": "scene"}"#);
    let rendering = utul::Rendering::try_from(json.value()).expect("the rendering is valid");

    assert!(rendering.palettes.is_empty());
    assert_eq!(rendering.timescale.get(), 8);
}

#[test]
fn a_rendering_may_name_a_picture_and_palettes_of_another_document() {
    let json = parse(
        r#"{"type": "rendering", "name": "main", "item": "scene@room.json", "palettes": ["warm@light.json"]}"#,
    );
    let rendering = utul::Rendering::try_from(json.value()).expect("the rendering is valid");

    assert_eq!(
        rendering
            .item
            .path()
            .expect("an external reference")
            .as_str(),
        "room.json"
    );
    assert_eq!(
        rendering.palettes[0]
            .path()
            .expect("an external reference")
            .as_str(),
        "light.json"
    );
}

#[test]
fn a_rendering_without_an_item_is_an_error() {
    let json = parse(r#"{"type": "rendering", "name": "main"}"#);
    let err = utul::Rendering::try_from(json.value()).expect_err("a rendering draws something");

    assert!(err.to_string().contains("item"), "{err}");
}

#[test]
fn a_rendering_without_a_name_is_an_error() {
    let json = parse(r#"{"type": "rendering", "item": "scene"}"#);
    let err = utul::Rendering::try_from(json.value()).expect_err("a rendering has a name");

    assert!(err.to_string().contains("name"), "{err}");
}

#[test]
fn a_timescale_of_zero_in_a_rendering_is_an_error() {
    let json = parse(r#"{"type": "rendering", "name": "main", "item": "scene", "timescale": 0}"#);
    utul::Rendering::try_from(json.value()).expect_err("a tick would take no time");
}

#[test]
fn a_rendering_may_not_hold_a_repeat_member() {
    let json = parse(r#"{"type": "rendering", "name": "main", "item": "scene", "repeat": true}"#);
    let err = utul::Rendering::try_from(json.value()).expect_err("a rendering has no `repeat`");

    assert!(err.to_string().contains("repeat"), "{err}");
}

#[test]
fn a_rendering_is_written_back_as_it_was_read() {
    // The `type` member belongs to `Item`, so a rendering on its own is
    // written without it.
    let text = r##"{"name":"main","item":"scene","palettes":["warm"],"timescale":12}"##;
    let json = parse(
        r##"{"type": "rendering", "name": "main", "item": "scene", "palettes": ["warm"], "timescale": 12}"##,
    );
    let rendering = utul::Rendering::try_from(json.value()).expect("the rendering is valid");

    assert_eq!(nojson::json(|f| f.value(&rendering)).to_string(), text);
}

#[test]
fn omitted_members_are_not_written_out() {
    let text = r#"{"name":"main","item":"scene"}"#;
    let json = parse(r#"{"type": "rendering", "name": "main", "item": "scene"}"#);
    let rendering = utul::Rendering::try_from(json.value()).expect("the rendering is valid");

    assert_eq!(nojson::json(|f| f.value(&rendering)).to_string(), text);
}

#[test]
fn a_rendering_is_read_as_an_item() {
    let json = parse(r#"{"type":"rendering","name":"main","item":"scene"}"#);
    let item = utul::Item::try_from(json.value()).expect("the item is valid");

    let utul::Item::Rendering(rendering) = item else {
        panic!("the item is a rendering")
    };
    assert_eq!(rendering.name.as_str(), "main");
}

#[test]
fn an_item_holding_a_rendering_is_written_pretty_and_read_back() {
    let text = r#"{"type":"rendering","name":"main","item":"scene","palettes":["warm"]}"#;
    let json = parse(text);
    let item = utul::Item::try_from(json.value()).expect("the item is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&item)
    })
    .to_string();
    assert_eq!(
        written,
        "{\n  \"type\": \"rendering\",\n  \"name\": \"main\",\n  \"item\": \"scene\",\n  \"palettes\": [\n    \"warm\"\n  ]\n}"
    );
    let reread = utul::Item::try_from(parse(&written).value()).expect("the item is still valid");
    assert_eq!(reread, item);
}
