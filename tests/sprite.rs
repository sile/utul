fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn parse(text: &str) -> utul::Document {
    let text = format!("[{{\"utul\":\"0.1\"}},{text}]");
    utul::Document::parse(path("a.json"), &text).expect("the test document is valid JSON")
}

fn sprite(text: &str) -> utul::Sprite {
    let document = parse(&format!(r#"{{"type":"sprite",{text}}}"#));
    let utul::Item::Sprite(sprite) = document.items()[0].clone() else {
        panic!("the item is a sprite")
    };
    sprite
}

#[test]
fn a_sprite_is_read_from_its_grid() {
    let sprite = sprite(r#""name": "cat", "pixels": ["⬛⬜", "⬜⬛"]"#);

    assert_eq!(sprite.name.local_name(), "cat");
    assert_eq!(sprite.pixels.size(), utul::Size::new(2, 2));
    assert_eq!(
        sprite.pixels.lines()[0].pixels(),
        [utul::SpritePixel::Ink, utul::SpritePixel::Blank]
    );
    assert!(sprite.classes.is_empty());
}

#[test]
fn a_cell_that_is_not_ink_or_blank_is_an_error() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"sprite\",\"name\": \"cat\", \"pixels\": [\"⬛x\"]}}]"
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("`x` is not a cell");

    assert!(err.to_string().contains('x'), "{err}");
}

#[test]
fn rows_of_different_lengths_are_an_error() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"sprite\",\"name\": \"cat\", \"pixels\": [\"⬛⬜\", \"⬛\"]}}]"
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("the rows differ in length");

    assert!(err.to_string().contains('1'), "{err}");
}

#[test]
fn an_empty_grid_is_allowed() {
    let sprite = sprite(r#""name": "cat", "pixels": []"#);

    assert_eq!(sprite.pixels.size(), utul::Size::EMPTY);
    assert_eq!(sprite.size(), utul::Size::EMPTY);
}

#[test]
fn the_size_of_a_sprite_is_the_size_of_its_grid() {
    let sprite = sprite(r#""name": "cat", "pixels": ["⬛⬜⬛", "⬜⬛⬜"]"#);

    assert_eq!(sprite.size(), utul::Size::new(3, 2));
}

#[test]
fn a_row_longer_than_the_limit_is_an_error() {
    let max = utul::Size::MAX;
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"sprite\",\"name\": \"cat\", \"pixels\": [\"{}\"]}}]",
        "⬛".repeat(max as usize + 1)
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("the row is over the limit");

    assert!(err.to_string().contains(&max.to_string()), "{err}");
}

#[test]
fn more_rows_than_the_limit_is_an_error() {
    let max = utul::Size::MAX;
    let rows = vec!["\"⬛\""; max as usize + 1].join(",");
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"sprite\",\"name\": \"cat\", \"pixels\": [{rows}]}}]"
    );
    let err = utul::Document::parse(path("a.json"), &text).expect_err("too many rows");

    assert!(err.to_string().contains(&max.to_string()), "{err}");
}

#[test]
fn a_sprite_of_the_limit_is_read() {
    let max = utul::Size::MAX;
    let rows = vec!["\"⬛\""; max as usize].join(",");
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"sprite\",\"name\": \"cat\", \"pixels\": [{rows}]}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect("1024 rows is allowed");
}

#[test]
fn a_repeated_class_is_kept_once() {
    let sprite = sprite(r#""name": "cat", "classes": ["body", "body", "tail"], "pixels": ["⬛"]"#);

    let classes: Vec<&str> = sprite.classes.iter().map(utul::ClassName::as_str).collect();
    assert_eq!(classes, ["body", "tail"]);
}

#[test]
fn the_order_of_classes_carries_no_meaning() {
    let one = sprite(r#""name": "cat", "classes": ["body", "tail"], "pixels": ["⬛"]"#);
    let other = sprite(r#""name": "cat", "classes": ["tail", "body"], "pixels": ["⬛"]"#);

    assert_eq!(one, other);
}

#[test]
fn to_frame_paints_every_cell_with_its_colors() {
    let sprite = sprite(r#""name": "cat", "pixels": ["⬛⬜", "⬜⬛"]"#);
    let ink = utul::Rgba {
        r: 255,
        g: 0,
        b: 0,
        a: 255,
    };
    let blank = utul::Rgba {
        r: 0,
        g: 0,
        b: 255,
        a: 255,
    };

    let frame = sprite.to_frame(utul::Colors { ink, blank });

    assert_eq!(frame.width, 2);
    assert_eq!(frame.height, 2);
    assert_eq!(frame.pixels, [ink, blank, blank, ink]);
}

#[test]
fn a_sprite_with_no_cells_gives_an_empty_frame() {
    let sprite = sprite(r#""name": "cat", "pixels": []"#);
    let clear = utul::Rgba {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    };

    let frame = sprite.to_frame(utul::Colors {
        ink: clear,
        blank: clear,
    });

    assert_eq!(frame.width, 0);
    assert_eq!(frame.height, 0);
    assert!(frame.pixels.is_empty());
}

#[test]
fn the_default_colors_are_black_ink_and_a_clear_blank() {
    let colors = utul::Colors::default();

    assert_eq!(
        colors.ink,
        utul::Rgba {
            r: 0,
            g: 0,
            b: 0,
            a: 255
        }
    );
    assert_eq!(
        colors.blank,
        utul::Rgba {
            r: 0,
            g: 0,
            b: 0,
            a: 0
        }
    );
}

#[test]
fn a_sprite_is_written_back_as_it_was_read() {
    let text = r#"[{"utul":"0.1"},{"type":"sprite","name":"cat","classes":["body"],"pixels":["⬛⬜","⬜⬛"]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the grid is valid");

    assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
}

#[test]
fn a_sprite_writes_its_classes_on_one_line_and_its_rows_on_their_own() {
    let text = r#"[{"utul":"0.1"},{"type":"sprite","name":"cat","classes":["body","tail"],"pixels":["⬛⬜","⬜⬛"]}]"#;
    let document = utul::Document::parse(path("a.json"), text).expect("the grid is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    assert_eq!(
        written,
        "[\n  {\n    \"utul\": \"0.1\"\n  },\n  {\n    \"type\": \"sprite\",\n    \"name\": \"cat\",\n    \"classes\": [\"body\", \"tail\"],\n    \"pixels\": [\n      \"⬛⬜\",\n      \"⬜⬛\"\n    ]\n  }\n]"
    );
    let reread = utul::Document::parse(path("a.json"), &written).expect("the item is still valid");
    assert_eq!(reread, document);
}
