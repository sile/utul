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

fn path(path: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(path).expect("the path is relative")
}

fn item_name(name: &str) -> utul::ItemName {
    utul::ItemName::new(name).expect("the name has no `@`")
}

fn item(text: &str) -> utul::Item {
    let text = format!("[{HEADER},{text}]");
    let document = utul::Document::parse(&text).expect("the item is valid");
    document.items()[0].clone()
}

#[test]
fn an_empty_workspace_holds_nothing() {
    let workspace = utul::Workspace::new();

    assert!(workspace.get(&path("pets.json")).is_none());
}

#[test]
fn a_document_is_added_at_a_path_and_read_back() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");

    let document = workspace.get(&path("pets.json")).expect("it was added");
    assert_eq!(document.items().len(), 1);
    assert!(workspace.get(&path("wild.json")).is_none());
}

#[test]
fn a_document_is_added_after_the_documents_it_names() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(
            path("main.json"),
            document(r#"{"type":"alias","name":"cat","item":"cat@pets.json"}"#),
        )
        .expect_err("`pets.json` is not there yet");

    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("`pets.json` refers to nothing");
    workspace
        .add(
            path("main.json"),
            document(r#"{"type":"alias","name":"cat","item":"cat@pets.json"}"#),
        )
        .expect("`pets.json` is there now");
    assert!(workspace.get(&path("main.json")).is_some());
}

#[test]
fn a_document_that_is_refused_leaves_the_workspace_as_it_was() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(
            path("main.json"),
            document(r#"{"type":"alias","name":"cat","item":"cat@pets.json"}"#),
        )
        .expect_err("`pets.json` is not there yet");

    assert!(workspace.get(&path("main.json")).is_none());
}

#[test]
fn a_refused_add_names_every_missing_path_at_once() {
    let mut workspace = utul::Workspace::new();
    let err = workspace
        .add(
            path("main.json"),
            document(
                r#"{"type":"tint","name":"red","item":"cat@pets.json"},
                {"type":"tint","name":"blue","item":"dog@wild.json"}"#,
            ),
        )
        .expect_err("neither document is there yet");

    let utul::DocumentError::Missing { paths } = &err else {
        panic!("the documents are missing: {err}")
    };
    let paths: Vec<&str> = paths.iter().map(|path| path.as_str()).collect();
    assert_eq!(paths, ["pets.json", "wild.json"]);
}

#[test]
fn a_path_holds_one_document() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");

    let err = workspace
        .add(path("pets.json"), document(&sprite("dog")))
        .expect_err("`pets.json` is taken");

    let utul::DocumentError::DuplicatePath { path: taken } = &err else {
        panic!("the path is taken: {err}")
    };
    assert_eq!(taken.as_str(), "pets.json");
    let utul::Item::Sprite(sprite) = &workspace.get(&path("pets.json")).unwrap().items()[0] else {
        panic!("the item is a sprite")
    };
    assert_eq!(sprite.name.as_str(), "cat");
}

#[test]
fn everything_a_document_names_is_missing_from_an_empty_workspace() {
    let workspace = utul::Workspace::new();
    let document = document(
        r#"{"type":"tint","name":"red","item":"cat@pets.json"},
        {"type":"tint","name":"blue","item":"dog@wild.json"}"#,
    );

    let paths: Vec<&str> = document
        .missing_external_paths(&workspace)
        .map(|path| path.as_str())
        .collect();
    assert_eq!(paths, ["pets.json", "wild.json"]);
}

#[test]
fn a_document_the_workspace_holds_is_not_missing() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");
    let document = document(
        r#"{"type":"tint","name":"red","item":"cat@pets.json"},
        {"type":"tint","name":"blue","item":"dog@wild.json"}"#,
    );

    let paths: Vec<&str> = document
        .missing_external_paths(&workspace)
        .map(|path| path.as_str())
        .collect();
    assert_eq!(paths, ["wild.json"]);
}

#[test]
fn a_document_with_everything_it_names_is_missing_nothing() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");
    let document = document(r#"{"type":"alias","name":"cat","item":"cat@pets.json"}"#);

    assert_eq!(document.missing_external_paths(&workspace).count(), 0);
}

