//! A document that writes, reads and writes again: every item and every
//! operation in one document, written back and read back to the same.

const HEADER: &str = r#"{"utul":"0.1"}"#;

fn path(at: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(at).expect("the test path is relative")
}

/// Writes `document` in the compact form `nojson::json` gives.
fn write(document: &utul::Document) -> String {
    nojson::json(|f| f.value(document)).to_string()
}

/// A document holding every item type and every op, each once.
const EVERYTHING: &str = r##"[
  {"utul":"0.1"},
  {"type":"sprite","name":"body","classes":["body"],"pixels":["⬛⬜","⬜⬛"]},
  {"type":"sprite","name":"tail","pixels":["⬛"]},
  {"type":"composition","name":"cat","width":4,"height":4,
   "placements":[{"item":"body"},{"item":"tail","x":-1,"y":2}]},
  {"type":"effect","name":"cut","item":"cat",
   "ops":[{"op":"clip","x":1,"y":0,"width":2,"height":1}]},
  {"type":"alias","name":"kitty","item":"cat"},
  {"type":"tilemap","name":"field","tiles":[["tail","tail"],["tail","tail"]]},
  {"type":"timeline","name":"walk","frames":[
    {"item":"body","duration":2},
    {"item":"body","duration":1}]},
  {"type":"palette","name":"p","colors":[
    {"tint":"red","ink":"#cc3333"},
    {"class":"body","ink":"#ff8800","blank":"#ffffff00"},
    {"ink":"#000000"}]},
  {"type":"tint","name":"red","item":"kitty"},
  {"type":"rendering","name":"main","item":"walk","palettes":["p"],"timescale":12}
]"##;

#[test]
fn a_document_of_every_item_writes_reads_and_writes_again() {
    let first =
        write(&utul::Document::parse(path("a.json"), EVERYTHING).expect("the document is valid"));

    let reread = utul::Document::parse(path("a.json"), &first).expect("what was written reads");
    let second = write(&reread);

    assert_eq!(first, second, "writing again does not change the text");
}

#[test]
fn the_written_document_holds_every_item_and_operation() {
    let document =
        utul::Document::parse(path("a.json"), EVERYTHING).expect("the document is valid");
    let names: Vec<(utul::ItemKind, &str)> = document
        .items()
        .iter()
        .map(|item| (item.kind(), item.name().local_name()))
        .collect();

    assert_eq!(
        names,
        [
            (utul::ItemKind::Sprite, "body"),
            (utul::ItemKind::Sprite, "tail"),
            (utul::ItemKind::Composition, "cat"),
            (utul::ItemKind::Effect, "cut"),
            (utul::ItemKind::Alias, "kitty"),
            (utul::ItemKind::Tilemap, "field"),
            (utul::ItemKind::Timeline, "walk"),
            (utul::ItemKind::Palette, "p"),
            (utul::ItemKind::Tint, "red"),
            (utul::ItemKind::Rendering, "main"),
        ]
    );
}

#[test]
fn the_written_document_is_checked_as_a_library() {
    let document =
        utul::Document::parse(path("a.json"), EVERYTHING).expect("the document is valid");
    let mut library = utul::Library::new();

    library
        .add(document)
        .expect("every reference in the document is resolved");
}

#[test]
fn a_document_written_pretty_reads_back_as_the_same_document() {
    let document =
        utul::Document::parse(path("a.json"), EVERYTHING).expect("the document is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    let reread = utul::Document::parse(path("a.json"), &written)
        .expect("the pretty text is still a document");

    assert_eq!(reread, document);
}

#[test]
fn a_reference_named_with_an_at_is_written_and_read_back() {
    let text = format!(
        r#"[{HEADER},{{"type":"sprite","name":"dot","pixels":["⬛"]}},
           {{"type":"composition","name":"scene","width":1,"height":1,
             "placements":[{{"item":"dot@other.json"}}]}}]"#
    );
    let document = utul::Document::parse(path("a.json"), &text).expect("the document is valid");

    let written = write(&document);
    let reread = utul::Document::parse(path("a.json"), &written).expect("what was written reads");

    assert_eq!(write(&reread), written);
    let utul::Item::Composition(scene) = &reread.items()[1] else {
        panic!("the second item is a composition")
    };
    assert_eq!(
        scene.placements[0].item.name().local_name(),
        "dot@other.json"
    );
    assert_eq!(scene.placements[0].item.path().as_str(), "a.json");
}
