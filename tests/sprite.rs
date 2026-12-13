fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

#[test]
fn a_sprite_is_read_from_its_grid() {
    let json = parse(r#"{"name": "cat", "pixels": ["⬛⬜", "⬜⬛"]}"#);
    let sprite = utul::Sprite::try_from(json.value()).expect("the grid is valid");

    assert_eq!(sprite.name.as_str(), "cat");
    assert_eq!(
        sprite.pixels.size(),
        utul::Size {
            width: 2,
            height: 2
        }
    );
    assert_eq!(
        sprite.pixels.lines()[0].pixels(),
        [utul::SpritePixel::Ink, utul::SpritePixel::Blank]
    );
    assert!(sprite.classes.is_empty());
}

#[test]
fn a_cell_that_is_not_ink_or_blank_is_an_error() {
    let json = parse(r#"{"name": "cat", "pixels": ["⬛x"]}"#);
    let err = utul::Sprite::try_from(json.value()).expect_err("`x` is not a cell");

    assert!(err.to_string().contains('x'), "{err}");
}

#[test]
fn rows_of_different_lengths_are_an_error() {
    let json = parse(r#"{"name": "cat", "pixels": ["⬛⬜", "⬛"]}"#);
    let err = utul::Sprite::try_from(json.value()).expect_err("the rows differ in length");

    assert!(err.to_string().contains('1'), "{err}");
}

#[test]
fn an_empty_grid_is_allowed() {
    let json = parse(r#"{"name": "cat", "pixels": []}"#);
    let sprite = utul::Sprite::try_from(json.value()).expect("an empty grid is a sprite");

    assert_eq!(sprite.pixels.size(), utul::Size::EMPTY);
    assert_eq!(sprite.size(), utul::Size::EMPTY);
}

#[test]
fn the_size_of_a_sprite_is_the_size_of_its_grid() {
    let json = parse(r#"{"name": "cat", "pixels": ["⬛⬜⬛", "⬜⬛⬜"]}"#);
    let sprite = utul::Sprite::try_from(json.value()).expect("the grid is valid");

    assert_eq!(
        sprite.size(),
        utul::Size {
            width: 3,
            height: 2
        }
    );
}

#[test]
fn a_repeated_class_is_kept_once() {
    let json = parse(r#"{"name": "cat", "classes": ["body", "body", "tail"], "pixels": ["⬛"]}"#);
    let sprite = utul::Sprite::try_from(json.value()).expect("the classes are valid");

    let classes: Vec<&str> = sprite.classes.iter().map(utul::ClassName::as_str).collect();
    assert_eq!(classes, ["body", "tail"]);
}

#[test]
fn the_order_of_classes_carries_no_meaning() {
    let one = parse(r#"{"name": "cat", "classes": ["body", "tail"], "pixels": ["⬛"]}"#);
    let one = utul::Sprite::try_from(one.value()).expect("the classes are valid");
    let other = parse(r#"{"name": "cat", "classes": ["tail", "body"], "pixels": ["⬛"]}"#);
    let other = utul::Sprite::try_from(other.value()).expect("the classes are valid");

    assert_eq!(one, other);
}

#[test]
fn to_frame_paints_every_cell_with_its_colors() {
    let json = parse(r#"{"name": "cat", "pixels": ["⬛⬜", "⬜⬛"]}"#);
    let sprite = utul::Sprite::try_from(json.value()).expect("the grid is valid");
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
    let json = parse(r#"{"name": "cat", "pixels": []}"#);
    let sprite = utul::Sprite::try_from(json.value()).expect("the grid is valid");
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
    let text = r#"{"name":"cat","classes":["body"],"pixels":["⬛⬜","⬜⬛"]}"#;
    let json = parse(text);
    let sprite = utul::Sprite::try_from(json.value()).expect("the grid is valid");

    assert_eq!(nojson::json(|f| f.value(&sprite)).to_string(), text);
}
