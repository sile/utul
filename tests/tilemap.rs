fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

#[test]
fn a_tilemap_tiles_pictures_on_a_grid() {
    let json = parse(r#"{"name": "field", "tiles": [["grass", "road"], ["road", "grass"]]}"#);
    let tilemap = utul::Tilemap::try_from(json.value()).expect("the tilemap is valid");

    assert_eq!(tilemap.name.as_str(), "field");
    assert_eq!(
        tilemap.tiles.size(),
        utul::Size {
            width: 2,
            height: 2
        }
    );
    let first = &tilemap.tiles.lines()[0];
    assert_eq!(first.tiles()[0].name().as_str(), "grass");
    assert!(first.tiles()[0].path().is_none());
}

#[test]
fn a_tile_may_name_an_item_of_another_document() {
    let json = parse(r#"{"name": "field", "tiles": [["grass@common.json"]]}"#);
    let tilemap = utul::Tilemap::try_from(json.value()).expect("the tilemap is valid");
    let tile = &tilemap.tiles.lines()[0].tiles()[0];

    assert_eq!(tile.name().as_str(), "grass");
    assert_eq!(tile.path().expect("it is external").as_str(), "common.json");
}

#[test]
fn an_empty_tilemap_is_allowed() {
    let json = parse(r#"{"name": "field", "tiles": []}"#);
    let tilemap = utul::Tilemap::try_from(json.value()).expect("there is no cell");

    assert!(tilemap.tiles.is_empty());
    assert_eq!(tilemap.tiles.size(), utul::Size::EMPTY);
}

#[test]
fn rows_of_different_lengths_are_an_error() {
    let json = parse(r#"{"name": "field", "tiles": [["grass", "road"], ["road"]]}"#);
    let err = utul::Tilemap::try_from(json.value()).expect_err("the rows differ in length");

    assert!(err.to_string().contains("row"), "{err}");
}

#[test]
fn name_and_tiles_are_required() {
    for text in [r#"{"tiles": [["grass"]]}"#, r#"{"name": "field"}"#] {
        let json = parse(text);
        utul::Tilemap::try_from(json.value()).expect_err("a member is missing");
    }
}

#[test]
fn a_tilemap_may_not_hold_a_member_it_does_not_define() {
    let json = parse(r#"{"name": "field", "tiles": [], "width": 2}"#);
    utul::Tilemap::try_from(json.value()).expect_err("a tilemap has no `width` of its own");
}

#[test]
fn a_tilemap_is_written_back_as_it_was_read() {
    for text in [
        r#"{"name":"field","tiles":[]}"#,
        r#"{"name":"field","tiles":[["grass","road"],["road","grass@common.json"]]}"#,
    ] {
        let json = parse(text);
        let tilemap = utul::Tilemap::try_from(json.value()).expect("the tilemap is valid");

        assert_eq!(nojson::json(|f| f.value(&tilemap)).to_string(), text);
    }
}
