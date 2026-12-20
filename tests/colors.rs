fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn document(at: &str, items: &str) -> utul::Document {
    let text = format!("[{{\"utul\":\"0.1\"}},{items}]");
    utul::Document::parse(path(at), &text).expect("the test document is valid")
}

fn name(at: &str, local_name: &str) -> utul::ItemName {
    utul::ItemName::new(path(at), local_name).expect("the test name has no `@`")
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

fn sprite(library: &utul::Library, id: &utul::ItemName) -> utul::Sprite {
    match library.get_item(id).expect("the sprite is there") {
        utul::Item::Sprite(sprite) => sprite.clone(),
        item => panic!("`{id}` is a sprite, not {:?}", item.kind()),
    }
}

fn palette<'a>(library: &'a utul::Library, id: &utul::ItemName) -> &'a utul::Palette {
    match library.get_item(id).expect("the palette is there") {
        utul::Item::Palette(palette) => palette,
        item => panic!("`{id}` is a palette, not {:?}", item.kind()),
    }
}

fn rgb(r: u8, g: u8, b: u8, a: u8) -> utul::Rgba {
    utul::Rgba { r, g, b, a }
}

#[test]
fn a_rule_paints_the_cells_of_the_sprites_it_matches() {
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"cat","classes":["body"],"pixels":["⬛⬜"]},
            {"type":"palette","name":"p","colors":[{"class":"body","ink":"#ff0000","blank":"#0000ff"}]}"##,
    )]);
    let cat = sprite(&library, &name("a.json", "cat"));
    let p = palette(&library, &name("a.json", "p"));

    let colors = cat.decide_colors(&library, &[p], &[]);

    assert_eq!(
        colors,
        utul::Colors {
            ink: rgb(255, 0, 0, 255),
            blank: rgb(0, 0, 255, 255),
        }
    );
}

#[test]
fn a_later_palette_paints_over_an_earlier_one_only_in_the_part_it_sets() {
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"cat","pixels":["⬛⬜"]},
            {"type":"palette","name":"base","colors":[{"ink":"#000000","blank":"#0000ff"}]},
            {"type":"palette","name":"touch","colors":[{"ink":"#ff0000"}]}"##,
    )]);
    let cat = sprite(&library, &name("a.json", "cat"));
    let base = palette(&library, &name("a.json", "base"));
    let touch = palette(&library, &name("a.json", "touch"));

    let colors = cat.decide_colors(&library, &[base, touch], &[]);

    assert_eq!(colors.ink, rgb(255, 0, 0, 255));
    assert_eq!(colors.blank, rgb(0, 0, 255, 255));
}

#[test]
fn a_sprite_no_rule_matches_keeps_the_colors_a_painting_starts_from() {
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"cat","classes":["body"],"pixels":["⬛"]},
            {"type":"palette","name":"p","colors":[{"class":"tail","ink":"#ff0000"}]}"##,
    )]);
    let cat = sprite(&library, &name("a.json", "cat"));
    let p = palette(&library, &name("a.json", "p"));

    assert_eq!(
        cat.decide_colors(&library, &[p], &[]),
        utul::Colors::default()
    );
}

#[test]
fn a_tint_in_another_document_matches_by_the_item_it_reaches() {
    let library = library(&[
        (
            "shared.json",
            r##"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"tint","name":"red","item":"cat"}"##,
        ),
        (
            "main.json",
            r##"{"type":"palette","name":"p","colors":[{"tint":"red@shared.json","ink":"#ff0000"}]}"##,
        ),
    ]);
    let p = palette(&library, &name("main.json", "p"));
    let cat = sprite(&library, &name("shared.json", "cat"));
    let red_tint = name("shared.json", "red");

    let colors = cat.decide_colors(&library, &[p], &[&red_tint]);

    assert_eq!(colors.ink, rgb(255, 0, 0, 255));
}

#[test]
fn a_tint_written_in_another_document_matches_the_tint_it_names() {
    let library = library(&[
        (
            "shared.json",
            r##"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"tint","name":"red","item":"cat"}"##,
        ),
        (
            "main.json",
            r##"{"type":"palette","name":"p","colors":[{"tint":"red@shared.json","ink":"#0000ff"}]}"##,
        ),
    ]);
    let p = palette(&library, &name("main.json", "p"));
    let cat = sprite(&library, &name("shared.json", "cat"));
    let red_tint = name("shared.json", "red");

    // The palette's rule names `red@shared.json`, and the tint outside
    // is `red`, in `shared.json` itself. The same item, so it matches.
    assert_eq!(
        cat.decide_colors(&library, &[p], &[&red_tint]).ink,
        rgb(0, 0, 255, 255)
    );
}

#[test]
fn a_tint_through_an_alias_matches_the_tint_it_resolves_to() {
    let library = library(&[
        (
            "shared.json",
            r##"{"type":"sprite","name":"cat","pixels":["⬛"]},
                {"type":"tint","name":"red","item":"cat"},
                {"type":"alias","name":"crimson","item":"red"}"##,
        ),
        (
            "main.json",
            r##"{"type":"palette","name":"p",
                "colors":[{"tint":"crimson@shared.json","ink":"#0000ff"}]}"##,
        ),
    ]);
    let p = palette(&library, &name("main.json", "p"));
    let cat = sprite(&library, &name("shared.json", "cat"));
    let red_tint = name("shared.json", "red");

    assert_eq!(
        cat.decide_colors(&library, &[p], &[&red_tint]).ink,
        rgb(0, 0, 255, 255)
    );
}

#[test]
fn a_sprite_inside_two_tints_is_painted_by_both_rules_in_order() {
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"cat","pixels":["⬛"]},
            {"type":"tint","name":"dark","item":"cat"},
            {"type":"tint","name":"red","item":"dark"},
            {"type":"palette","name":"p","colors":[
                {"tint":"red","ink":"#cc3333"},
                {"tint":"dark","ink":"#222222"}
            ]}"##,
    )]);
    let p = palette(&library, &name("a.json", "p"));
    let cat = sprite(&library, &name("a.json", "cat"));
    let dark = name("a.json", "dark");
    let red = name("a.json", "red");

    assert_eq!(
        cat.decide_colors(&library, &[p], &[&red, &dark]).ink,
        rgb(0x22, 0x22, 0x22, 255)
    );
}

#[test]
fn a_sprite_outside_any_tint_is_painted_by_no_tint_rule() {
    let library = library(&[(
        "a.json",
        r##"{"type":"sprite","name":"cat","pixels":["⬛"]},
            {"type":"tint","name":"red","item":"cat"},
            {"type":"palette","name":"p","colors":[{"tint":"red","ink":"#cc3333"}]}"##,
    )]);
    let p = palette(&library, &name("a.json", "p"));
    let cat = sprite(&library, &name("a.json", "cat"));

    assert_eq!(
        cat.decide_colors(&library, &[p], &[]),
        utul::Colors::default()
    );
}
