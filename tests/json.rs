fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

#[test]
fn an_object_holding_its_defined_keys_is_accepted() {
    let json = parse(r#"{"name": "g", "item": "grass"}"#);
    utul::check_members(json.value(), &["name", "item"]).expect("both keys are defined");
}

#[test]
fn an_empty_object_is_accepted() {
    let json = parse("{}");
    utul::check_members(json.value(), &["name"]).expect("there is no key to refuse");
}

#[test]
fn a_key_the_item_does_not_define_is_an_error() {
    let json = parse(r#"{"name": "g", "classes": []}"#);
    let err = utul::check_members(json.value(), &["name"]).expect_err("`classes` is not defined");

    assert!(err.to_string().contains("classes"), "{err}");
}

#[test]
fn a_key_written_twice_is_an_error() {
    let json = parse(r#"{"name": "g", "item": "grass", "name": "h"}"#);
    let err =
        utul::check_members(json.value(), &["name", "item"]).expect_err("`name` is written twice");

    assert!(err.to_string().contains("twice"), "{err}");
}

#[test]
fn a_value_that_is_not_an_object_is_an_error() {
    let json = parse("[]");
    utul::check_members(json.value(), &["name"]).expect_err("an array is not an object");
}
