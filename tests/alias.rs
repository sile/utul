fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

#[test]
fn an_alias_names_an_item() {
    let json = parse(r#"{"name": "g", "item": "grass"}"#);
    let alias = utul::Alias::try_from(json.value()).expect("the alias is valid");

    assert_eq!(alias.name.as_str(), "g");
    assert_eq!(alias.item.name().as_str(), "grass");
    assert!(alias.item.path().is_none());
}

#[test]
fn an_alias_may_name_an_item_of_another_document() {
    let json = parse(r#"{"name": "g", "item": "grass@common.json"}"#);
    let alias = utul::Alias::try_from(json.value()).expect("the alias is valid");

    assert_eq!(alias.item.name().as_str(), "grass");
    assert_eq!(
        alias.item.path().expect("it is external").as_str(),
        "common.json"
    );
}

#[test]
fn name_and_item_are_required() {
    for text in [r#"{"item": "grass"}"#, r#"{"name": "g"}"#] {
        let json = parse(text);
        utul::Alias::try_from(json.value()).expect_err("a member is missing");
    }
}

#[test]
fn an_alias_name_may_not_hold_an_at() {
    let json = parse(r#"{"name": "g@a.json", "item": "grass"}"#);
    utul::Alias::try_from(json.value()).expect_err("an item name never holds `@`");
}

#[test]
fn an_alias_has_no_classes() {
    let json = parse(r#"{"name": "g", "item": "grass", "classes": ["body"]}"#);
    utul::Alias::try_from(json.value()).expect_err("an alias does not define classes");
}

#[test]
fn an_alias_may_not_be_written_twice() {
    let json = parse(r#"{"name": "g", "item": "grass", "item": "reed"}"#);
    utul::Alias::try_from(json.value()).expect_err("`item` is written twice");
}

#[test]
fn an_alias_is_written_back_as_it_was_read() {
    for text in [
        r#"{"name":"g","item":"grass"}"#,
        r#"{"name":"g","item":"grass@common.json"}"#,
    ] {
        let json = parse(text);
        let alias = utul::Alias::try_from(json.value()).expect("the alias is valid");

        assert_eq!(nojson::json(|f| f.value(&alias)).to_string(), text);
    }
}
