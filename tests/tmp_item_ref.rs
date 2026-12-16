fn item_name(path: &str, local_name: &str) -> utul::tmp::ItemName {
    let path = utul::tmp::DocumentPath::new(path).expect("the test path is valid");
    utul::tmp::ItemName::new(path, local_name).expect("the test name has no `@`")
}

#[test]
fn a_reference_names_an_item_in_its_own_document() {
    let name = item_name("d/e/cat.json", "red");
    let item = utul::tmp::ItemRef::new(name.clone());

    assert_eq!(item.name(), &name);
    assert_eq!(item.path().as_str(), "d/e/cat.json");
}

#[test]
fn references_are_equal_when_their_names_are() {
    let form = utul::tmp::ItemRef::new(item_name("shared.json", "red"));
    assert_eq!(
        form,
        utul::tmp::ItemRef::new(item_name("shared.json", "red"))
    );

    let other_document = utul::tmp::ItemRef::new(item_name("shared.json", "blue"));
    assert_ne!(form, other_document);

    let other_name = utul::tmp::ItemRef::new(item_name("other.json", "red"));
    assert_ne!(form, other_name);
}
