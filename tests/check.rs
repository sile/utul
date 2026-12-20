const HEADER: &str = r#"{"utul":"0.1"}"#;

fn with_header(items: &str) -> String {
    format!("[{HEADER},{items}]")
}

fn sprite(name: &str) -> String {
    format!(r#"{{"type":"sprite","name":"{name}","pixels":["⬛⬜"]}}"#)
}

fn alias(name: &str, item: &str) -> String {
    format!(r#"{{"type":"alias","name":"{name}","item":"{item}"}}"#)
}

fn tint(name: &str, item: &str) -> String {
    format!(r#"{{"type":"tint","name":"{name}","item":"{item}"}}"#)
}

fn placement(item: &str) -> String {
    format!(r#"{{"item":"{item}"}}"#)
}

fn composition(name: &str, placements: &[&str]) -> String {
    let placements: Vec<String> = placements.iter().map(|item| placement(item)).collect();
    format!(
        r#"{{"type":"composition","name":"{name}","width":2,"height":1,"placements":[{}]}}"#,
        placements.join(",")
    )
}

fn palette(name: &str, tint: &str) -> String {
    format!(
        r##"{{"type":"palette","name":"{name}","colors":[{{"tint":"{tint}","ink":"#cc3333"}}]}}"##
    )
}

fn rendering(name: &str, item: &str, palettes: &[&str]) -> String {
    let palettes: Vec<String> = palettes
        .iter()
        .map(|palette| format!(r#""{palette}""#))
        .collect();
    format!(
        r#"{{"type":"rendering","name":"{name}","item":"{item}","palettes":[{}]}}"#,
        palettes.join(",")
    )
}

fn parse_in(name: &str, text: &str) -> utul::Document {
    let path = utul::DocumentPath::new(name).expect("a path");
    utul::Document::parse(path, text).expect("the document is read")
}

fn unresolved_in(text: &str) -> Result<(), utul::DocumentError> {
    let document = parse_in("doc.json", text);
    let mut library = utul::Library::new();
    library.add(document)
}

fn check(text: &str) -> Result<(), utul::DocumentError> {
    let document = parse_in("doc.json", text);
    let mut library = utul::Library::new();
    library.add(document)
}

#[test]
fn a_document_of_no_references_is_checked() {
    let text = with_header(&sprite("cat"));
    check(&text).expect("nothing to resolve");
}

#[test]
fn a_reference_to_a_name_the_document_has_is_checked() {
    let text = with_header(&format!(
        "{},{}",
        sprite("cat"),
        composition("scene", &["cat"])
    ));
    check(&text).expect("`cat` is written above");
}

#[test]
fn a_reference_before_its_item_is_checked() {
    let text = with_header(&format!(
        "{},{}",
        composition("scene", &["cat"]),
        sprite("cat")
    ));
    check(&text).expect("order is not a rule");
}

#[test]
fn a_name_no_item_has_is_unresolved() {
    let text = with_header(&format!(
        "{},{}",
        sprite("cat"),
        composition("scene", &["dog"])
    ));
    let err = check(&text).expect_err("`dog` is nowhere");

    let utul::DocumentError::UnresolvedReference { item, reference } = &err else {
        panic!("`dog` is unresolved: {err}")
    };
    assert_eq!(item.local_name(), "scene");
    assert_eq!(reference.name().local_name(), "dog");
}

#[test]
fn a_reference_to_a_palette_as_a_picture_is_of_the_wrong_kind() {
    let text = with_header(&format!(
        "{},{},{},{}",
        sprite("cat"),
        tint("red", "cat"),
        palette("warm", "red"),
        composition("scene", &["warm"])
    ));
    let err = check(&text).expect_err("a palette is not a picture");

    let utul::DocumentError::WrongReferentKind {
        item,
        reference,
        expected,
        actual,
    } = &err
    else {
        panic!("a palette is placed: {err}")
    };
    assert_eq!(item.local_name(), "scene");
    assert_eq!(reference.name().local_name(), "warm");
    assert_eq!(*expected, utul::ReferentKind::Picture);
    assert_eq!(*actual, utul::ItemKind::Palette);
}

#[test]
fn a_rendering_is_not_a_picture() {
    let text = with_header(&format!(
        "{},{},{}",
        sprite("cat"),
        rendering("main", "cat", &[]),
        composition("scene", &["main"])
    ));
    let err = check(&text).expect_err("a rendering is not a picture");

    let utul::DocumentError::WrongReferentKind { actual, .. } = &err else {
        panic!("a rendering is placed: {err}")
    };
    assert_eq!(*actual, utul::ItemKind::Rendering);
}

#[test]
fn an_alias_may_stand_for_a_rendering() {
    let text = with_header(&format!(
        "{},{},{}",
        sprite("cat"),
        rendering("main", "cat", &[]),
        alias("top", "main")
    ));
    check(&text).expect("an alias may point at a rendering");
}

#[test]
fn an_alias_at_a_rendering_is_not_a_picture_where_it_is_placed() {
    let text = with_header(&format!(
        "{},{},{},{}",
        sprite("cat"),
        rendering("main", "cat", &[]),
        alias("top", "main"),
        composition("scene", &["top"])
    ));
    let err = check(&text).expect_err("`top` ends at a rendering");

    let utul::DocumentError::WrongReferentKind {
        reference, actual, ..
    } = &err
    else {
        panic!("`top` ends at a rendering which is placed: {err}")
    };
    assert_eq!(reference.name().local_name(), "top");
    assert_eq!(*actual, utul::ItemKind::Rendering);
}

#[test]
fn a_palette_among_palettes_is_checked() {
    let text = with_header(&format!(
        "{},{},{},{}",
        sprite("cat"),
        tint("red", "cat"),
        palette("warm", "red"),
        rendering("main", "cat", &["cold"])
    ));
    let err = check(&text).expect_err("`cold` is nowhere");

    let utul::DocumentError::UnresolvedReference { item, reference } = &err else {
        panic!("`cold` is unresolved: {err}")
    };
    assert_eq!(item.local_name(), "main");
    assert_eq!(reference.name().local_name(), "cold");
}

#[test]
fn an_alias_is_followed_to_its_item() {
    let text = with_header(&format!(
        "{},{},{}",
        sprite("cat"),
        alias("kitty", "cat"),
        composition("scene", &["kitty"])
    ));
    check(&text).expect("`kitty` stands for `cat`");
}

#[test]
fn an_alias_chain_is_followed() {
    let text = with_header(&format!(
        "{},{},{},{}",
        sprite("cat"),
        alias("kitty", "cat"),
        alias("puss", "kitty"),
        composition("scene", &["puss"])
    ));
    check(&text).expect("`puss` stands for `kitty`, which stands for `cat`");
}

#[test]
fn an_alias_at_what_may_not_be_a_picture_is_reported_where_it_ends() {
    let text = with_header(&format!(
        "{},{},{},{},{}",
        sprite("cat"),
        tint("red", "cat"),
        palette("warm", "red"),
        alias("hot", "warm"),
        composition("scene", &["hot"])
    ));
    let err = check(&text).expect_err("`hot` ends at a palette");

    let utul::DocumentError::WrongReferentKind {
        reference, actual, ..
    } = &err
    else {
        panic!("an alias to a palette is placed: {err}")
    };
    assert_eq!(reference.name().local_name(), "hot");
    assert_eq!(*actual, utul::ItemKind::Palette);
}

#[test]
fn a_document_check_names_every_missing_document_at_once() {
    let text = with_header(
        r#"{"type":"tint","name":"red","item":"cat@pets.json"},
        {"type":"tint","name":"blue","item":"dog@wild.json"}"#,
    );
    let err = unresolved_in(&text).expect_err("neither document is here");

    let utul::DocumentError::Missing { paths } = &err else {
        panic!("both documents are missing: {err}")
    };
    let paths: Vec<&str> = paths.iter().map(|path| path.as_str()).collect();
    assert_eq!(paths, ["pets.json", "wild.json"]);
}

#[test]
fn an_item_that_names_itself_is_a_cycle() {
    let text = with_header(&format!(
        "{},{}",
        sprite("cat"),
        composition("scene", &["scene"])
    ));
    let err = check(&text).expect_err("`scene` names itself");

    let utul::DocumentError::ReferenceCycle { item, references } = &err else {
        panic!("`scene` names itself: {err}")
    };
    assert_eq!(item.local_name(), "scene");
    let references: Vec<String> = references
        .iter()
        .map(|r| r.name().local_name().to_string())
        .collect();
    assert_eq!(references, ["scene"]);
}

#[test]
fn a_cycle_of_aliases_is_a_cycle() {
    let text = with_header(&format!(
        "{},{},{},{}",
        sprite("cat"),
        alias("puss", "kitty"),
        alias("kitty", "puss"),
        composition("scene", &["puss"])
    ));
    let err = check(&text).expect_err("`puss` and `kitty` name each other");

    let utul::DocumentError::ReferenceCycle { item, references } = &err else {
        panic!("`puss` and `kitty` name each other: {err}")
    };
    assert_eq!(item.local_name(), "puss");
    let references: Vec<String> = references
        .iter()
        .map(|r| r.name().local_name().to_string())
        .collect();
    assert_eq!(references, ["kitty", "puss"]);
}

#[test]
fn a_tilemap_of_pictures_of_one_size_is_checked() {
    let text = with_header(&format!(
        "{},{},{}",
        r#"{"type":"sprite","name":"wide","pixels":["⬛⬜"]}"#,
        r#"{"type":"sprite","name":"also-wide","pixels":["⬜⬛"]}"#,
        r#"{"type":"tilemap","name":"field","tiles":[["wide","also-wide"]]}"#
    ));
    check(&text).expect("every tile is 2 by 1");
}

#[test]
fn a_tilemap_of_pictures_of_different_sizes_is_an_error() {
    let text = with_header(&format!(
        "{},{},{}",
        r#"{"type":"sprite","name":"wide","pixels":["⬛⬜"]}"#,
        r#"{"type":"sprite","name":"tall","pixels":["⬛","⬜"]}"#,
        r#"{"type":"tilemap","name":"field","tiles":[["wide","tall"]]}"#
    ));
    let err = check(&text).expect_err("the tiles are not the same size");

    let utul::DocumentError::SizeMismatch {
        item,
        reference,
        expected,
        actual,
    } = &err
    else {
        panic!("the tiles are not the same size: {err}")
    };
    assert_eq!(item.local_name(), "field");
    assert_eq!(reference.name().local_name(), "tall");
    assert_eq!(*expected, utul::Size::new(2, 1));
    assert_eq!(*actual, utul::Size::new(1, 2));
}

#[test]
fn a_timeline_of_pictures_of_one_size_is_checked() {
    let text = with_header(&format!(
        "{},{}",
        r#"{"type":"sprite","name":"cat","pixels":["⬛⬜"]}"#,
        r#"{"type":"timeline","name":"walk","frames":[{"item":"cat"},{"item":"cat"}]}"#
    ));
    check(&text).expect("both frames show a 2 by 1 picture");
}

#[test]
fn a_timeline_of_pictures_of_different_sizes_is_an_error() {
    let text = with_header(&format!(
        "{},{},{}",
        r#"{"type":"sprite","name":"wide","pixels":["⬛⬜"]}"#,
        r#"{"type":"sprite","name":"tall","pixels":["⬛","⬜"]}"#,
        r#"{"type":"timeline","name":"walk","frames":[{"item":"wide"},{"item":"tall"}]}"#
    ));
    let err = check(&text).expect_err("the frames are not the same size");

    let utul::DocumentError::SizeMismatch {
        item, reference, ..
    } = &err
    else {
        panic!("the frames are not the same size: {err}")
    };
    assert_eq!(item.local_name(), "walk");
    assert_eq!(reference.name().local_name(), "tall");
}

#[test]
fn a_frame_that_begins_inside_its_picture_is_checked() {
    let text = with_header(&format!(
        "{},{},{}",
        r#"{"type":"sprite","name":"dot","pixels":["⬛"]}"#,
        r#"{"type":"timeline","name":"long","frames":[{"item":"dot","duration":3}]}"#,
        r#"{"type":"timeline","name":"walk","frames":[{"item":"long","start":2}]}"#
    ));
    check(&text).expect("`long` lasts 3 ticks and `start` is 2");
}

#[test]
fn a_frame_that_begins_at_the_end_of_its_picture_is_an_error() {
    let text = with_header(&format!(
        "{},{},{}",
        r#"{"type":"sprite","name":"dot","pixels":["⬛"]}"#,
        r#"{"type":"timeline","name":"long","frames":[{"item":"dot","duration":3}]}"#,
        r#"{"type":"timeline","name":"walk","frames":[{"item":"long","start":3}]}"#
    ));
    let err = check(&text).expect_err("`start` is as long as the picture");

    let utul::DocumentError::StartTooFar {
        item,
        reference,
        start,
        duration,
    } = &err
    else {
        panic!("`start` is as long as the picture: {err}")
    };
    assert_eq!(item.local_name(), "walk");
    assert_eq!(reference.name().local_name(), "long");
    assert_eq!(start.get(), 3);
    assert_eq!(duration.get(), 3);
}

#[test]
fn a_start_on_a_sprite_which_is_one_tick_long_is_zero_or_an_error() {
    let text = with_header(&format!(
        "{},{}",
        r#"{"type":"sprite","name":"dot","pixels":["⬛"]}"#,
        r#"{"type":"timeline","name":"walk","frames":[{"item":"dot","start":1}]}"#
    ));
    let err = check(&text).expect_err("a sprite is 1 tick long");

    assert!(
        matches!(err, utul::DocumentError::StartTooFar { .. }),
        "a start on a 1 tick picture is too far: {err}"
    );
}

#[test]
fn a_palette_that_names_a_tint_no_item_has_is_unresolved() {
    let text = with_header(&format!(
        "{},{},{}",
        sprite("cat"),
        palette("warm", "red"),
        rendering("main", "cat", &["warm"])
    ));
    let err = check(&text).expect_err("`red` is nowhere");

    let utul::DocumentError::UnresolvedReference { item, reference } = &err else {
        panic!("`red` is unresolved: {err}")
    };
    assert_eq!(item.local_name(), "warm");
    assert_eq!(reference.name().local_name(), "red");
}

#[test]
fn a_palette_whose_tint_is_not_a_tint_is_of_the_wrong_kind() {
    let text = with_header(&format!(
        "{},{},{},{}",
        sprite("cat"),
        r#"{"type":"timeline","name":"red","frames":[]}"#,
        palette("warm", "red"),
        rendering("main", "cat", &["warm"])
    ));
    let err = check(&text).expect_err("`red` is a timeline, not a tint");

    let utul::DocumentError::WrongReferentKind {
        item,
        reference,
        expected,
        actual,
    } = &err
    else {
        panic!("`red` is a timeline: {err}")
    };
    assert_eq!(item.local_name(), "warm");
    assert_eq!(reference.name().local_name(), "red");
    assert_eq!(*expected, utul::ReferentKind::Tint);
    assert_eq!(*actual, utul::ItemKind::Timeline);
}

#[test]
fn a_palette_that_names_a_tint_of_another_document_is_missing_it() {
    let text = with_header(&format!(
        "{},{}",
        sprite("cat"),
        palette("warm", "red@shared.json")
    ));
    let err = check(&text).expect_err("`shared.json` is not here");

    let utul::DocumentError::Missing { paths } = &err else {
        panic!("`shared.json` is missing: {err}")
    };
    let paths: Vec<&str> = paths.iter().map(|path| path.as_str()).collect();
    assert_eq!(paths, ["shared.json"]);
}

#[test]
fn a_length_that_does_not_fit_is_an_error() {
    let text = with_header(&format!(
        "{},{},{},{}",
        r#"{"type":"sprite","name":"dot","pixels":["⬛"]}"#,
        r#"{"type":"timeline","name":"a","frames":[{"item":"dot","duration":4294967291}]}"#,
        r#"{"type":"timeline","name":"b","frames":[{"item":"dot","duration":4294967293}]}"#,
        r#"{"type":"composition","name":"both","width":1,"height":1,"placements":[{"item":"a"},{"item":"b"}]}"#
    ));
    let err = check(&text).expect_err("the lcm of the two does not fit");

    assert!(
        matches!(err, utul::DocumentError::TicksOverflow { .. }),
        "the lcm does not fit: {err}"
    );
}

#[test]
fn two_compositions_that_place_each_other_are_a_cycle() {
    let text = with_header(&format!(
        "{},{},{}",
        sprite("cat"),
        composition("a", &["b"]),
        composition("b", &["a"])
    ));
    let err = check(&text).expect_err("`a` and `b` place each other");

    let utul::DocumentError::ReferenceCycle { item, references } = &err else {
        panic!("`a` and `b` place each other: {err}")
    };
    assert_eq!(item.local_name(), "a");
    let references: Vec<String> = references
        .iter()
        .map(|r| r.name().local_name().to_string())
        .collect();
    assert_eq!(references, ["b", "a"]);
}

#[test]
fn a_composition_that_places_itself_through_one_other_is_a_cycle() {
    let text = with_header(&format!(
        "{},{},{}",
        sprite("cat"),
        composition("a", &["b"]),
        composition("b", &["c"]),
    ));
    check(&text).expect_err("`c` is nowhere");
}

#[test]
fn the_same_reference_in_two_branches_is_walked_once() {
    let text = with_header(&format!(
        "{},{},{},{}",
        sprite("cat"),
        composition("leaf", &["cat"]),
        composition("a", &["leaf"]),
        composition("b", &["leaf", "leaf"])
    ));
    check(&text).expect("nothing comes back to itself");
}

#[test]
fn a_tilemap_at_the_limit_is_checked() {
    // 32 cells of a 32 by 32 tile are 1024 and allowed; 33 cells are 1056 and refused.
    // Keeping the fixture small keeps the test quick.
    let cell = format!(
        r#"{{"type":"sprite","name":"cell","pixels":[{}]}}"#,
        vec![format!("\"{}\"", "⬛".repeat(32)); 32].join(",")
    );
    let square = format!(
        r#"{{"type":"tilemap","name":"square","tiles":[{}]}}"#,
        (0..32)
            .map(|_| format!(r#"[{}]"#, vec!["\"cell\""; 32].join(",")))
            .collect::<Vec<_>>()
            .join(",")
    );
    let at_the_limit = with_header(&format!("{cell},{square}"));
    check(&at_the_limit).expect("32 cells of a 32 by 32 tile are 1024 and allowed");

    let past = format!(
        r#"{{"type":"tilemap","name":"past","tiles":[[{}]]}}"#,
        vec!["\"cell\""; 33].join(",")
    );
    let text = with_header(&format!("{cell},{past}"));
    let err = check(&text).expect_err("33 cells of a 32 by 32 tile are 1056 across");

    let utul::DocumentError::SizeOverLimit { item, size } = &err else {
        panic!("the tilemap is over the limit: {err}")
    };
    assert_eq!(item.local_name(), "past");
    assert_eq!(*size, utul::Size::new(33 * 32, 32));
}
