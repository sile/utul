//! Draws whole documents through `Library::draw`, pixel by pixel: the worked
//! example of `tint` in `SPEC.md`, `clip`'s padding, nested compositions,
//! transparency, and drawing a picture of another document.
//!
//! The properties at the end hold for any document, not just the ones
//! written out above: a `clip` always has the rectangle's size, a picture
//! always draws a frame of its size at every tick inside its length, a tick
//! folds round the length, a placement leaves what is under it alone where it
//! is transparent, and writing a document reads back as the same document.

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
        .resolve_item(&name(at, "main"))
        .and_then(|item| item.as_rendering())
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

// Properties.
//
// Every case is built as a document and drawn through `Library::draw`, so
// what is checked is the public API a caller uses, not parts of it.

/// How many cases each property runs.
const CASES: usize = 256;

/// The seed comes from `UTUL_SEED` when set, and from the clock otherwise.
/// A failure prints the seed to rerun with.
fn runner() -> noprop::Runner {
    let seed = noprop::seed_from_env_or_time("UTUL_SEED").expect("a seed is there");
    noprop::Runner::new(seed)
}

/// How many cells across and down a picture a property makes.
///
/// 0 is a picture that draws nothing, which the language allows; the
/// boundaries 0, 1 and 2 come up more often than the rest, so that a
/// picture of one cell and one that is cut are not rare.
fn sample_side(ctx: &mut noprop::TestCaseContext) -> u32 {
    noprop::sample_with_boundaries(ctx, &[0, 1, 2], noprop::Ratio::one_nth(8), |ctx| {
        noprop::sample_usize_in(ctx, 3..=5) as u32
    })
}

/// The side of a `clip`'s rectangle: at most 4, like the pictures in these
/// properties, so that the rectangle can be as large as the picture or
/// smaller than it.
fn sample_clip_side(ctx: &mut noprop::TestCaseContext) -> u32 {
    noprop::sample_with_boundaries(ctx, &[0, 1, 2], noprop::Ratio::one_nth(8), |ctx| {
        noprop::sample_usize_in(ctx, 3..=4) as u32
    })
}

/// Where a placement sits on its canvas, or where a `clip`'s rectangle
/// begins on its picture.
///
/// The boundaries are the offsets a rectangle of a picture of up to 2 cells
/// can be cut at; the rest of the range lets a rectangle land wholly off the
/// picture now and then.
fn sample_offset(ctx: &mut noprop::TestCaseContext) -> i32 {
    noprop::sample_with_boundaries(ctx, &[-2, -1, 0, 1, 2], noprop::Ratio::one_nth(6), |ctx| {
        noprop::sample_i32_in(ctx, -4..=4)
    })
}

/// A tick inside the length of a picture that lasts `length` ticks.
///
/// The first and the last tick of the picture are the boundaries.
fn sample_tick(ctx: &mut noprop::TestCaseContext, length: u32) -> u32 {
    noprop::sample_with_boundaries(ctx, &[0, length - 1], noprop::Ratio::one_nth(4), |ctx| {
        noprop::sample_usize_in(ctx, 0..length as usize) as u32
    })
}

