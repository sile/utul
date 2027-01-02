#[test]
fn a_reference_names_an_item_by_its_name() {
    let name = utul::ItemName::new("red");
    let item = utul::ItemRef::new(name.clone());

    assert_eq!(item.name(), &name);
}

#[test]
fn references_are_equal_when_their_names_are() {
    let form = utul::ItemRef::new(utul::ItemName::new("red"));
    assert_eq!(form, utul::ItemRef::new(utul::ItemName::new("red")));

    let other_name = utul::ItemRef::new(utul::ItemName::new("blue"));
    assert_ne!(form, other_name);
}

#[test]
fn an_item_reference_is_read_as_a_name() {
    let document =
        utul::Document::parse(r#"[{"utul":"0.1"},{"type":"alias","name":"a","item":"cat"}]"#)
            .expect("the document is valid");
    let item = match &document.items()[0] {
        utul::Item::Alias(alias) => &alias.item,
        _ => panic!("the item is an alias"),
    };

    assert_eq!(item.name().local_name(), "cat");
}

#[test]
fn a_reference_with_at_is_a_name_containing_at() {
    let document = utul::Document::parse(
        r#"[{"utul":"0.1"},{"type":"alias","name":"a","item":"cat@shared.json"}]"#,
    )
    .expect("the document is valid");
    let item = match &document.items()[0] {
        utul::Item::Alias(alias) => &alias.item,
        _ => panic!("the item is an alias"),
    };

    assert_eq!(item.name().local_name(), "cat@shared.json");
}

#[test]
fn a_reference_is_not_split_at_at() {
    let document = utul::Document::parse(
        r#"[{"utul":"0.1"},{"type":"alias","name":"a","item":"cat@a/b@c.json"}]"#,
    )
    .expect("the document is valid");
    let item = match &document.items()[0] {
        utul::Item::Alias(alias) => &alias.item,
        _ => panic!("the item is an alias"),
    };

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
        let document =
            utul::Document::parse(&text).expect("`@` is an ordinary character of a name");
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
        let document = utul::Document::parse(&written).expect("the document is valid");

        assert_eq!(nojson::json(|f| f.value(&document)).to_string(), written);
    }
}
