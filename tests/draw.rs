//! Draws whole documents through `Library::draw`, pixel by pixel: the worked
//! example of `tint` in `SPEC.md`, `clip`'s padding, nested compositions,
//! transparency, and drawing a picture of another document.

const HEADER: &str = r#"{"utul":"0.1"}"#;

fn path(at: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(at).expect("the test path is relative")
}

fn document(at: &str, items: &str) -> utul::Document {
    let text = format!("[{HEADER},{items}]");
    utul::Document::parse(path(at), &text).expect("the test document is valid")
}

fn library(documents: &[(&str, &str)]) -> utul::Library {
    let mut library = utul::Library::new();
    for (at, items) in documents {
        library
            .add(document(at, items))
            .expect("the document is checked");
    }
    library
}

fn name(at: &str, local_name: &str) -> utul::ItemName {
    utul::ItemName::new(path(at), local_name).expect("the test name has no `@`")
}

/// Draws the rendering called `main` of the document at `at` at `tick`.
fn draw(library: &utul::Library, at: &str, tick: u32) -> utul::Frame {
    let rendering = library
        .get_rendering(&name(at, "main"))
        .expect("the rendering is there");
    library
        .draw(rendering, utul::Ticks::new(tick))
        .expect("the tick is inside the picture's length")
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> utul::Rgba {
    utul::Rgba { r, g, b, a }
}

fn pixel(frame: &utul::Frame, x: u32, y: u32) -> utul::Rgba {
    let stride = frame.width as usize;
    frame.pixels[y as usize * stride + x as usize]
}

/// The pixels of `frame` as rows of hex colors, top to bottom.
fn rows(frame: &utul::Frame) -> Vec<Vec<String>> {
    (0..frame.height)
        .map(|y| {
            (0..frame.width)
                .map(|x| pixel(frame, x, y).to_string())
                .collect()
        })
        .collect()
}

#[test]
fn the_red_cat_of_the_spec_is_drawn_pixel_by_pixel() {
    // The worked example of `tint` in `SPEC.md`, unchanged. The cat is
    // tinted red, the tail is tinted dark inside that, and the palette paints
    // red first and dark after it, so the tail ends up dark.
    let library = library(&[(
        "a.json",
        r##"{"type": "sprite", "name": "tail", "pixels": ["⬛⬛", "⬛⬛"]},
            {"type": "sprite", "name": "body", "pixels": ["⬛⬛", "⬛⬛", "⬛⬛"]},
            {"type": "tint", "name": "dark", "item": "tail"},
            {"type": "composition", "name": "cat-shape", "width": 2, "height": 5,
             "placements": [
               {"item": "body"},
               {"item": "dark", "y": 3}
             ]},
            {"type": "tint", "name": "red", "item": "cat-shape"},
            {"type": "palette", "name": "p", "colors": [
              {"tint": "red", "ink": "#cc3333"},
              {"tint": "dark", "ink": "#882222"}
            ]},
            {"type": "rendering", "name": "main", "item": "red", "palettes": ["p"]}"##,
    )]);

    let frame = draw(&library, "a.json", 0);

    assert_eq!((frame.width, frame.height), (2, 5));
    assert_eq!(
        rows(&frame),
        vec![
            vec!["#cc3333", "#cc3333"],
            vec!["#cc3333", "#cc3333"],
            vec!["#cc3333", "#cc3333"],
            vec!["#882222", "#882222"],
            vec!["#882222", "#882222"],
        ]
    );
}

#[test]
fn a_clip_larger_than_its_picture_pads_with_transparent_pixels() {
    // A rectangle 3 by 2 at (-1, -1) over a 2 by 1 sprite: the part off the
    // picture is blank and stays transparent, even though a palette paints
    // blank cells (here `#0000ff`).
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"strip","pixels":["⬛⬜"]},
            {"type":"effect","name":"padded","item":"strip",
             "ops":[{"op":"clip","x":-1,"y":-1,"width":3,"height":2}]},
            {"type":"palette","name":"p","colors":[{"blank":"#0000ff"}]},
            {"type":"rendering","name":"main","item":"padded","palettes":["p"]}"##,
    )]);

    let frame = draw(&library, "a.json", 0);

    assert_eq!((frame.width, frame.height), (3, 2));
    assert_eq!(
        frame.pixels,
        vec![
            utul::Rgba::TRANSPARENT,
            utul::Rgba::TRANSPARENT,
            utul::Rgba::TRANSPARENT,
            utul::Rgba::TRANSPARENT,
            utul::Rgba::BLACK,
            rgba(0, 0, 0xff, 0xff),
        ]
    );
}

#[test]
fn a_clip_that_starts_past_its_picture_is_all_transparent() {
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"strip","pixels":["⬛⬛"]},
            {"type":"effect","name":"off","item":"strip",
             "ops":[{"op":"clip","x":5,"y":0,"width":2,"height":1}]},
            {"type":"rendering","name":"main","item":"off"}"##,
    )]);

    let frame = draw(&library, "a.json", 0);

    assert_eq!((frame.width, frame.height), (2, 1));
    assert_eq!(frame.pixels, vec![utul::Rgba::TRANSPARENT; 2]);
}

