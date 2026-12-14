fn item_name(path: &str, local_name: &str) -> utul::tmp::ItemName {
    let path = utul::tmp::DocumentPath::new(path).expect("the test path is valid");
    utul::tmp::ItemName::new(path, local_name).expect("the test name has no `@`")
}

#[test]
fn a_name_is_reached_from_the_tmp_module() {
    let name = item_name("d/e/shared.json", "red");

    assert_eq!(name.path().as_str(), "d/e/shared.json");
    assert_eq!(name.local_name(), "red");
}
