fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is valid")
}

fn item_name(at: &str, local_name: &str) -> utul::ItemName {
    utul::ItemName::new(path(at), local_name).expect("the test name has no `@`")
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
    assert_eq!(
        form,
        utul::ItemRef::new(item_name("shared.json", "red"))
    );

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
fn a_reference_with_at_is_joined_to_the_writing_document() {
    let document = utul::Document::parse(
        path("d/e/bar.json"),
        r#"[{"utul":"0.1"},{"type":"alias","name":"a","item":"cat@shared.json"}]"#,
    )
    .expect("the document is valid");
    let item = match &document.items()[0] {
        utul::Item::Alias(alias) => &alias.item,
        _ => panic!("the item is an alias"),
    };

    assert_eq!(item.path().as_str(), "d/e/shared.json");
    assert_eq!(item.name().local_name(), "cat");
}

#[test]
fn a_reference_is_split_at_the_first_at() {
    let document = utul::Document::parse(
        path("bar.json"),
        r#"[{"utul":"0.1"},{"type":"alias","name":"a","item":"cat@a/b@c.json"}]"#,
    )
    .expect("the document is valid");
    let item = match &document.items()[0] {
        utul::Item::Alias(alias) => &alias.item,
        _ => panic!("the item is an alias"),
    };

    assert_eq!(item.path().as_str(), "a/b@c.json");
    assert_eq!(item.name().local_name(), "cat");
}

#[test]
fn an_absolute_path_is_refused() {
    for text in [
        r#"[{"utul":"0.1"},{"type":"alias","name":"a","item":"cat@/common.json"}]"#,
    ] {
        let err = utul::Document::parse(path("bar.json"), text)
            .expect_err("the path is absolute");
        assert!(err.to_string().contains("relative"), "{err}");
    }
}

#[test]
fn a_path_may_not_step_out() {
    for written in ["./a.json", "../a.json", "a/../b.json"] {
        let text = format!(
            r#"[{{"utul":"0.1"}},{{"type":"alias","name":"a","item":"cat@{written}"}}]"#
        );
        utul::Document::parse(path("bar.json"), &text)
            .expect_err("the path steps out");
    }
}

#[test]
fn a_path_with_an_empty_part_is_refused() {
    for written in ["", "a//b.json", "a/"] {
        let text = format!(
            r#"[{{"utul":"0.1"}},{{"type":"alias","name":"a","item":"cat@{written}"}}]"#
        );
        utul::Document::parse(path("bar.json"), &text)
            .expect_err("the path has an empty part");
    }
}

#[test]
fn a_reference_is_written_back_as_it_was_read() {
    for text in [r#""cat""#, r#""cat@common.json""#, r#""cat@a/b@c.json""#] {
        let written = format!(
            r#"[{{"utul":"0.1"}},{{"type":"alias","name":"a","item":{text}}}]"#
        );
        let document = utul::Document::parse(path("bar.json"), &written).expect("the document is valid");

        assert_eq!(
            nojson::json(|f| f.value(&document)).to_string(),
            written
        );
    }
}

#[test]
fn a_path_is_a_path() {
    let path = utul::DocumentPath::new("a/b.json").expect("the path stays in place");

    assert_eq!(path.as_path(), std::path::Path::new("a/b.json"));
}

#[test]
fn a_path_is_joined_to_the_directory_of_the_document_that_writes_it() {
    let bar = utul::DocumentPath::new("d/e/bar.json").unwrap();
    let baz = utul::DocumentPath::new("baz.json").unwrap();
    assert_eq!(bar.join(&baz).as_str(), "d/e/baz.json");

    let foo = utul::DocumentPath::new("d/foo.json").unwrap();
    let e_bar = utul::DocumentPath::new("e/bar.json").unwrap();
    assert_eq!(foo.join(&e_bar).as_str(), "d/e/bar.json");
}

#[test]
fn a_path_in_a_document_at_the_root_is_joined_as_it_is() {
    let foo = utul::DocumentPath::new("foo.json").unwrap();
    let bar = utul::DocumentPath::new("bar.json").unwrap();
    assert_eq!(foo.join(&bar).as_str(), "bar.json");

    let deeper = utul::DocumentPath::new("e/baz.json").unwrap();
    assert_eq!(foo.join(&deeper).as_str(), "e/baz.json");
}

#[test]
fn a_path_is_read_relative_to_the_directory_of_the_document_that_writes_it() {
    let bar = utul::DocumentPath::new("d/e/bar.json").unwrap();
    let baz = utul::DocumentPath::new("d/e/baz.json").unwrap();
    assert_eq!(
        baz.relative_to(&bar)
            .expect("it is under the directory")
            .as_str(),
        "baz.json"
    );

    let foo = utul::DocumentPath::new("d/foo.json").unwrap();
    let deeper = utul::DocumentPath::new("d/e/baz.json").unwrap();
    assert_eq!(
        deeper
            .relative_to(&foo)
            .expect("it is under the directory")
            .as_str(),
        "e/baz.json"
    );
}

#[test]
fn a_path_under_the_same_directory_is_its_file_name() {
    let foo = utul::DocumentPath::new("foo.json").unwrap();
    let bar = utul::DocumentPath::new("bar.json").unwrap();
    assert_eq!(
        bar.relative_to(&foo)
            .expect("both are at the root")
            .as_str(),
        "bar.json"
    );
}

#[test]
fn a_path_outside_the_directory_has_no_relative_path() {
    let bar = utul::DocumentPath::new("d/e/bar.json").unwrap();
    let shared = utul::DocumentPath::new("shared.json").unwrap();
    assert_eq!(shared.relative_to(&bar), None);

    let deeper = utul::DocumentPath::new("d/e/baz.json").unwrap();
    let at_root = utul::DocumentPath::new("bar.json").unwrap();
    assert_eq!(
        deeper
            .relative_to(&at_root)
            .expect("the root names it as it is")
            .as_str(),
        "d/e/baz.json"
    );

    let sibling = utul::DocumentPath::new("d/e2/baz.json").unwrap();
    assert_eq!(sibling.relative_to(&bar), None);
}
