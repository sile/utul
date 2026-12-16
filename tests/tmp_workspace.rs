use utul::tmp::{Document, DocumentPath, Workspace};

fn path(text: &str) -> DocumentPath {
    DocumentPath::new(text).expect("the test path is valid")
}

fn parse(path_text: &str, items: &str) -> Document {
    let text = format!("[{{\"utul\": \"{}\"}}{items}]", utul::FORMAT_VERSION);
    Document::parse(path(path_text), &text).expect("the test document is read")
}

const SPRITE: &str = r#",{"type":"sprite","name":"cat","pixels":["\u2b1b"]}"#;

#[test]
fn a_document_is_added_at_the_path_it_holds() {
    let mut workspace = Workspace::new();

    workspace
        .add(parse("cat.json", SPRITE))
        .expect("the document is checked and added");

    assert!(workspace.get(&path("cat.json")).is_some());
}

#[test]
fn a_path_already_held_is_refused() {
    let mut workspace = Workspace::new();
    workspace.add(parse("cat.json", SPRITE)).expect("added");

    let err = workspace
        .add(parse("cat.json", SPRITE))
        .expect_err("the path is already held");

    assert!(err.to_string().contains("cat.json"), "{err}");
}

#[test]
fn a_document_that_names_a_missing_document_is_refused_and_not_added() {
    let mut workspace = Workspace::new();
    let text = r#",{"type":"composition","name":"scene","width":1,"height":1,"placements":[{"item":"cat@other.json"}]}"#;

    let err = workspace
        .add(parse("scene.json", text))
        .expect_err("other.json is not held");

    assert!(err.to_string().contains("other.json"), "{err}");
    assert!(workspace.get(&path("scene.json")).is_none());
}

#[test]
fn a_document_is_checked_against_the_documents_it_names() {
    let mut workspace = Workspace::new();
    workspace.add(parse("other.json", SPRITE)).expect("added");
    let text = r#",{"type":"composition","name":"scene","width":1,"height":1,"placements":[{"item":"cat@other.json"}]}"#;

    workspace
        .add(parse("scene.json", text))
        .expect("other.json holds the cat");

    assert!(workspace.get(&path("scene.json")).is_some());
}

#[test]
fn update_replaces_the_document_at_the_path_it_holds() {
    let mut workspace = Workspace::new();
    workspace.add(parse("cat.json", SPRITE)).expect("added");
    let text = r#",{"type":"sprite","name":"dog","pixels":["\u2b1c"]}"#;

    workspace
        .update(parse("cat.json", text))
        .expect("the document is replaced");

    let document = workspace.get(&path("cat.json")).expect("held");
    assert_eq!(document.items().len(), 1);
    assert_eq!(document.items()[0].name().local_name(), "dog");
}

#[test]
fn update_refuses_a_path_the_workspace_holds_no_document_at() {
    let mut workspace = Workspace::new();

    let err = workspace
        .update(parse("cat.json", SPRITE))
        .expect_err("nothing is held at cat.json");

    assert!(err.to_string().contains("cat.json"), "{err}");
}

#[test]
fn update_refuses_a_document_that_breaks_a_document_that_reaches_it() {
    let mut workspace = Workspace::new();
    workspace.add(parse("other.json", SPRITE)).expect("added");
    let scene = r#",{"type":"composition","name":"scene","width":1,"height":1,"placements":[{"item":"cat@other.json"}]}"#;
    workspace
        .add(parse("scene.json", scene))
        .expect("added");

    let renamed = r#",{"type":"sprite","name":"dog","pixels":["\u2b1b"]}"#;
    let err = workspace
        .update(parse("other.json", renamed))
        .expect_err("scene.json still names cat");

    assert!(err.to_string().contains("cat"), "{err}");
    let document = workspace.get(&path("other.json")).expect("held");
    assert_eq!(document.items()[0].name().local_name(), "cat");
}
