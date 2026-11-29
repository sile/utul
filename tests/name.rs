fn key() -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(r#"{"name": "cat", "bad": "cat@other"}"#)
        .expect("the test document is valid JSON")
}

#[test]
fn an_item_name_is_read_from_a_json_string() {
    let json = key();
    let value = json.value().to_member("name").unwrap().required().unwrap();
    let name = utul::ItemName::try_from(value).expect("`cat` has no `@`");

    assert_eq!(name.as_str(), "cat");
}

#[test]
fn an_item_name_with_an_at_is_refused() {
    let json = key();
    let value = json.value().to_member("bad").unwrap().required().unwrap();
    let err = utul::ItemName::try_from(value).expect_err("`cat@other` has an `@`");

    assert!(err.to_string().contains('@'), "{err}");
}

#[test]
fn an_item_name_is_written_back_as_a_string() {
    let name = utul::ItemName::new("cat").expect("`cat` has no `@`");
    let text = nojson::json(|f| f.value(&name)).to_string();

    assert_eq!(text, r#""cat""#);
}

#[test]
fn a_class_name_is_read_and_written_back() {
    let json = key();
    let value = json.value().to_member("name").unwrap().required().unwrap();
    let class = utul::ClassName::try_from(value).expect("a string is a class name");

    assert_eq!(class.as_str(), "cat");
    assert_eq!(
        nojson::json(|f| f.value(&class)).to_string(),
        r#""cat""#
    );
}