/// A `sprite` of `width` by `height` cells, alternating ink and blank.
fn sprite_json(name: &str, width: u32, height: u32) -> String {
    let line: String = (0..width)
        .map(|x| if x.is_multiple_of(2) { '⬛' } else { '⬜' })
        .collect();
    let lines = (0..height)
        .map(|_| format!("\"{line}\""))
        .collect::<Vec<_>>()
        .join(",");
    format!(r#"{{"type":"sprite","name":"{name}","pixels":[{lines}]}}"#)
}

/// A document with `main` drawing only `items` (written without the header),
/// drawn at `tick`.
fn draw_items(items: &str, tick: u32) -> utul::Frame {
    let library = library(&[("a.json", items)]);
    draw(&library, "a.json", tick)
}

/// A palette rule: which sprite it matches and what it paints.
///
/// The kinds are the ways a rule can pick the sprites it matches: not at
/// all, by the class the sprite carries, or by the tint it sits in; a rule
/// may also name both.
#[derive(Clone, Copy)]
enum Rule {
    /// Matches every sprite.
    Any,
    /// Names a tint and a class.
    Both,
    /// Names a tint only.
    Tint,
    /// Names a class only.
    Class,
}

impl Rule {
    fn has_tint(self) -> bool {
        matches!(self, Self::Both | Self::Tint)
    }

    fn has_class(self) -> bool {
        matches!(self, Self::Both | Self::Class)
    }
}

/// The weights of the palette rules: a rule naming a class or a tint is the
/// one a defect is likely to be in, so the rule matching everything is rare.
const RULE_WEIGHTS: [u32; 4] = [3, 3, 3, 1];

/// The color `text` names, as a palette writes it.
fn color(text: &str) -> utul::Rgba {
    text.parse()
        .expect("the test color is written in hex digits")
}

/// A colored pixel with an alpha in the middle of the range now and then,
/// so that blending has something to blend.
fn sample_rgba(ctx: &mut noprop::TestCaseContext) -> String {
    let r = noprop::sample_usize_in(ctx, 0..=255) as u8;
    let g = noprop::sample_usize_in(ctx, 0..=255) as u8;
    let b = noprop::sample_usize_in(ctx, 0..=255) as u8;
    let alpha = if noprop::sample_bool(ctx) {
        noprop::sample_usize_in(ctx, 0..=255) as u8
    } else {
        255
    };
    format!("#{r:02x}{g:02x}{b:02x}{alpha:02x}")
}

// Palette rules paint a sprite through a `rendering` and `Library::draw`:
// for any sprite, any rules and any chain of tints, each rule sets the ink
// or the blank the model says it sets, when and only when its tint and its
// class match the sprite, top to bottom, and the colours not painted by a
// rule stay as the rules before it left them.
#[test]
fn a_palette_paints_only_the_sprites_a_rule_matches() -> noprop::TestResult {
    let mut runner = runner();
    let matched = std::cell::Cell::new(0usize);
    let unmatched = std::cell::Cell::new(0usize);

    runner.run(CASES, |ctx| {
        let classes = ["a", "b"]
            .into_iter()
            .filter(|_| noprop::sample_bool(ctx))
            .collect::<Vec<_>>();
        // The sprite sits inside `inner`, which is inside `top`, so a rule
        // naming either tint matches.
        let tints = ["top", "inner"];
        let mut expected = (utul::Rgba::BLACK, utul::Rgba::TRANSPARENT);
        let count = noprop::sample_usize_in(ctx, 1..=3);
        let mut rules = Vec::new();
        for _ in 0..count {
            let rule = match noprop::sample_weighted_index(ctx, &RULE_WEIGHTS) {
                0 => Rule::Both,
                1 => Rule::Tint,
                2 => Rule::Class,
                _ => Rule::Any,
            };
            let mut members = Vec::new();
            let mut matches = true;
            if rule.has_tint() {
                let tint = noprop::sample_choice(ctx, &tints);
                matches &= tints.contains(&tint);
                members.push(format!(r#""tint":"{tint}""#));
            }
            if rule.has_class() {
                let class = noprop::sample_choice(ctx, &["a", "b"]);
                matches &= classes.contains(&class);
                members.push(format!(r#""class":"{class}""#));
            }
            // A rule sets only the parts it holds.
            if noprop::sample_bool(ctx) {
                let ink = sample_rgba(ctx);
                members.push(format!(r#""ink":"{ink}""#));
                if matches {
                    expected.0 = color(&ink);
                }
            }
            if noprop::sample_bool(ctx) {
                let blank = sample_rgba(ctx);
                members.push(format!(r#""blank":"{blank}""#));
                if matches {
                    expected.1 = color(&blank);
                }
            }
            if members.is_empty() {
                // A rule that sets nothing and names nothing paints nothing,
                // and is left out rather than written as `{}` with no
                // members.
                continue;
            }
            rules.push(format!("{{{}}}", members.join(",")));
            if matches {
                matched.set(matched.get() + 1);
            } else {
                unmatched.set(unmatched.get() + 1);
            }
        }
        let classes_json = if classes.is_empty() {
            String::new()
        } else {
            format!(",\"classes\":[\"{}\"]", classes.join("\",\""))
        };
        let items = format!(
            r#"{{"type":"sprite","name":"s"{classes_json},"pixels":["⬛⬜"]}},
               {{"type":"tint","name":"inner","item":"s"}},
               {{"type":"tint","name":"top","item":"inner"}},
               {{"type":"palette","name":"p","colors":[{}]}},
               {{"type":"rendering","name":"main","item":"top","palettes":["p"]}}"#,
            rules.join(",")
        );

        let frame = draw_items(&items, 0);

        assert_eq!((frame.width, frame.height), (2, 1));
        assert_eq!(pixel(&frame, 0, 0), expected.0, "the ink cell");
        assert_eq!(pixel(&frame, 1, 0), expected.1, "the blank cell");
        Ok(())
    })?;

    assert!(matched.get() > 0, "no rule ever matched\n{runner}");
    assert!(unmatched.get() > 0, "no rule was ever unmatched\n{runner}");
    Ok(())
}

// A `clip` always has the rectangle's size: for any picture and any
// rectangle, the frame drawn through the `clip` is as wide and as tall as
// the rectangle says, and every pixel the rectangle puts outside the
// picture is transparent.
#[test]
fn a_clip_is_as_big_as_its_rectangle_and_blank_outside_the_picture() -> noprop::TestResult {
    let mut runner = runner();
    let cut = std::cell::Cell::new(0usize);

    runner.run(CASES, |ctx| {
        let width = sample_side(ctx);
        let height = sample_side(ctx);
        let (x, y) = (sample_offset(ctx), sample_offset(ctx));
        let (clip_w, clip_h) = (sample_clip_side(ctx), sample_clip_side(ctx));
        let items = format!(
            r#"{},
               {{"type":"effect","name":"cut","item":"s",
                 "ops":[{{"op":"clip","x":{x},"y":{y},"width":{clip_w},"height":{clip_h}}}]}},
               {{"type":"rendering","name":"main","item":"cut"}}"#,
            sprite_json("s", width, height)
        );

        let frame = draw_items(&items, 0);

        // The rectangle, wherever it sits, is drawn as its own size.
        assert_eq!((frame.width, frame.height), (clip_w, clip_h));
        assert_eq!(frame.pixels.len(), (clip_w * clip_h) as usize);
        for cy in 0..clip_h {
            for cx in 0..clip_w {
                let sx = cx as i32 + x;
                let sy = cy as i32 + y;
                let inside = 0 <= sx && sx < width as i32 && 0 <= sy && sy < height as i32;
                if !inside {
                    cut.set(cut.get() + 1);
                }
                let drawn = pixel(&frame, cx, cy);
                assert_eq!(
                    drawn,
                    if inside {
                        cell_color(sx as u32)
                    } else {
                        utul::Rgba::TRANSPARENT
                    },
                    "pixel ({cx}, {cy}) of the clip at ({x}, {y}) of a {width} by {height} sprite"
                );
            }
        }
        Ok(())
    })?;

    assert!(
        cut.get() > 0,
        "no case had a rectangle reaching off the picture\n{runner}"
    );
    Ok(())
}

/// The colour `sprite_json` gives the cell in column `x`: black for ink,
/// clear for blank, since the document paints with no palette.
fn cell_color(x: u32) -> utul::Rgba {
    if x.is_multiple_of(2) {
        utul::Rgba::BLACK
    } else {
        utul::Rgba::TRANSPARENT
    }
}

// A picture draws a frame of its own size at every tick inside its length,
// for any picture: a `composition`, a `tilemap`, a `timeline`, an `effect`
// and a `tint` all give the size the picture says it is.
#[test]
fn a_picture_draws_a_frame_of_its_size_at_every_tick() -> noprop::TestResult {
    let mut runner = runner();
    let shapes = std::cell::Cell::new(0usize);

    runner.run(CASES, |ctx| {
        // A sprite of the sampled size, and a picture of each kind that is
        // not a sprite: a composition of the same size, a tilemap holding the
        // sprite in one cell, a timeline of the sprite, an effect of the
        // sprite, and a tint of the sprite.
        let (width, height) = {
            let width = sample_side(ctx);
            let height = sample_side(ctx);
            // A grid of no rows has no width to read from its rows: the
            // sprite is 0 by 0, as `SPEC.md` says an empty grid is.
            if height == 0 { (0, 0) } else { (width, height) }
        };
        let (w, h) = (width, height);
        let (item, duration) = match noprop::sample_weighted_index(ctx, &[3, 2, 1, 1, 1]) {
            // A composition of its own size, placing nothing: one tick.
            0 => ("c", 1),
            // A tilemap of one cell: as big as the cell it holds.
            1 => ("m", 1),
            // A timeline of three ticks, drawn at any tick inside it.
            2 => ("t", 3),
            // An effect with no ops: the picture unchanged.
            3 => ("e", 1),
            // A tint, which changes neither the size nor the length.
            _ => ("i", 1),
        };
        let composition = format!(
            r#"{{"type":"composition","name":"c","width":{w},"height":{h},"placements":[]}}"#
        );
        let items = format!(
            r#"{},
               {},
               {{"type":"tilemap","name":"m","tiles":[["s"]]}},
               {{"type":"timeline","name":"t","frames":[{{"item":"s","duration":2}},{{"item":"s","duration":1}}]}},
               {{"type":"effect","name":"e","item":"s","ops":[]}},
               {{"type":"tint","name":"i","item":"s"}},
               {{"type":"rendering","name":"main","item":"{item}"}}"#,
            sprite_json("s", width, height),
            composition,
        );

        let tick = sample_tick(ctx, duration);
        let frame = draw_items(&items, tick);

        assert_eq!(
            (frame.width, frame.height),
            (w, h),
            "a {item} of {w} by {h} at tick {tick}"
        );
        assert_eq!(frame.pixels.len(), (w * h) as usize);
        shapes.set(shapes.get() + 1);
        Ok(())
    })?;

    assert!(shapes.get() > 0, "no case drew a picture\n{runner}");
    Ok(())
}

// A tick inside a composition folds round the lengths of what it places: a
// composition placing a 3-tick timeline and a 2-tick timeline lasts the LCM,
// 6 ticks; placing the 2-tick timeline directly draws it at `tick % 2`, and
// placing it inside the 3-tick timeline draws it at `(tick % 3) % 2`.
#[test]
fn a_tick_inside_a_composition_folds_into_the_length_of_what_it_places() -> noprop::TestResult {
    let mut runner = runner();
    let folded = std::cell::Cell::new(0usize);

    runner.run(CASES, |ctx| {
        // Two 1 by 1 sprites: red and blue, the timeline shows them in turn
        // and lasts 2 ticks. The composition places the timeline and a
        // 3-tick timeline, so the composition's own length is the LCM, 6.
        let items = r##"{"type":"sprite","name":"s","classes":["red"],"pixels":["⬛"]},
            {"type":"sprite","name":"e","classes":["blue"],"pixels":["⬛"]},
            {"type":"timeline","name":"t","frames":[{"item":"s","duration":1},{"item":"e","duration":1}]},
            {"type":"timeline","name":"long","frames":[{"item":"t","duration":3}]},
            {"type":"composition","name":"c","width":2,"height":1,
             "placements":[{"item":"long"},{"item":"t","x":1}]},
            {"type":"palette","name":"p","colors":[
              {"class":"red","ink":"#ff0000"},
              {"class":"blue","ink":"#0000ff"}
            ]},
            {"type":"rendering","name":"main","item":"c","palettes":["p"]}"##;

        // The composition lasts the LCM of `long`'s 3 ticks and `t`'s 2 ticks,
        // which is 6. `long` shows `t` for its 3 ticks and loops, so at tick
        // `tick` it is at `tick % 3`, and `t` inside it at that tick folded
        // into `t`'s own 2 ticks. `t` placed directly is at `tick % 2`.
        let tick = noprop::sample_usize_in(ctx, 0..6) as u32;
        let frame = draw_items(items, tick);

        let color_at = |at: u32| {
            if at.is_multiple_of(2) {
                rgba(0xff, 0, 0, 0xff)
            } else {
                rgba(0, 0, 0xff, 0xff)
            }
        };
        assert_eq!(
            pixel(&frame, 0, 0),
            color_at((tick % 3) % 2),
            "the frame `long` shows at tick {tick}"
        );
        assert_eq!(
            pixel(&frame, 1, 0),
            color_at(tick % 2),
            "`t` placed directly at tick {tick}"
        );
        if tick >= 2 {
            folded.set(folded.get() + 1);
        }
        Ok(())
    })?;

    assert!(
        folded.get() > 0,
        "no case folded a tick past the timeline's length\n{runner}"
    );
    Ok(())
}

// A placement leaves what is under it alone where it is transparent: for
// any canvas and any placement, a cell the placement does not cover (or
// covers with a transparent pixel) keeps the colour the canvas had.
#[test]
fn a_placement_leaves_what_it_does_not_paint_alone() -> noprop::TestResult {
    let mut runner = runner();
    let uncovered = std::cell::Cell::new(0usize);
    let blended = std::cell::Cell::new(0usize);

    runner.run(CASES, |ctx| {
        let (canvas_w, canvas_h) = (
            noprop::sample_usize_in(ctx, 1..=4) as u32,
            noprop::sample_usize_in(ctx, 1..=4) as u32,
        );
        let (x, y) = (sample_offset(ctx), sample_offset(ctx));
        // A 1 by 1 sprite `under` is placed at the canvas' origin, red on
        // the cell `(0, 0)` and nothing elsewhere; `over` is a 2 by 1 sprite
        // placed at `(x, y)`, its ink cell half-opaque blue and its blank
        // cell transparent. The cell `(0, 0)` is red unless `over` covers it
        // with its ink cell; every other cell is transparent unless it is
        // the ink cell of `over`, which is half-opaque blue over nothing.
        let palette = r##"{"type":"palette","name":"p","colors":[
                 {"class":"under","ink":"#ff0000"},
                 {"class":"over","ink":"#0000ff80","blank":"#00000000"}
               ]}"##;
        let items = format!(
            r#"{{"type":"sprite","name":"over","classes":["over"],"pixels":["⬛⬜"]}},
               {{"type":"sprite","name":"under","classes":["under"],"pixels":["⬛"]}},
               {{"type":"composition","name":"scene","width":{canvas_w},"height":{canvas_h},
                 "placements":[{{"item":"under"}},{{"item":"over","x":{x},"y":{y}}}]}},
               {palette},
               {{"type":"rendering","name":"main","item":"scene","palettes":["p"]}}"#
        );
        let frame = draw_items(&items, 0);

        for cy in 0..canvas_h {
            for cx in 0..canvas_w {
                let sx = cx as i32 - x;
                let sy = cy as i32 - y;
                let drawn = pixel(&frame, cx, cy);
                if sy == 0 && sx == 0 {
                    if cx == 0 && cy == 0 {
                        // Half-opaque blue over red: the red shows through.
                        assert!(
                            drawn.b > 0 && drawn.b < 0xff && drawn.r > 0,
                            "pixel ({cx}, {cy}) is {drawn}, half-opaque blue over red"
                        );
                    } else {
                        // Half-opaque blue over nothing: the blue stands
                        // alone, at half alpha.
                        assert_eq!(
                            drawn,
                            rgba(0, 0, 0xff, 0x80),
                            "pixel ({cx}, {cy}) of the ink cell at ({x}, {y})"
                        );
                    }
                    blended.set(blended.get() + 1);
                } else {
                    uncovered.set(uncovered.get() + 1);
                    let under = if cx == 0 && cy == 0 {
                        rgba(0xff, 0, 0, 0xff)
                    } else {
                        utul::Rgba::TRANSPARENT
                    };
                    assert_eq!(
                        drawn,
                        under,
                        "pixel ({cx}, {cy}) of a placement at ({x}, {y}) should show what is under it"
                    );
                }
            }
        }
        Ok(())
    })?;

    assert!(
        uncovered.get() > 0,
        "no case had a cell the placement did not paint\n{runner}"
    );
    assert!(
        blended.get() > 0,
        "no case had a half-opaque pixel over another\n{runner}"
    );
    Ok(())
}
