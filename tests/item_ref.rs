fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

#[test]
fn a_local_reference_is_just_a_name() {
    let json = parse(r#""cat""#);
    let item = utul::ItemRef::try_from(json.value()).expect("`cat` is a name");

    assert_eq!(item.name().as_str(), "cat");
    assert!(item.path().is_none());
}

#[test]
fn a_external_reference_splits_at_the_first_at() {
    let json = parse(r#""cat@a/b@c.json""#);
    let item = utul::ItemRef::try_from(json.value()).expect("the path may hold `@`");

    assert_eq!(item.name().as_str(), "cat");
    assert_eq!(item.path().expect("it is external").as_str(), "a/b@c.json");
}

#[test]
fn an_absolute_path_is_refused() {
    let json = parse(r#""cat@/common.json""#);
    let err = utul::ItemRef::try_from(json.value()).expect_err("the path is absolute");

    assert!(err.to_string().contains("relative"), "{err}");
}

#[test]
fn a_path_may_not_step_out() {
    for text in [
        r#""cat@./a.json""#,
        r#""cat@../a.json""#,
        r#""cat@a/../b.json""#,
    ] {
        let json = parse(text);
        utul::ItemRef::try_from(json.value()).expect_err("the path steps out");
    }
}

#[test]
fn a_path_with_an_empty_part_is_refused() {
    for text in [r#""cat@""#, r#""cat@a//b.json""#, r#""cat@a/""#] {
        let json = parse(text);
        utul::ItemRef::try_from(json.value()).expect_err("the path has an empty part");
    }
}

#[test]
fn a_reference_is_written_back_as_it_was_read() {
    for text in [r#""cat""#, r#""cat@common.json""#, r#""cat@a/b@c.json""#] {
        let json = parse(text);
        let item = utul::ItemRef::try_from(json.value()).expect("the reference is valid");

        assert_eq!(nojson::json(|f| f.value(&item)).to_string(), text);
    }
}

#[test]
fn a_path_is_a_path() {
    let path = utul::DocumentPath::new("a/b.json").expect("the path stays in place");

    assert_eq!(path.as_path(), std::path::Path::new("a/b.json"));
}
