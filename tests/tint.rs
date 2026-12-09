fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

#[test]
fn a_tint_holds_a_name_and_the_picture_it_marks() {
    let json = parse(r#"{"type": "tint", "name": "night", "item": "cat"}"#);
    let tint = utul::Tint::try_from(json.value()).expect("the tint is valid");

    assert_eq!(tint.name.as_str(), "night");
    assert_eq!(
        tint.item,
        utul::ItemRef::Local(utul::ItemName::new("cat").expect("no `@`")),
    );
}

#[test]
fn a_tint_may_mark_a_picture_in_another_document() {
    let json = parse(r#"{"type": "tint", "name": "night", "item": "cat@pets.json"}"#);
    let tint = utul::Tint::try_from(json.value()).expect("the reference is valid");

    assert_eq!(
        tint.item.path().expect("an external reference").as_str(),
        "pets.json"
    );
}

#[test]
fn a_tint_without_an_item_is_an_error() {
    let json = parse(r#"{"type": "tint", "name": "night"}"#);
    let err = utul::Tint::try_from(json.value()).expect_err("a tint marks something");

    assert!(err.to_string().contains("item"), "{err}");
}

#[test]
fn a_tint_without_a_name_is_an_error() {
    let json = parse(r#"{"type": "tint", "item": "cat"}"#);
    let err = utul::Tint::try_from(json.value()).expect_err("a tint has a name");

    assert!(err.to_string().contains("name"), "{err}");
}

#[test]
fn a_key_a_tint_does_not_define_is_an_error() {
    let json = parse(r#"{"type": "tint", "name": "night", "item": "cat", "classes": []}"#);
    let err = utul::Tint::try_from(json.value()).expect_err("`classes` is not defined");

    assert!(err.to_string().contains("classes"), "{err}");
}

#[test]
fn a_tint_is_written_back_as_it_was_read() {
    // The `type` member belongs to `Item`, so a tint on its own is written
    // without it.
    let text = r#"{"name":"night","item":"cat"}"#;
    let json = parse(r#"{"type": "tint", "name": "night", "item": "cat"}"#);
    let tint = utul::Tint::try_from(json.value()).expect("the tint is valid");

    assert_eq!(nojson::json(|f| f.value(&tint)).to_string(), text);
}

#[test]
fn a_tint_is_read_as_an_item() {
    let json = parse(r#"{"type":"tint","name":"night","item":"cat"}"#);
    let item = utul::Item::try_from(json.value()).expect("the item is valid");

    let utul::Item::Tint(tint) = item else {
        panic!("the item is a tint")
    };
    assert_eq!(tint.name.as_str(), "night");
}

#[test]
fn an_item_holding_a_tint_is_written_pretty_and_read_back() {
    let text = r#"{"type":"tint","name":"night","item":"cat"}"#;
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
        "{\n  \"type\": \"tint\",\n  \"name\": \"night\",\n  \"item\": \"cat\"\n}"
    );
    let reread = utul::Item::try_from(parse(&written).value()).expect("the item is still valid");
    assert_eq!(reread, item);
}
