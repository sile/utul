fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn document(text: &str) -> utul::Document {
    let text = format!("[{{\"utul\":\"0.1\"}},{text}]");
    utul::Document::parse(path("a.json"), &text).expect("the test document is valid JSON")
}

fn tilemap(text: &str) -> utul::Tilemap {
    let document = document(&format!(r#"{{"type":"tilemap",{text}}}"#));
    let utul::Item::Tilemap(tilemap) = document.items()[0].clone() else {
        panic!("the item is a tilemap")
    };
    tilemap
}

#[test]
fn a_tilemap_tiles_pictures_on_a_grid() {
    let tilemap = tilemap(r#""name": "field", "tiles": [["grass", "road"], ["road", "grass"]]"#);

    assert_eq!(tilemap.name.local_name(), "field");
    assert_eq!(tilemap.tiles.size(), utul::Size::new(2, 2));
    let first = &tilemap.tiles.lines()[0];
    assert_eq!(first.tiles()[0].name().local_name(), "grass");
    assert_eq!(first.tiles()[0].path().as_str(), "a.json");
}

#[test]
fn a_tile_may_name_an_item_of_another_document() {
    let tilemap = tilemap(r#""name": "field", "tiles": [["grass@common.json"]]"#);
    let tile = &tilemap.tiles.lines()[0].tiles()[0];

    assert_eq!(tile.name().local_name(), "grass");
    assert_eq!(tile.path().as_str(), "common.json");
}

#[test]
fn an_empty_tilemap_is_allowed() {
    let tilemap = tilemap(r#""name": "field", "tiles": []"#);

    assert!((tilemap.tiles.is_empty()));
    assert_eq!(tilemap.tiles.size(), utul::Size::EMPTY);
}

#[test]
fn rows_of_different_lengths_are_an_error() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"tilemap\",\"name\": \"field\", \"tiles\": [[\"grass\", \"road\"], [\"road\"]]}}]"
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("the rows differ in length");

    assert!(err.to_string().contains("row"), "{err}");
}

#[test]
fn name_and_tiles_are_required() {
    for text in [
        r#"[{"utul":"0.1"},{"type":"tilemap","tiles": [["grass"]]}]"#,
        r#"[{"utul":"0.1"},{"type":"tilemap","name": "field"}]"#,
    ] {
        utul::Document::parse(path("a.json"), text).expect_err("a member is missing");
    }
}

#[test]
fn a_tilemap_may_not_hold_a_member_it_does_not_define() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"tilemap\",\"name\": \"field\", \"tiles\": [], \"width\": 2}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("a tilemap has no `width` of its own");
}

#[test]
fn a_tilemap_is_written_back_as_it_was_read() {
    for text in [
        r#"[{"utul":"0.1"},{"type":"tilemap","name":"field","tiles":[]}]"#,
        r#"[{"utul":"0.1"},{"type":"tilemap","name":"field","tiles":[["grass","road"],["road","grass@common.json"]]}]"#,
    ] {
        let document = utul::Document::parse(path("a.json"), text).expect("the tilemap is valid");

        assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
    }
}

#[test]
fn a_tilemap_writes_its_rows_on_one_line_each_and_its_cells_on_their_own() {
    let text = r#"[{"utul":"0.1"},{"type":"tilemap","name":"field","tiles":[["grass","road"],["road","grass"]]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the tilemap is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    assert_eq!(
        written,
        "[\n  {\n    \"utul\": \"0.1\"\n  },\n  {\n    \"type\": \"tilemap\",\n    \"name\": \"field\",\n    \"tiles\": [\n      [\"grass\", \"road\"],\n      [\"road\", \"grass\"]\n    ]\n  }\n]"
    );
    let reread = utul::Document::parse(path("a.json"), &written).expect("the item is still valid");
    assert_eq!(reread, document);
}