#[test]
fn a_nested_composition_is_clipped_by_its_own_size_before_the_outer_one() {
    // `inner` is 1 by 1 but its sprite is 3 wide and placed at -1, so only
    // the sprite's middle column lands on `inner`. `outer` places `inner`
    // at (1, 0) on a 3 by 1 canvas; the sprite's right column would reach
    // `outer`'s column 2 if `inner` were not clipped to its own size first.
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"strip","pixels":["⬛⬛⬛"]},
            {"type":"composition","name":"inner","width":1,"height":1,
             "placements":[{"item":"strip","x":-1}]},
            {"type":"composition","name":"outer","width":3,"height":1,
             "placements":[{"item":"inner","x":1}]},
            {"type":"rendering","name":"main","item":"outer"}"##,
    )]);

    let frame = draw(&library, "a.json", 0);

    assert_eq!(
        frame.pixels,
        vec![
            utul::Rgba::TRANSPARENT,
            utul::Rgba::BLACK,
            utul::Rgba::TRANSPARENT,
        ]
    );
}

#[test]
fn a_translucent_placement_lets_what_is_under_it_show_through() {
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"dot","classes":["dot"],"pixels":["⬛"]},
            {"type":"composition","name":"scene","width":1,"height":1,
             "placements":[{"item":"dot"},{"item":"dot"}]},
            {"type":"palette","name":"p","colors":[
              {"class":"dot","ink":"#ff000080"}
            ]},
            {"type":"rendering","name":"main","item":"scene","palettes":["p"]}"##,
    )]);

    let frame = draw(&library, "a.json", 0);

    // Half-opaque red over half-opaque red: the first pixel is the source
    // itself (the canvas starts transparent), the second is blended over it.
    // `out_a = 128 * 255 + 128 * 127 = 48896`; `(48896 + 127) / 255 = 192`,
    // which is `0xc0`. The red channel stays `0xff` because both layers
    // carry the same red.
    assert_eq!(
        pixel(&frame, 0, 0),
        utul::Rgba {
            r: 0xff,
            g: 0,
            b: 0,
            a: 0xc0
        }
    );
}

#[test]
fn a_class_and_a_tint_must_both_match_to_paint_a_sprite() {
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"plain","pixels":["⬛"]},
            {"type":"sprite","name":"marked","classes":["body"],"pixels":["⬛"]},
            {"type":"tint","name":"red","item":"marked"},
            {"type":"palette","name":"p","colors":[
              {"tint":"red","class":"body","ink":"#ff0000"}
            ]},
            {"type":"rendering","name":"main","item":"red","palettes":["p"]}"##,
    )]);

    let frame = draw(&library, "a.json", 0);

    assert_eq!(pixel(&frame, 0, 0), rgba(0xff, 0, 0, 0xff));
}

#[test]
fn a_class_rule_without_the_tint_does_not_paint_a_sprite_inside_a_tint() {
    // The sprite `marked` has class `body` and is inside `red`; a rule that
    // names `body` and a *different* tint does not paint it.
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"marked","classes":["body"],"pixels":["⬛"]},
            {"type":"tint","name":"red","item":"marked"},
            {"type":"tint","name":"blue","item":"marked"},
            {"type":"palette","name":"p","colors":[
              {"tint":"blue","class":"body","ink":"#0000ff"}
            ]},
            {"type":"rendering","name":"main","item":"red","palettes":["p"]}"##,
    )]);

    let frame = draw(&library, "a.json", 0);

    assert_eq!(pixel(&frame, 0, 0), utul::Rgba::BLACK);
}

#[test]
fn a_picture_of_another_document_is_drawn_where_it_is_named() {
    let library = library(&[
        (
            "pets.json",
            r##"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"palette","name":"warm","colors":[{"ink":"#cc3333"}]}"##,
        ),
        (
            "main.json",
            r##"{"type":"composition","name":"scene","width":1,"height":1,
                 "placements":[{"item":"cat@pets.json"}]},
                {"type":"rendering","name":"main","item":"scene","palettes":["warm@pets.json"]}"##,
        ),
    ]);

    let frame = draw(&library, "main.json", 0);

    assert_eq!(pixel(&frame, 0, 0), rgba(0xcc, 0x33, 0x33, 0xff));
}

#[test]
fn a_tint_of_another_document_marks_its_sprites() {
    let library = library(&[
        (
            "pets.json",
            r##"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"tint","name":"red","item":"cat"},
                {"type":"palette","name":"warm","colors":[{"tint":"red","ink":"#cc3333"}]}"##,
        ),
        (
            "main.json",
            r##"{"type":"rendering","name":"main","item":"red@pets.json",
                 "palettes":["warm@pets.json"]}"##,
        ),
    ]);

    let frame = draw(&library, "main.json", 0);

    assert_eq!(pixel(&frame, 0, 0), rgba(0xcc, 0x33, 0x33, 0xff));
}

#[test]
fn an_alias_is_drawn_as_the_picture_it_stands_for() {
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"cat","classes":["body"],"pixels":["⬛"]},
            {"type":"alias","name":"kitty","item":"cat"},
            {"type":"palette","name":"p","colors":[{"class":"body","ink":"#ff0000"}]},
            {"type":"rendering","name":"main","item":"kitty","palettes":["p"]}"##,
    )]);

    let frame = draw(&library, "a.json", 0);

    assert_eq!(pixel(&frame, 0, 0), rgba(0xff, 0, 0, 0xff));
}

#[test]
fn a_rendering_draws_the_same_pixels_every_time() {
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"dot","classes":["dot"],"pixels":["⬛⬜"]},
            {"type":"composition","name":"scene","width":2,"height":1,
             "placements":[{"item":"dot"},{"item":"dot","x":0}]},
            {"type":"palette","name":"p","colors":[{"class":"dot","ink":"#ff8800","blank":"#ffffff00"}]},
            {"type":"rendering","name":"main","item":"scene","palettes":["p"]}"##,
    )]);

    assert_eq!(draw(&library, "a.json", 0), draw(&library, "a.json", 0));
}