#[test]
fn a_document_that_names_a_name_no_document_has_is_refused() {
    let mut workspace = utul::Workspace::new();
    let err = workspace
        .add(
            path("pets.json"),
            document(r#"{"type":"alias","name":"cat2","item":"cat"}"#),
        )
        .expect_err("`cat` is nowhere");

    let utul::DocumentError::UnresolvedReference { item, reference } = &err else {
        panic!("`cat` is nowhere: {err}")
    };
    assert_eq!(item.as_str(), "cat2");
    assert_eq!(reference.as_str(), "cat");
    assert!(workspace.get(&path("pets.json")).is_none());
}

#[test]
fn a_document_that_names_a_palette_as_a_picture_is_refused() {
    let mut workspace = utul::Workspace::new();
    let err = workspace
        .add(
            path("pets.json"),
            document(
                r#"{"type":"palette","name":"warm","colors":[]},
                {"type":"composition","name":"scene","width":1,"height":1,"placements":[{"item":"warm"}]}"#,
            ),
        )
        .expect_err("a palette is not a picture");

    let utul::DocumentError::WrongReferentKind { item, .. } = &err else {
        panic!("a palette is placed: {err}")
    };
    assert_eq!(item.as_str(), "scene");
}

#[test]
fn a_document_that_holds_itself_is_refused() {
    let mut workspace = utul::Workspace::new();
    let err = workspace
        .add(
            path("pets.json"),
            document(
                r#"{"type":"composition","name":"scene","width":1,"height":1,"placements":[{"item":"scene"}]}"#,
            ),
        )
        .expect_err("`scene` places itself");

    let utul::DocumentError::ReferenceCycle { item, .. } = &err else {
        panic!("`scene` places itself: {err}")
    };
    assert_eq!(item.as_str(), "scene");
}

#[test]
fn a_document_is_replaced_at_the_path_it_was_added_at() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");
    workspace
        .update(path("pets.json"), document(&sprite("dog")))
        .expect("`pets.json` is in the workspace");

    let document = workspace.get(&path("pets.json")).expect("it is there");
    let utul::Item::Sprite(sprite) = &document.items()[0] else {
        panic!("the item is a sprite")
    };
    assert_eq!(sprite.name.as_str(), "dog");
}

#[test]
fn a_path_the_workspace_does_not_hold_is_not_replaced() {
    let mut workspace = utul::Workspace::new();
    let err = workspace
        .update(path("pets.json"), document(&sprite("cat")))
        .expect_err("`pets.json` is not there");

    let utul::DocumentError::NotFound { path: missing } = &err else {
        panic!("`pets.json` is not there: {err}")
    };
    assert_eq!(missing.as_str(), "pets.json");
    assert!(workspace.get(&path("pets.json")).is_none());
}

#[test]
fn a_replacement_that_names_nothing_is_refused_and_the_old_document_stays() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");

    let err = workspace
        .update(
            path("pets.json"),
            document(r#"{"type":"alias","name":"cat2","item":"cat"}"#),
        )
        .expect_err("`cat` is nowhere any more");

    let utul::DocumentError::UnresolvedReference { item, .. } = &err else {
        panic!("`cat` is nowhere any more: {err}")
    };
    assert_eq!(item.as_str(), "cat2");
    let document = workspace
        .get(&path("pets.json"))
        .expect("the old one is there");
    let utul::Item::Sprite(sprite) = &document.items()[0] else {
        panic!("the old item is a sprite")
    };
    assert_eq!(sprite.name.as_str(), "cat");
}

#[test]
fn a_document_that_reaches_the_replaced_one_is_checked_again() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");
    workspace
        .add(
            path("scene.json"),
            document(r#"{"type":"alias","name":"mycat","item":"cat@pets.json"}"#),
        )
        .expect("`pets.json` is there");

    let err = workspace
        .update(path("pets.json"), document(&sprite("dog")))
        .expect_err("`scene.json` still names `cat`");

    let utul::DocumentError::UnresolvedReference { item, reference } = &err else {
        panic!("`scene.json` still names `cat`: {err}")
    };
    assert_eq!(item.as_str(), "mycat");
    assert_eq!(reference.as_str(), "cat@pets.json");
    let document = workspace
        .get(&path("pets.json"))
        .expect("the old one is there");
    let utul::Item::Sprite(sprite) = &document.items()[0] else {
        panic!("the old item is a sprite")
    };
    assert_eq!(sprite.name.as_str(), "cat");
}

