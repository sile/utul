fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn document(text: &str) -> utul::Document {
    let text = format!("[{{\"utul\":\"0.1\"}},{text}]");
    utul::Document::parse(path("a.json"), &text).expect("the test document is valid JSON")
}

fn tint(text: &str) -> utul::Tint {
    let document = document(&format!(r#"{{"type":"tint",{text}}}"#));
    let utul::Item::Tint(tint) = document.items()[0].clone() else {
        panic!("the item is a tint")
    };
    tint
}

#[test]
fn a_tint_holds_a_name_and_the_picture_it_marks() {
    let tint = tint(r#""name": "night", "item": "cat""#);

    assert_eq!(tint.name.local_name(), "night");
    assert_eq!(
        tint.item,
        utul::ItemRef::new(utul::ItemName::new(path("a.json"), "cat").expect("no `@`"))
    );
}

#[test]
fn a_tint_may_mark_a_picture_in_another_document() {
    let tint = tint(r#""name": "night", "item": "cat@pets.json""#);

    assert_eq!(tint.item.path().as_str(), "pets.json");
}

#[test]
fn a_tint_without_an_item_is_an_error() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"tint\",\"name\": \"night\"}}]"
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("a tint marks something");

    assert!(err.to_string().contains("item"), "{err}");
}

#[test]
fn a_tint_without_a_name_is_an_error() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"tint\",\"item\": \"cat\"}}]"
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("a tint has a name");

    assert!(err.to_string().contains("name"), "{err}");
}

#[test]
fn a_key_a_tint_does_not_define_is_an_error() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"tint\",\"name\": \"night\", \"item\": \"cat\", \"classes\": []}}]"
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("`classes` is not defined");

    assert!(err.to_string().contains("classes"), "{err}");
}

#[test]
fn a_tint_is_written_back_as_it_was_read() {
    let text = r#"[{"utul":"0.1"},{"type":"tint","name":"night","item":"cat"}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the tint is valid");

    assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
}

#[test]
fn a_tint_is_read_as_an_item() {
    let document = document(r#"{"type":"tint","name":"night","item":"cat"}"#);
    let utul::Item::Tint(tint) = &document.items()[0] else {
        panic!("the item is a tint")
    };

    assert_eq!(tint.name.local_name(), "night");
}

#[test]
fn an_item_holding_a_tint_is_written_pretty_and_read_back() {
    let text = r#"[{"utul":"0.1"},{"type":"tint","name":"night","item":"cat"}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the item is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    assert_eq!(
        written,
        "[\n  {\n    \"utul\": \"0.1\"\n  },\n  {\n    \"type\": \"tint\",\n    \"name\": \"night\",\n    \"item\": \"cat\"\n  }\n]"
    );
    let reread = utul::Document::parse(path("a.json"), &written).expect("the item is still valid");
    assert_eq!(reread, document);
}
