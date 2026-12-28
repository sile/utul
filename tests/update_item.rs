//! Replacing one item of a parsed document and writing the document back.

const HEADER: &str = r#"{"utul":"0.1"}"#;

fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn parse(text: &str) -> utul::Document {
    utul::Document::parse(path("a.json"), text).expect("the document is valid")
}

fn write(document: &utul::Document) -> String {
    nojson::json(|f| f.value(document)).to_string()
}

fn sprite(name: &str, pixels: &[&str]) -> utul::Sprite {
    let lines = pixels
        .iter()
        .map(|row| {
            let cells = row
                .chars()
                .map(|c| match c {
                    '⬛' => utul::SpritePixel::Ink,
                    '⬜' => utul::SpritePixel::Blank,
                    _ => panic!("not a cell: {c}"),
                })
                .collect();
            utul::SpriteLine::new(cells)
        })
        .collect();
    utul::Sprite {
        name: utul::ItemName::new(path("a.json"), name).expect("the name is valid"),
        classes: Default::default(),
        pixels: utul::SpritePixels::new(lines).expect("the rows are the same length"),
    }
}

fn sprite_json(name: &str, pixels: &str) -> String {
    format!(r#"{{"type":"sprite","name":"{name}","pixels":["{pixels}"]}}"#)
}

#[test]
fn update_item_replaces_the_item_of_the_same_name() {
    let text = format!(
        "[{HEADER},{},{}]",
        sprite_json("cat", "⬛⬜"),
        sprite_json("dog", "⬜⬛")
    );
    let mut document = parse(&text);

    let updated = document.update_item(utul::Item::Sprite(sprite("cat", &["⬛⬛⬜"])));

    assert!(updated);
    let cat = document
        .get_item(&utul::ItemName::new(path("a.json"), "cat").unwrap())
        .unwrap();
    let utul::Item::Sprite(cat) = cat else {
        panic!("the item is a sprite")
    };
    assert_eq!(cat.pixels.lines().len(), 1);
    assert_eq!(cat.pixels.lines()[0].len(), 3);
}

#[test]
fn update_item_keeps_the_order_of_the_items() {
    let text = format!(
        "[{HEADER},{},{}]",
        sprite_json("cat", "⬛⬜"),
        sprite_json("dog", "⬜⬛")
    );
    let mut document = parse(&text);

    assert!(document.update_item(utul::Item::Sprite(sprite("cat", &["⬛"]))));

    let names: Vec<&str> = document
        .items()
        .iter()
        .map(|item| item.name().local_name())
        .collect();
    assert_eq!(names, ["cat", "dog"]);
}

#[test]
fn update_item_answers_false_for_a_name_the_document_does_not_hold() {
    let text = format!("[{HEADER},{}]", sprite_json("cat", "⬛⬜"));
    let mut document = parse(&text);

    let updated = document.update_item(utul::Item::Sprite(sprite("dog", &["⬛"])));

    assert!(!updated);
    assert_eq!(document.items().len(), 1);
    assert_eq!(document.items()[0].name().local_name(), "cat");
}

#[test]
fn an_item_replaced_by_update_item_is_written_back() {
    let text = format!(
        "[{HEADER},{},{}]",
        sprite_json("cat", "⬛⬜"),
        sprite_json("dog", "⬜⬛")
    );
    let mut document = parse(&text);

    assert!(document.update_item(utul::Item::Sprite(sprite("cat", &["⬛⬛⬜"]))));

    let written = write(&document);
    assert!(
        written.contains(r#""name":"cat","pixels":["⬛⬛⬜"]"#),
        "{written}"
    );
    assert!(
        written.contains(r#""name":"dog","pixels":["⬜⬛"]"#),
        "{written}"
    );
}