#[test]
fn a_replacement_no_document_reaches_is_taken() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");
    workspace
        .add(
            path("wild.json"),
            document(r#"{"type":"alias","name":"wolf","item":"cat@pets.json"}"#),
        )
        .expect("`pets.json` is there");

    workspace
        .update(
            path("wild.json"),
            document(r#"{"type":"alias","name":"wolf","item":"cat@pets.json"}"#),
        )
        .expect("nothing new is named");
    assert!(workspace.get(&path("wild.json")).is_some());
}

#[test]
fn an_item_is_added_to_the_document_at_the_path() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");

    workspace
        .add_item(&path("pets.json"), item(&sprite("dog")))
        .expect("nothing names `dog`");

    let document = workspace.get(&path("pets.json")).expect("it is there");
    assert_eq!(document.items().len(), 2);
    assert!(document.item(&item_name("dog")).is_some());
}

#[test]
fn an_item_in_a_document_the_workspace_does_not_hold_is_not_added() {
    let mut workspace = utul::Workspace::new();

    let err = workspace
        .add_item(&path("pets.json"), item(&sprite("cat")))
        .expect_err("`pets.json` is not there");

    let utul::DocumentError::NotFound { path: missing } = &err else {
        panic!("`pets.json` is not there: {err}")
    };
    assert_eq!(missing.as_str(), "pets.json");
}

#[test]
fn a_name_the_document_already_has_is_not_added_again() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");

    let err = workspace
        .add_item(&path("pets.json"), item(&sprite("cat")))
        .expect_err("`cat` is there");

    let utul::DocumentError::DuplicateName { name } = &err else {
        panic!("`cat` is there: {err}")
    };
    assert_eq!(name.as_str(), "cat");
    assert_eq!(workspace.get(&path("pets.json")).unwrap().items().len(), 1);
}

#[test]
fn an_item_that_names_nothing_is_not_added() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");

    let err = workspace
        .add_item(
            &path("pets.json"),
            item(r#"{"type":"alias","name":"cat2","item":"dog"}"#),
        )
        .expect_err("`dog` is nowhere");

    let utul::DocumentError::UnresolvedReference { item, .. } = &err else {
        panic!("`dog` is nowhere: {err}")
    };
    assert_eq!(item.as_str(), "cat2");
    let document = workspace.get(&path("pets.json")).unwrap();
    assert!(document.item(&item_name("cat2")).is_none());
}

#[test]
fn an_item_is_written_in_place_of_the_one_of_the_same_name() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(
            path("pets.json"),
            document(&format!(r#"{},{}"#, sprite("cat"), sprite("dog"))),
        )
        .expect("the document refers to nothing");

    workspace
        .update_item(&path("pets.json"), item(&sprite("cat")))
        .expect("`cat` is there");

    let document = workspace.get(&path("pets.json")).expect("it is there");
    assert_eq!(document.items().len(), 2);
    assert!(document.item(&item_name("dog")).is_some());
}

#[test]
fn a_name_the_document_has_no_item_under_is_not_written_in_place_of_anything() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");

    let err = workspace
        .update_item(&path("pets.json"), item(&sprite("dog")))
        .expect_err("`dog` is nowhere");

    let utul::DocumentError::ItemNotFound { name } = &err else {
        panic!("`dog` is nowhere: {err}")
    };
    assert_eq!(name.as_str(), "dog");
    assert_eq!(workspace.get(&path("pets.json")).unwrap().items().len(), 1);
}

#[test]
fn an_update_item_that_names_nothing_leaves_the_old_item() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");

    let err = workspace
        .update_item(
            &path("pets.json"),
            item(r#"{"type":"alias","name":"cat","item":"dog"}"#),
        )
        .expect_err("`dog` is nowhere");

    let utul::DocumentError::UnresolvedReference { .. } = &err else {
        panic!("`dog` is nowhere: {err}")
    };
    let document = workspace
        .get(&path("pets.json"))
        .expect("the old one is there");
    let utul::Item::Sprite(sprite) = &document.items()[0] else {
        panic!("the old item is a sprite")
    };
    assert_eq!(sprite.name.as_str(), "cat");
}

