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
        "[\n  {\n    \"utul\": \"0.1\"\n  },\n  {\n    \"type\": \"composition\",\n    \"name\": \"scene\",\n    \"width\": 2,\n    \"height\": 1,\n    \"placements\": []\n  }\n]"
    );
}

/// Writes the document `items` hold pretty, the way the tests above do.
fn pretty(items: &str) -> String {
    let text = format!("[{{\"utul\":\"0.1\"}},{items}]");
    let document = utul::Document::parse(path("a.json"), &text).expect("the document is valid");
    nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string()
}

#[test]
fn the_classes_and_pixels_of_a_sprite_are_each_on_one_line() {
    let written = pretty(
        r#"{"type":"sprite","name":"cat","classes":["body","tail"],"pixels":["⬛⬜⬛","⬜⬛⬜"]}"#,
    );

    assert_eq!(
        written,
        "[\n  {\n    \"utul\": \"0.1\"\n  },\n  {\n    \"type\": \"sprite\",\n    \"name\": \"cat\",\n    \"classes\": [\"body\", \"tail\"],\n    \"pixels\": [\"⬛⬜⬛\", \"⬜⬛⬜\"]\n  }\n]"
    );
}

#[test]
fn the_tiles_of_a_tilemap_are_on_one_line() {
    let written = pretty(
        r#"{"type":"sprite","name":"t","pixels":["⬛"]},{"type":"tilemap","name":"f","tiles":[["t","t"],["t","t"]]}"#,
    );

    assert!(
        written.ends_with("    \"tiles\": [[\"t\", \"t\"], [\"t\", \"t\"]]\n  }\n]"),
        "{written}"
    );
}

#[test]
fn the_palettes_of_a_rendering_are_on_one_line() {
    let written = pretty(
        r#"{"type":"sprite","name":"s","pixels":["⬛"]},{"type":"palette","name":"a","colors":[]},{"type":"palette","name":"b","colors":[]},{"type":"rendering","name":"r","item":"s","palettes":["a","b"]}"#,
    );

    assert!(
        written.ends_with("    \"palettes\": [\"a\", \"b\"]\n  }\n]"),
        "{written}"
    );
}

#[test]
fn the_colors_of_a_palette_are_indented_one_rule_per_line() {
    let written = pretty(
        r##"{"type":"palette","name":"p","colors":[{"ink":"#000000"},{"blank":"#ffffff"}]}"##,
    );

    assert_eq!(
        written,
        "[\n  {\n    \"utul\": \"0.1\"\n  },\n  {\n    \"type\": \"palette\",\n    \"name\": \"p\",\n    \"colors\": [\n      {\n        \"ink\": \"#000000\"\n      },\n      {\n        \"blank\": \"#ffffff\"\n      }\n    ]\n  }\n]"
    );
}

#[test]
fn a_compact_formatter_still_writes_everything_on_one_line() {
    let text =
        r#"[{"utul":"0.1"},{"type":"sprite","name":"cat","classes":["body"],"pixels":["⬛⬜"]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the document is valid");

    assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
}
