fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn document(at: &str, text: &str) -> utul::Document {
    utul::Document::parse(path(at), text).expect("the test document is valid")
}

fn workspace(at: &str, text: &str) -> utul::Workspace {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(document(at, text))
        .expect("the document is checked");
    workspace
}

fn name(at: &str, text: &str) -> utul::ItemName {
    utul::ItemName::new(path(at), text).expect("the test name is a name")
}

fn info(workspace: &utul::Workspace, item: &str) -> utul::PictureInfo {
    workspace
        .get_picture_info(&name("a.json", item))
        .unwrap_or_else(|| panic!("`{item}` is a picture"))
}

fn size(width: u32, height: u32) -> utul::Size {
    utul::Size::new(width, height)
}

#[test]
fn a_sprite_is_its_grid_and_one_tick() {
    let workspace = workspace(
        "a.json",
        r#"[{"utul":"0.1"},{"type":"sprite","name":"cat","pixels":["⬛⬜⬛","⬜⬛⬜"]}]"#,
    );

    assert_eq!(
        info(&workspace, "cat"),
        utul::PictureInfo {
            size: size(3, 2),
            duration: utul::Ticks::new(1),
        }
    );
}

#[test]
fn a_composition_is_its_canvas_and_the_lcm_of_its_pictures() {
    let workspace = workspace(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛"]},
           {"type":"timeline","name":"blink","frames":[{"item":"dot","duration":3},{"item":"dot","duration":3}]},
           {"type":"composition","name":"scene","width":4,"height":2,"placements":[{"item":"dot"},{"item":"blink"}]}]"#,
    );

    assert_eq!(
        info(&workspace, "scene"),
        utul::PictureInfo {
            size: size(4, 2),
            duration: utul::Ticks::new(6),
        }
    );
}

#[test]
fn a_tilemap_is_cells_times_cell_size_and_the_lcm_of_its_tiles() {
    let workspace = workspace(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛⬜"]},
           {"type":"timeline","name":"blink","frames":[{"item":"dot","duration":4}]},
           {"type":"tilemap","name":"field","tiles":[["dot","blink"],["blink","dot"]]}]"#,
    );

    assert_eq!(
        info(&workspace, "field"),
        utul::PictureInfo {
            size: size(4, 2),
            duration: utul::Ticks::new(4),
        }
    );
}

#[test]
fn a_transformation_is_its_picture_unless_a_clip_sizes_it() {
    let workspace = workspace(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛⬜⬛","⬛⬜⬛"]},
           {"type":"transformation","name":"same","item":"dot","ops":[]},
           {"type":"transformation","name":"cut","item":"dot","ops":[{"op":"clip","x":0,"y":0,"width":1,"height":5}]}]"#,
    );

    assert_eq!(
        info(&workspace, "same"),
        utul::PictureInfo {
            size: size(3, 2),
            duration: utul::Ticks::new(1),
        }
    );
    assert_eq!(
        info(&workspace, "cut"),
        utul::PictureInfo {
            size: size(1, 5),
            duration: utul::Ticks::new(1),
        }
    );
}

#[test]
fn a_timeline_is_as_long_as_its_frames_are_held() {
    let workspace = workspace(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛⬜"]},
           {"type":"timeline","name":"blink","frames":[{"item":"dot","duration":2},{"item":"dot","duration":5}]}]"#,
    );

    assert_eq!(
        info(&workspace, "blink"),
        utul::PictureInfo {
            size: size(2, 1),
            duration: utul::Ticks::new(7),
        }
    );
}

#[test]
fn a_tint_and_an_alias_are_the_picture_they_hold() {
    let workspace = workspace(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛⬜"]},
           {"type":"tint","name":"warm","item":"dot"},
           {"type":"alias","name":"also-dot","item":"dot"}]"#,
    );

    let expected = utul::PictureInfo {
        size: size(2, 1),
        duration: utul::Ticks::new(1),
    };
    assert_eq!(info(&workspace, "warm"), expected);
    assert_eq!(info(&workspace, "also-dot"), expected);
}

#[test]
fn a_palette_and_a_rendering_have_no_picture_info() {
    let workspace = workspace(
        "a.json",
        r#"[{"utul":"0.1"},
           {"type":"sprite","name":"dot","pixels":["⬛"]},
           {"type":"palette","name":"cats","colors":[]},
           {"type":"rendering","name":"main","item":"dot"},
           {"type":"alias","name":"also-cats","item":"cats"}]"#,
    );

    for item in ["cats", "main", "also-cats"] {
        assert_eq!(
            workspace.get_picture_info(&name("a.json", item)),
            None,
            "`{item}` is not a picture"
        );
    }
}

#[test]
fn an_empty_tilemap_is_empty_and_one_tick() {
    let workspace = workspace(
        "a.json",
        r#"[{"utul":"0.1"},{"type":"tilemap","name":"field","tiles":[]}]"#,
    );

    assert_eq!(
        info(&workspace, "field"),
        utul::PictureInfo {
            size: utul::Size::EMPTY,
            duration: utul::Ticks::new(1),
        }
    );
}

#[test]
fn an_empty_timeline_is_empty_and_no_tick() {
    let workspace = workspace(
        "a.json",
        r#"[{"utul":"0.1"},{"type":"timeline","name":"nothing","frames":[]}]"#,
    );

    assert_eq!(
        info(&workspace, "nothing"),
        utul::PictureInfo {
            size: utul::Size::EMPTY,
            duration: utul::Ticks::new(0),
        }
    );
}

#[test]
fn a_picture_of_another_document_is_measured_where_it_is() {
    let mut workspace = utul::Workspace::new();
    workspace
        .add(document(
            "common.json",
            r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":["⬛⬜⬛"]}]"#,
        ))
        .expect("the document is checked");
    workspace
        .add(document(
            "a.json",
            r#"[{"utul":"0.1"},
               {"type":"composition","name":"scene","width":1,"height":1,"placements":[{"item":"dot@common.json"}]}]"#,
        ))
        .expect("the document is checked");

    assert_eq!(
        info(&workspace, "scene"),
        utul::PictureInfo {
            size: size(1, 1),
            duration: utul::Ticks::new(1),
        }
    );
}

#[test]
fn a_document_or_a_name_that_is_not_there_has_no_picture_info() {
    let workspace = workspace(
        "a.json",
        r#"[{"utul":"0.1"},{"type":"sprite","name":"cat","pixels":["⬛"]}]"#,
    );

    assert_eq!(
        workspace.get_picture_info(&name("b.json", "cat")),
        None
    );
    assert_eq!(
        workspace.get_picture_info(&name("a.json", "dog")),
        None
    );
}