#[test]
fn an_item_is_taken_out_of_the_document_that_holds_it() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(
            path("pets.json"),
            document(&format!(r#"{},{}"#, sprite("cat"), sprite("dog"))),
        )
        .expect("the document refers to nothing");

    workspace
        .remove_item(&path("pets.json"), &item_name("dog"))
        .expect("nothing names `dog`");

    let document = workspace.get(&path("pets.json")).expect("it is there");
    assert_eq!(document.items().len(), 1);
    assert!(document.item(&item_name("dog")).is_none());
    assert!(document.item(&item_name("cat")).is_some());
}

#[test]
fn an_item_in_a_document_the_workspace_does_not_hold_is_not_taken_out() {
    let mut workspace = utul::Workspace::new();

    let err = workspace
        .remove_item(&path("pets.json"), &item_name("cat"))
        .expect_err("`pets.json` is not there");

    let utul::DocumentError::NotFound { path: missing } = &err else {
        panic!("`pets.json` is not there: {err}")
    };
    assert_eq!(missing.as_str(), "pets.json");
}

#[test]
fn a_name_the_document_has_no_item_under_is_not_taken_out() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");

    let err = workspace
        .remove_item(&path("pets.json"), &item_name("dog"))
        .expect_err("`dog` is nowhere");

    let utul::DocumentError::ItemNotFound { name } = &err else {
        panic!("`dog` is nowhere: {err}")
    };
    assert_eq!(name.as_str(), "dog");
    assert_eq!(workspace.get(&path("pets.json")).unwrap().items().len(), 1);
}

#[test]
fn an_item_another_item_of_the_document_names_is_not_taken_out() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(
            path("pets.json"),
            document(&format!(
                r#"{},
                {{"type":"alias","name":"cat2","item":"cat"}}"#,
                sprite("cat")
            )),
        )
        .expect("the document refers to nothing");

    let err = workspace
        .remove_item(&path("pets.json"), &item_name("cat"))
        .expect_err("`cat2` still names `cat`");

    let utul::DocumentError::ItemReferenced {
        name,
        item,
        reference,
    } = &err
    else {
        panic!("`cat2` still names `cat`: {err}")
    };
    assert_eq!(name.as_str(), "cat");
    assert_eq!(item.as_str(), "cat2");
    assert_eq!(reference.as_str(), "cat");
    assert!(
        workspace
            .get(&path("pets.json"))
            .unwrap()
            .item(&item_name("cat"))
            .is_some()
    );
}

#[test]
fn an_item_another_document_names_is_not_taken_out() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(path("pets.json"), document(&sprite("cat")))
        .expect("the document refers to nothing");
    workspace
        .add(
            path("scene.json"),
            document(r#"{"type":"alias","name":"mycat","item":"cat@pets.json"}"#),
        )
        .expect("`pets.json` is there");

    let err = workspace
        .remove_item(&path("pets.json"), &item_name("cat"))
        .expect_err("`scene.json` names `cat`");

    let utul::DocumentError::ItemReferenced {
        item, reference, ..
    } = &err
    else {
        panic!("`scene.json` names `cat`: {err}")
    };
    assert_eq!(item.as_str(), "mycat");
    assert_eq!(reference.as_str(), "cat@pets.json");
    assert!(
        workspace
            .get(&path("pets.json"))
            .unwrap()
            .item(&item_name("cat"))
            .is_some()
    );
    assert!(workspace.get(&path("scene.json")).is_some());
}

#[test]
fn an_item_taken_out_leaves_the_other_items_as_they_were() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(
            path("pets.json"),
            document(&format!(
                r#"{},
                {{"type":"alias","name":"cat2","item":"cat"}},
                {}"#,
                sprite("cat"),
                sprite("dog")
            )),
        )
        .expect("the document refers to nothing");

    workspace
        .remove_item(&path("pets.json"), &item_name("dog"))
        .expect("nothing names `dog`");

    let document = workspace.get(&path("pets.json")).expect("it is there");
    assert_eq!(document.items().len(), 2);
    assert!(document.item(&item_name("cat2")).is_some());
}

#[test]
fn a_name_in_this_document_is_never_missing() {
    let workspace = utul::Workspace::new();
    let document = document(&format!(
        r#"{},
        {{"type":"alias","name":"cat2","item":"cat"}}"#,
        sprite("cat")
    ));

    assert_eq!(document.missing_external_paths(&workspace).count(), 0);
}
