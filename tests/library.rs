const HEADER: &str = r#"{"utul":"0.1"}"#;

fn with_header(items: &str) -> String {
    format!("[{HEADER},{items}]")
}

fn sprite(name: &str) -> String {
    format!(r#"{{"type":"sprite","name":"{name}","pixels":["⬛⬜"]}}"#)
}

fn document(items: &str) -> utul::Document {
    utul::Document::parse(&with_header(items)).expect("the document is valid")
}

#[test]
fn an_empty_library_holds_nothing() {
    let library = utul::Library::new();

    assert_eq!(library.get_item(&utul::ItemName::new("cat")), None);
}

#[test]
fn a_document_is_added_to_the_library() {
    let mut library = utul::Library::new();
    library
        .add(document(&sprite("cat")))
        .expect("the document refers to nothing");

    assert!(library.get_item(&utul::ItemName::new("cat")).is_some());
}

#[test]
fn a_document_that_names_a_name_no_document_has_is_refused() {
    let mut library = utul::Library::new();
    let err = library
        .add(document(r#"{"type":"alias","name":"cat2","item":"cat"}"#))
        .expect_err("`cat` is nowhere");

    let utul::DocumentError::UnresolvedReference { item, reference } = &err else {
        panic!("`cat` is nowhere: {err}")
    };
    assert_eq!(item.local_name(), "cat2");
    assert_eq!(reference.name().local_name(), "cat");
    assert!(library.get_item(&utul::ItemName::new("cat2")).is_none());
}

#[test]
fn a_document_that_names_a_palette_as_a_picture_is_refused() {
    let mut library = utul::Library::new();
    let err = library
        .add(document(
            r#"{"type":"palette","name":"warm","colors":[]},
                {"type":"composition","name":"scene","width":1,"height":1,"placements":[{"item":"warm"}]}"#,
        ))
        .expect_err("a palette is not a picture");

    let utul::DocumentError::WrongReferentKind { item, .. } = &err else {
        panic!("a palette is placed: {err}")
    };
    assert_eq!(item.local_name(), "scene");
}

#[test]
fn a_document_that_holds_itself_is_refused() {
    let mut library = utul::Library::new();
    let err = library
        .add(document(
            r#"{"type":"composition","name":"scene","width":1,"height":1,"placements":[{"item":"scene"}]}"#,
        ))
        .expect_err("`scene` places itself");

    let utul::DocumentError::ReferenceCycle { item, .. } = &err else {
        panic!("`scene` places itself: {err}")
    };
    assert_eq!(item.local_name(), "scene");
}
