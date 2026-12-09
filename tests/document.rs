const HEADER: &str = r#"{"utul":"0.1"}"#;

fn sprite(name: &str) -> String {
    format!(r#"{{"type":"sprite","name":"{name}","pixels":["⬛⬜"]}}"#)
}

#[test]
fn a_document_is_read_into_its_items() {
    let text = with_header(&format!("{},{}", sprite("cat"), sprite("dog")));
    let document = utul::Document::parse(&text).expect("the document is valid");

    assert_eq!(document.items().len(), 2);
    let utul::Item::Sprite(cat) = &document.items()[0] else {
        panic!("the item is a sprite")
    };
    assert_eq!(cat.name.as_str(), "cat");
}

#[test]
fn a_document_of_only_a_header_is_read() {
    let text = format!("[{HEADER}]");
    let document = utul::Document::parse(&text).expect("a header alone is a document");

    assert!(document.items().is_empty());
}

fn with_header(items: &str) -> String {
    format!("[{HEADER},{items}]")
}

#[test]
fn a_name_is_the_name_of_only_one_item() {
    let text = with_header(&format!("{},{}", sprite("cat"), sprite("cat")));
    let err = utul::Document::parse(&text).expect_err("`cat` is written twice");

    let utul::DocumentError::DuplicateName { name } = &err else {
        panic!("the name is written twice: {err}")
    };
    assert_eq!(name.as_str(), "cat");
}

#[test]
fn items_of_different_kinds_may_not_share_a_name() {
    let text = with_header(&format!(
        r#"{},{{"type":"alias","name":"cat","item":"cat"}}"#,
        sprite("cat")
    ));
    let err = utul::Document::parse(&text).expect_err("`cat` is written twice");

    let utul::DocumentError::DuplicateName { name } = &err else {
        panic!("the name is written twice: {err}")
    };
    assert_eq!(name.as_str(), "cat");
}

#[test]
fn items_may_hold_different_names() {
    let text = with_header(&format!("{},{}", sprite("cat"), sprite("dog")));
    let document = utul::Document::parse(&text).expect("each name is its own");

    assert_eq!(document.items().len(), 2);
}

#[test]
fn a_document_lists_the_documents_it_refers_to() {
    let text = with_header(
        r#"{"type":"tint","name":"red","item":"cat@pets.json"},
        {"type":"transformation","name":"cut","item":"dog@pets.json","ops":[]},
        {"type":"alias","name":"cat","item":"fox@wild.json"}"#,
    );
    let document = utul::Document::parse(&text).expect("the document is valid");

    let paths: Vec<&str> = document
        .external_paths()
        .map(|path| path.as_str())
        .collect();
    assert_eq!(paths, ["pets.json", "wild.json"]);
}

#[test]
fn a_document_that_refers_to_nothing_lists_no_document() {
    let text = with_header(&sprite("cat"));
    let document = utul::Document::parse(&text).expect("the document is valid");

    assert_eq!(document.external_paths().count(), 0);
}

#[test]
fn a_name_in_this_document_is_not_a_document() {
    let text = with_header(&format!(
        r#"{},
        {{"type":"alias","name":"cat2","item":"cat"}}"#,
        sprite("cat")
    ));
    let document = utul::Document::parse(&text).expect("the document is valid");

    assert_eq!(document.external_paths().count(), 0);
}

#[test]
fn text_that_is_not_json_is_an_error() {
    let err = utul::Document::parse("[{").expect_err("the text is cut short");

    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");
}

#[test]
fn text_that_is_not_an_array_is_an_error() {
    let err = utul::Document::parse("{").expect_err("the text is cut short");
    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");

    let err = utul::Document::parse("{} ").expect_err("a document is an array");
    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");
}

#[test]
fn an_item_that_is_not_valid_is_an_error() {
    let text = with_header(r#"{"type":"sprite","name":"cat"}"#);
    let err = utul::Document::parse(&text).expect_err("a sprite has pixels");

    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");

    let text = format!("[{HEADER},1]");
    let err = utul::Document::parse(&text).expect_err("an item is an object");
    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");
}

#[test]
fn an_error_says_where_it_is() {
    let text = format!("[{HEADER},\n  {{\"type\":\"nope\"}}\n]");
    let err = utul::Document::parse(&text).expect_err("no such type");
    let utul::DocumentError::Json(json) = &err else {
        panic!("a type that is not known is a JSON error: {err}")
    };

    let (line, _) = json
        .get_line_and_column_numbers(&text)
        .expect("the position is in the text");
    assert_eq!(line.get(), 2);
}

#[test]
fn an_empty_document_is_an_error() {
    let err = utul::Document::parse("[]").expect_err("a document starts with a header");

    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");
}

#[test]
fn a_document_without_a_header_is_an_error() {
    let text = format!("[{}]", sprite("cat"));
    let err = utul::Document::parse(&text).expect_err("a sprite is not a header");

    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");
}

#[test]
fn a_header_holds_utul_and_nothing_else() {
    let text = r#"[{"utul":"0.1","type":"sprite"}]"#;
    let err = utul::Document::parse(text).expect_err("a header holds only `utul`");

    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");
}

#[test]
fn a_header_must_hold_utul() {
    let err = utul::Document::parse("[{}]").expect_err("a header holds `utul`");

    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");
}

#[test]
fn a_header_may_not_hold_utul_twice() {
    let text = r#"[{"utul":"0.1","utul":"0.1"}]"#;
    let err = utul::Document::parse(text).expect_err("`utul` is written twice");

    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");
}

#[test]
fn a_version_is_major_dot_minor() {
    for version in ["0", "0.1.2", "0.1a", "0.", ".1", "", "0.a", "a.1"] {
        let text = format!(r#"[{{"utul":"{version}"}}]"#);
        let err = utul::Document::parse(&text).expect_err("not `major.minor`");
        assert!(
            matches!(err, utul::DocumentError::Json(_)),
            "{version}: {err}"
        );
    }
}

#[test]
fn a_version_this_crate_does_not_read_is_an_error() {
    let text = r#"[{"utul":"0.2"}]"#;
    let err = utul::Document::parse(text).expect_err("this crate reads 0.1");

    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");
}

#[test]
fn only_the_header_may_hold_utul() {
    let text =
        format!(r#"[{HEADER},{{"type":"sprite","name":"cat","pixels":["⬛"],"utul":"0.1"}}]"#);
    let err = utul::Document::parse(&text).expect_err("`utul` is not allowed here");

    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");
}
