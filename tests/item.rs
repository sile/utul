fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

fn sprite(kind: &str) -> String {
    format!(r#"{{"type":"{kind}","name":"cat","pixels":["⬛⬜"]}}"#)
}

#[test]
fn a_sprite_is_read_as_an_item() {
    let json = parse(&sprite("sprite"));
    let item = utul::Item::try_from(json.value()).expect("the item is valid");

    let utul::Item::Sprite(sprite) = item else {
        panic!("the item is a sprite")
    };
    assert_eq!(sprite.name.as_str(), "cat");
}

#[test]
fn an_unknown_type_is_an_error() {
    let json = parse(&sprite("picture"));
    let err = utul::Item::try_from(json.value()).expect_err("`picture` is not an item type");

    assert!(err.to_string().contains("picture"), "{err}");
}

#[test]
fn an_item_without_a_type_is_an_error() {
    let json = parse(r#"{"name": "cat", "pixels": ["⬛"]}"#);
    let err = utul::Item::try_from(json.value()).expect_err("an item has a type");

    assert!(err.to_string().contains("type"), "{err}");
}

#[test]
fn a_key_the_item_type_does_not_define_is_an_error() {
    let json = parse(r#"{"type": "sprite", "name": "cat", "colours": []}"#);
    let err = utul::Item::try_from(json.value()).expect_err("`colours` is not defined");

    assert!(err.to_string().contains("colours"), "{err}");
}

#[test]
fn an_item_is_written_back_with_its_type_first() {
    let text = r#"{"type":"sprite","name":"cat","pixels":["⬛⬜"]}"#;
    let json = parse(text);
    let item = utul::Item::try_from(json.value()).expect("the item is valid");

    assert_eq!(nojson::json(|f| f.value(&item)).to_string(), text);
}

#[test]
fn an_item_is_written_pretty_with_the_rest_indented_from_the_type() {
    let json =
        parse(r#"{"type":"composition","name":"scene","width":2,"height":1,"placements":[]}"#);
    let item = utul::Item::try_from(json.value()).expect("the item is valid");

    let text = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&item)
    })
    .to_string();
    assert_eq!(
        text,
        "{\n  \"type\": \"composition\",\n  \"name\": \"scene\",\n  \"width\": 2,\n  \"height\": 1,\n  \"placements\": []\n}"
    );
}
