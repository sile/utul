fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn document(at: &str, text: &str) -> utul::Document {
    utul::Document::parse(path(at), text).expect("the test document is valid")
}

fn library(at: &str, text: &str) -> utul::Library {
    let mut library = utul::Library::new();
    library
        .add(document(at, text))
        .expect("the document is checked");
    library
}

fn name(at: &str, text: &str) -> utul::ItemName {
    utul::ItemName::new(path(at), text).expect("the test name is a name")
}

fn info(library: &utul::Library, item: &str) -> utul::PictureInfo {
    library
        .resolve_picture_info(&name("a.json", item))
        .unwrap_or_else(|| panic!("`{item}` is a picture"))
}

fn size(width: u32, height: u32) -> utul::Size {
    utul::Size::new(width, height)
}

#[test]
fn a_sprite_is_its_grid_and_one_tick() {
    let library = library(
        "a.json",
        r#"[{"utul":"0.1"},{"type":"sprite","name":"cat","pixels":["⬛⬜⬛","⬜⬛⬜"]}]"#,
    );

    assert_eq!(
        info(&library, "cat"),
        utul::PictureInfo {
            size: size(3, 2),
            duration: utul::Ticks::new(1),
        }
    );
}

#[test]
fn a_composition_is_its_canvas_and_the_lcm_of_its_pictures() {
    let library = library(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛"]},
           {"type":"timeline","name":"blink","frames":[{"item":"dot","duration":3},{"item":"dot","duration":3}]},
           {"type":"composition","name":"scene","width":4,"height":2,"placements":[{"item":"dot"},{"item":"blink"}]}]"#,
    );

    assert_eq!(
        info(&library, "scene"),
        utul::PictureInfo {
            size: size(4, 2),
            duration: utul::Ticks::new(6),
        }
    );
}

#[test]
fn a_tilemap_is_cells_times_cell_size_and_the_lcm_of_its_tiles() {
    let library = library(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛⬜"]},
           {"type":"timeline","name":"blink","frames":[{"item":"dot","duration":4}]},
           {"type":"tilemap","name":"field","tiles":[["dot","blink"],["blink","dot"]]}]"#,
    );

    assert_eq!(
        info(&library, "field"),
        utul::PictureInfo {
            size: size(4, 2),
            duration: utul::Ticks::new(4),
        }
    );
}

#[test]
fn an_effect_is_its_picture_unless_a_clip_sizes_it() {
    let library = library(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛⬜⬛","⬛⬜⬛"]},
           {"type":"effect","name":"same","item":"dot","ops":[]},
           {"type":"effect","name":"cut","item":"dot","ops":[{"op":"clip","x":0,"y":0,"width":1,"height":5}]}]"#,
    );

    assert_eq!(
        info(&library, "same"),
        utul::PictureInfo {
            size: size(3, 2),
            duration: utul::Ticks::new(1),
        }
    );
    assert_eq!(
        info(&library, "cut"),
        utul::PictureInfo {
            size: size(1, 5),
            duration: utul::Ticks::new(1),
        }
    );
}

#[test]
fn a_timeline_is_as_long_as_its_frames_are_held() {
    let library = library(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛⬜"]},
           {"type":"timeline","name":"blink","frames":[{"item":"dot","duration":2},{"item":"dot","duration":5}]}]"#,
    );

    assert_eq!(
        info(&library, "blink"),
        utul::PictureInfo {
            size: size(2, 1),
            duration: utul::Ticks::new(7),
        }
    );
}

#[test]
fn a_tint_is_the_picture_it_holds() {
    let library = library(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛⬜"]},
           {"type":"tint","name":"warm","item":"dot"}]"#,
    );

    assert_eq!(
        info(&library, "warm"),
        utul::PictureInfo {
            size: size(2, 1),
            duration: utul::Ticks::new(1),
        }
    );
}

#[test]
fn an_alias_stands_for_the_picture_it_names_where_a_reference_resolves_it() {
    let library = library(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛⬜"]},
           {"type":"alias","name":"also-dot","item":"dot"},
           {"type":"composition","name":"scene","width":2,"height":1,"placements":[{"item":"also-dot"}]}]"#,
    );

    assert_eq!(
        info(&library, "scene"),
        utul::PictureInfo {
            size: size(2, 1),
            duration: utul::Ticks::new(1),
        }
    );
    assert_eq!(
        info(&library, "also-dot"),
        utul::PictureInfo {
            size: size(2, 1),
            duration: utul::Ticks::new(1),
        },
        "an alias stands for the picture it names"
    );
}

#[test]
fn a_palette_and_a_rendering_have_no_picture_info() {
    let library = library(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛"]},
           {"type":"palette","name":"cats","colors":[]},
           {"type":"rendering","name":"main","item":"dot"},
           {"type":"alias","name":"also-cats","item":"cats"}]"#,
    );

    for item in ["cats", "main", "also-cats"] {
        assert_eq!(
            library.resolve_picture_info(&name("a.json", item)),
            None,
            "`{item}` is not a picture"
        );
    }
}

#[test]
fn an_empty_tilemap_is_empty_and_one_tick() {
    let library = library(
        "a.json",
        r#"[{"utul":"0.1"},{"type":"tilemap","name":"field","tiles":[]}]"#,
    );

    assert_eq!(
        info(&library, "field"),
        utul::PictureInfo {
            size: utul::Size::EMPTY,
            duration: utul::Ticks::new(1),
        }
    );
}

#[test]
fn an_empty_timeline_is_empty_and_no_tick() {
    let library = library(
        "a.json",
        r#"[{"utul":"0.1"},{"type":"timeline","name":"nothing","frames":[]}]"#,
    );

    assert_eq!(
        info(&library, "nothing"),
        utul::PictureInfo {
            size: utul::Size::EMPTY,
            duration: utul::Ticks::new(0),
        }
    );
}

#[test]
fn a_picture_of_another_document_is_measured_where_it_is() {
    let mut library = utul::Library::new();
    library
        .add(document(
            "common.json",
            r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":["⬛⬜⬛"]}]"#,
        ))
        .expect("the document is checked");
    library
        .add(document(
            "a.json",
            r#"[{"utul":"0.1"},
               {"type":"composition","name":"scene","width":1,"height":1,"placements":[{"item":"dot@common.json"}]}]"#,
        ))
        .expect("the document is checked");

    assert_eq!(
        info(&library, "scene"),
        utul::PictureInfo {
            size: size(1, 1),
            duration: utul::Ticks::new(1),
        }
    );
}

#[test]
fn a_document_or_a_name_that_is_not_there_has_no_picture_info() {
    let library = library(
        "a.json",
        r#"[{"utul":"0.1"},{"type":"sprite","name":"cat","pixels":["⬛"]}]"#,
    );

    assert_eq!(library.resolve_picture_info(&name("b.json", "cat")), None);
    assert_eq!(library.resolve_picture_info(&name("a.json", "dog")), None);
}
