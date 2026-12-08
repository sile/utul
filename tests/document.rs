fn sprite(name: &str) -> String {
    format!(r#"{{"type":"sprite","name":"{name}","pixels":["⬛⬜"]}}"#)
}

#[test]
fn a_document_is_read_into_its_items() {
    let text = format!("[{},{}]", sprite("cat"), sprite("dog"));
    let document = utul::Document::parse(&text).expect("the document is valid");

    assert_eq!(document.items().len(), 2);
    let utul::Item::Sprite(cat) = &document.items()[0] else {
        panic!("the item is a sprite")
    };
    assert_eq!(cat.name.as_str(), "cat");
}

#[test]
fn a_document_with_no_items_is_read() {
    let document = utul::Document::parse("[]").expect("an empty array is a document");

    assert!(document.items().is_empty());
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
    let err = utul::Document::parse(r#"[{"type":"sprite","name":"cat"}]"#)
        .expect_err("a sprite has pixels");

    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");

    let err = utul::Document::parse("[1]").expect_err("an item is an object");
    assert!(matches!(err, utul::DocumentError::Json(_)), "{err}");
}

#[test]
fn an_error_says_where_it_is() {
    let text = "[\n  {\"type\":\"nope\"}\n]";
    let err = utul::Document::parse(text).expect_err("no such type");
    let utul::DocumentError::Json(json) = &err;

    let (line, _) = json
        .get_line_and_column_numbers(text)
        .expect("the position is in the text");
    assert_eq!(line.get(), 2);
}
