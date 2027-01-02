fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is valid")
}

fn item_name(at: &str, local_name: &str) -> utul::ItemName {
    utul::ItemName::new(path(at), local_name)
}

#[test]
fn a_reference_names_an_item_in_its_own_document() {
    let name = item_name("d/e/cat.json", "red");
    let item = utul::ItemRef::new(name.clone());

    assert_eq!(item.name(), &name);
    assert_eq!(item.path().as_str(), "d/e/cat.json");
}

#[test]
fn references_are_equal_when_their_names_are() {
    let form = utul::ItemRef::new(item_name("shared.json", "red"));
    assert_eq!(form, utul::ItemRef::new(item_name("shared.json", "red")));

    let other_document = utul::ItemRef::new(item_name("shared.json", "blue"));
    assert_ne!(form, other_document);

    let other_name = utul::ItemRef::new(item_name("other.json", "red"));
    assert_ne!(form, other_name);
}

#[test]
fn a_reference_without_at_names_the_same_document_as_the_one_it_is_written_in() {
    let document = utul::Document::parse(
        path("d/e/cat.json"),
        r#"[{"utul":"0.1"},{"type":"alias","name":"a","item":"cat"}]"#,
    )
    .expect("the document is valid");
    let item = match &document.items()[0] {
        utul::Item::Alias(alias) => &alias.item,
        _ => panic!("the item is an alias"),
    };

    assert_eq!(item.path().as_str(), "d/e/cat.json");
    assert_eq!(item.name().local_name(), "cat");
}

#[test]
fn a_reference_with_at_names_it_in_the_writing_document() {
    let document = utul::Document::parse(
        path("d/e/bar.json"),
        r#"[{"utul":"0.1"},{"type":"alias","name":"a","item":"cat@shared.json"}]"#,
    )
    .expect("the document is valid");
    let item = match &document.items()[0] {
        utul::Item::Alias(alias) => &alias.item,
        _ => panic!("the item is an alias"),
    };

    assert_eq!(item.path().as_str(), "d/e/bar.json");
    assert_eq!(item.name().local_name(), "cat@shared.json");
}

#[test]
fn a_reference_is_not_split_at_at() {
    let document = utul::Document::parse(
        path("bar.json"),
        r#"[{"utul":"0.1"},{"type":"alias","name":"a","item":"cat@a/b@c.json"}]"#,
    )
    .expect("the document is valid");
    let item = match &document.items()[0] {
        utul::Item::Alias(alias) => &alias.item,
        _ => panic!("the item is an alias"),
    };

    assert_eq!(item.path().as_str(), "bar.json");
    assert_eq!(item.name().local_name(), "cat@a/b@c.json");
}

#[test]
fn any_text_after_at_is_a_name() {
    for written in [
        "/common.json",
        "./a.json",
        "../a.json",
        "",
        "a//b.json",
        "a/",
    ] {
        let text =
            format!(r#"[{{"utul":"0.1"}},{{"type":"alias","name":"a","item":"cat@{written}"}}]"#);
        let document = utul::Document::parse(path("bar.json"), &text)
            .expect("`@` is an ordinary character of a name");
        let utul::Item::Alias(alias) = &document.items()[0] else {
            panic!("the item is an alias");
        };
        assert_eq!(alias.item.name().local_name(), format!("cat@{written}"));
    }
}

#[test]
fn a_reference_is_written_back_as_it_was_read() {
    for text in [r#""cat""#, r#""cat@common.json""#, r#""cat@a/b@c.json""#] {
        let written = format!(r#"[{{"utul":"0.1"}},{{"type":"alias","name":"a","item":{text}}}]"#);
        let document =
            utul::Document::parse(path("bar.json"), &written).expect("the document is valid");

        assert_eq!(nojson::json(|f| f.value(&document)).to_string(), written);
    }
}
