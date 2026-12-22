fn path(text: &str) -> utul::DocumentPath {
    utul::DocumentPath::new(text).expect("the test path is a path")
}

fn parse(text: &str) -> utul::Document {
    let text = format!("[{{\"utul\":\"0.1\"}},{text}]");
    utul::Document::parse(path("a.json"), &text).expect("the test document is valid JSON")
}

fn palette(text: &str) -> utul::Palette {
    let document = parse(&format!(r#"{{"type":"palette",{text}}}"#));
    let utul::Item::Palette(palette) = document.items()[0].clone() else {
        panic!("the item is a palette")
    };
    palette
}

fn rgb(r: u8, g: u8, b: u8, a: u8) -> utul::Rgba {
    utul::Rgba { r, g, b, a }
}

#[test]
fn a_palette_lists_the_colors_it_paints() {
    let palette = palette(
        r##""name": "warm", "colors": [{"tint": "red", "ink": "#cc3333"}, {"class": "body", "ink": "#ff8800", "blank": "#ffffff00"}]"##,
    );

    assert_eq!(palette.name.local_name(), "warm");
    assert_eq!(palette.colors.len(), 2);
    assert_eq!(
        palette.colors[0]
            .tint
            .as_ref()
            .expect("it has a tint")
            .name()
            .local_name(),
        "red"
    );
    assert_eq!(
        palette.colors[0]
            .tint
            .as_ref()
            .expect("it has a tint")
            .path()
            .as_str(),
        "a.json"
    );
    assert!(palette.colors[0].class.is_none());
    assert_eq!(palette.colors[0].ink, Some(rgb(0xcc, 0x33, 0x33, 255)));
    assert!(palette.colors[0].blank.is_none());
    assert!(palette.colors[1].tint.is_none());
    assert_eq!(
        palette.colors[1]
            .class
            .as_ref()
            .expect("it has a class")
            .as_str(),
        "body"
    );
    assert_eq!(palette.colors[1].blank, Some(rgb(255, 255, 255, 0)));
}

#[test]
fn a_tint_may_be_in_another_document() {
    let palette = palette(r#""name": "p", "colors": [{"tint": "red@other.json"}]"#);
    let tint = palette.colors[0].tint.as_ref().expect("it has a tint");

    assert_eq!(tint.name().local_name(), "red");
    assert_eq!(tint.path().as_str(), "other.json");
}

#[test]
fn a_rule_may_set_nothing_at_all() {
    let palette = palette(r#""name": "p", "colors": [{}]"#);
    let rule = &palette.colors[0];

    assert!(rule.tint.is_none());
    assert!(rule.class.is_none());
    assert!(rule.ink.is_none());
    assert!(rule.blank.is_none());
}

#[test]
fn an_empty_colors_is_allowed() {
    let palette = palette(r#""name": "p", "colors": []"#);

    assert!(palette.colors.is_empty());
}

#[test]
fn name_and_colors_are_required() {
    for text in [
        r#"[{"utul":"0.1"},{"type":"palette","colors": []}]"#,
        r#"[{"utul":"0.1"},{"type":"palette","name": "p"}]"#,
    ] {
        utul::Document::parse(path("a.json"), text).expect_err("a member is missing");
    }
}

#[test]
fn a_palette_may_not_hold_a_member_it_does_not_define() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"palette\",\"name\": \"p\", \"colors\": [], \"default\": \"#000000\"}}]"
    );
    utul::Document::parse(path("a.json"), &text)
        .expect_err("a palette has no `default` of its own");
}

#[test]
fn a_rule_may_not_hold_a_member_it_does_not_define() {
    let text = format!(
        "[{{\"utul\":\"0.1\"}},{{\"type\":\"palette\",\"name\": \"p\", \"colors\": [{{\"ink\": \"#000000\", \"all\": true}}]}}]"
    );
    utul::Document::parse(path("a.json"), &text).expect_err("a rule has no `all`");
}

#[test]
fn an_ink_that_is_not_a_color_is_an_error() {
    for text in [
        r##"[{"utul":"0.1"},{"type":"palette","name": "p", "colors": [{"ink": "#c33"}]}]"##,
        r#"[{"utul":"0.1"},{"type":"palette","name": "p", "colors": [{"blank": "333"}]}]"#,
        r#"[{"utul":"0.1"},{"type":"palette","name": "p", "colors": [{"ink": 333}]}]"#,
    ] {
        utul::Document::parse(path("a.json"), text).expect_err("the color is not a color");
    }
}

#[test]
fn a_palette_is_written_back_as_it_was_read() {
    for text in [
        r#"[{"utul":"0.1"},{"type":"palette","name":"p","colors":[]}]"#,
        r##"[{"utul":"0.1"},{"type":"palette","name":"p","colors":[{"tint":"red","ink":"#cc3333"}]}]"##,
        r#"[{"utul":"0.1"},{"type":"palette","name":"p","colors":[{"tint":"red@other.json"}]}]"#,
        r##"[{"utul":"0.1"},{"type":"palette","name":"p","colors":[{"class":"body","blank":"#ffffff00"}]}]"##,
        r##"[{"utul":"0.1"},{"type":"palette","name":"p","colors":[{"tint":"red","class":"body","ink":"#000000","blank":"#00000000"}]}]"##,
    ] {
        let document = utul::Document::parse(path("a.json"), text).expect("the palette is valid");

        assert_eq!(nojson::json(|f| f.value(&document)).to_string(), text);
    }
}

#[test]
fn a_palette_writes_each_rule_on_one_line() {
    let text = r##"[{"utul":"0.1"},{"type":"palette","name":"p","colors":[{"tint":"red","ink":"#cc3333"},{"class":"body","ink":"#ff8800","blank":"#ffffff00"}]}]"##;
    let document = utul::Document::parse(path("a.json"), text).expect("the palette is valid");

    let written = nojson::json(|f| {
        f.set_indent_size(2);
        f.set_spacing(true);
        f.value(&document)
    })
    .to_string();
    assert_eq!(
        written,
        "[\n  { \"utul\": \"0.1\" },\n  {\n    \"type\": \"palette\",\n    \"name\": \"p\",\n    \"colors\": [\n      { \"tint\": \"red\", \"ink\": \"#cc3333\" },\n      { \"class\": \"body\", \"ink\": \"#ff8800\", \"blank\": \"#ffffff00\" }\n    ]\n  }\n]"
    );
    let reread = utul::Document::parse(path("a.json"), &written).expect("the item is still valid");
    assert_eq!(reread, document);
}
