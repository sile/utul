fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn parse(text: &str) -> utul::Document {
    let text = format!("[{{\"utul\":\"0.1\"}},{text}]");
    utul::Document::parse(path("a.json"), &text).expect("the test document is valid JSON")
}

fn alias(text: &str) -> utul::Alias {
    let document = parse(&format!(r#"{{"type":"alias",{text}}}"#));
    let utul::Item::Alias(alias) = document.items()[0].clone() else {
        panic!("the item is an alias")
    };
    alias
}

#[test]
fn an_alias_names_an_item() {
    let alias = alias(r#""name": "g", "item": "grass""#);

    assert_eq!(alias.name.local_name(), "g");
    assert_eq!(alias.item.name().local_name(), "grass");
    assert_eq!(alias.item.path().as_str(), "a.json");
}

#[test]
fn an_alias_may_name_an_item_of_another_document() {
    let alias = alias(r#""name": "g", "item": "grass@common.json""#);

    assert_eq!(alias.item.name().local_name(), "grass");
    assert_eq!(alias.item.path().as_str(), "common.json");
}

#[test]
fn name_and_item_are_required() {
    for text in [
        r#"[{"utul":"0.1"},{"type":"alias","item": "grass"}]"#,
        r#"[{"utul":"0.1"},{"type":"alias","name": "g"}]"#,
    ] {
        utul::Document::parse(path("a.json"), text).expect_err("a member is missing");
    }
}

#[test]
fn an_alias_name_may_not_hold_an_at() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"alias\",\"name\": \"g@a.json\", \"item\": \"grass\"}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("an item name never holds `@`");
}

#[test]
fn an_alias_has_no_classes() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"alias\",\"name\": \"g\", \"item\": \"grass\", \"classes\": [\"body\"]}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("an alias does not define classes");
}

#[test]
fn an_alias_may_not_be_written_twice() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"alias\",\"name\": \"g\", \"item\": \"grass\", \"item\": \"reed\"}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("`item` is written twice");
}

#[test]
fn an_alias_is_written_back_as_it_was_read() {
    for text in [
        r#"[{"utul":"0.1"},{"type":"alias","name":"g","item":"grass"}]"#,
        r#"[{"utul":"0.1"},{"type":"alias","name":"g","item":"grass@common.json"}]"#,
    ] {
        let document = utul::Document::parse(path("a.json"), text).expect("the alias is valid");

        assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
    }
}

#[test]
fn an_alias_is_written_with_the_caller_s_formatter() {
    let text = r#"[{"utul":"0.1"},{"type":"alias","name":"kitty","item":"cat"}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the alias is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    assert_eq!(
        written,
        "[\n  { \"utul\": \"0.1\" },\n  {\n    \"type\": \"alias\",\n    \"name\": \"kitty\",\n    \"item\": \"cat\"\n  }\n]"
    );
    let reread = utul::Document::parse(path("a.json"), &written).expect("the item is still valid");
    assert_eq!(reread, document);
}
