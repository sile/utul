fn effect(item: &str) -> utul::Effect {
    let text =
        format!(r#"[{{"utul":"0.1"}},{{"type":"effect","name":"a","item":{item},"ops":[]}}]"#);
    let document = utul::Document::parse(&text).expect("the document is valid");
    match &document.items()[0] {
        utul::Item::Effect(effect) => effect.clone(),
        _ => panic!("the item is an effect"),
    }
}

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
    let effect = effect(r#""cat""#);

    assert_eq!(effect.item.name().as_str(), "cat");
}

#[test]
fn a_reference_with_at_is_a_name_containing_at() {
    let effect = effect(r#""cat@shared.json""#);

    assert_eq!(effect.item.name().as_str(), "cat@shared.json");
}

#[test]
fn a_reference_is_not_split_at_at() {
    let effect = effect(r#""cat@a/b@c.json""#);

    assert_eq!(effect.item.name().as_str(), "cat@a/b@c.json");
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
        let effect = effect(&format!(r#""cat@{written}""#));

        assert_eq!(effect.item.name().as_str(), format!("cat@{written}"));
    }
}

#[test]
fn a_reference_is_written_back_as_it_was_read() {
    for text in [r#""cat""#, r#""cat@common.json""#, r#""cat@a/b@c.json""#] {
        let written =
            format!(r#"[{{"utul":"0.1"}},{{"type":"effect","name":"a","item":{text},"ops":[]}}]"#);
        let document = utul::Document::parse(&written).expect("the document is valid");

        assert_eq!(nojson::json(|f| f.value(&document)).to_string(), written);
    }
}
