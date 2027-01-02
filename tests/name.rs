fn key() -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(r#"{"name": "cat", "bad": "cat@other"}"#)
        .expect("the test document is valid JSON")
}

fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is valid")
}

fn item_name(at: &str, local_name: &str) -> utul::ItemName {
    utul::ItemName::new(path(at), local_name)
}

#[test]
fn a_name_is_in_the_document_it_is_written_in() {
    let name = item_name("d/e/shared.json", "red");

    assert_eq!(name.path().as_str(), "d/e/shared.json");
    assert_eq!(name.local_name(), "red");
}

#[test]
fn an_item_name_with_an_at_is_a_name() {
    let name = utul::ItemName::new(path("a.json"), "cat@other");
    assert_eq!(name.local_name(), "cat@other");
}

#[test]
fn a_name_is_read_as_the_name_of_the_document_it_is_written_in() {
    let document = utul::Document::parse(
        path("d/e/cat.json"),
        r#"[{"utul":"0.1"},{"type":"sprite","name":"cat","pixels":[]}]"#,
    )
    .expect("the document is valid");

    let name = document.items()[0].name();
    assert_eq!(name.path().as_str(), "d/e/cat.json");
    assert_eq!(name.local_name(), "cat");
}

#[test]
fn an_item_name_with_an_at_is_read_in_a_document() {
    let document = utul::Document::parse(
        path("cat.json"),
        r#"[{"utul":"0.1"},{"type":"sprite","name":"cat@other.json","pixels":[]}]"#,
    )
    .expect("`@` is an ordinary character of a name");

    assert_eq!(document.items()[0].name().local_name(), "cat@other.json");
}

#[test]
fn a_class_name_is_read_and_written_back() {
    let json = key();
    let value = json.value().to_member("name").unwrap().required().unwrap();
    let class = utul::ClassName::try_from(value).expect("a string is a class name");

    assert_eq!(class.as_str(), "cat");
    assert_eq!(nojson::json(|f| f.value(&class)).to_string(), r#""cat""#);
}
