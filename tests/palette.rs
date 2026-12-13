fn parse(text: &str) -> nojson::RawJsonOwned {
    nojson::RawJsonOwned::parse(text).expect("the test document is valid JSON")
}

fn rgb(r: u8, g: u8, b: u8, a: u8) -> utul::Rgba {
    utul::Rgba { r, g, b, a }
}

#[test]
fn a_palette_lists_the_colors_it_paints() {
    let json = parse(
        r##"{"name": "warm", "colors": [{"tint": "red", "ink": "#cc3333"}, {"class": "body", "ink": "#ff8800", "blank": "#ffffff00"}]}"##,
    );
    let palette = utul::Palette::try_from(json.value()).expect("the palette is valid");

    assert_eq!(palette.name.as_str(), "warm");
    assert_eq!(palette.colors.len(), 2);
    assert_eq!(
        palette.colors[0]
            .tint
            .as_ref()
            .expect("it has a tint")
            .name()
            .as_str(),
        "red"
    );
    assert!(
        palette.colors[0]
            .tint
            .as_ref()
            .expect("it has a tint")
            .path()
            .is_none()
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
    let json = parse(r##"{"name": "p", "colors": [{"tint": "red@other.json"}]}"##);
    let palette = utul::Palette::try_from(json.value()).expect("the palette is valid");
    let tint = palette.colors[0].tint.as_ref().expect("it has a tint");

    assert_eq!(tint.name().as_str(), "red");
    assert_eq!(
        tint.path().expect("it names another document").as_str(),
        "other.json"
    );
}

#[test]
fn a_rule_may_set_nothing_at_all() {
    let json = parse(r##"{"name": "p", "colors": [{}]}"##);
    let palette = utul::Palette::try_from(json.value()).expect("a rule sets nothing");
    let rule = &palette.colors[0];

    assert!(rule.tint.is_none());
    assert!(rule.class.is_none());
    assert!(rule.ink.is_none());
    assert!(rule.blank.is_none());
}

#[test]
fn an_empty_colors_is_allowed() {
    let json = parse(r##"{"name": "p", "colors": []}"##);
    let palette = utul::Palette::try_from(json.value()).expect("there is no rule");

    assert!(palette.colors.is_empty());
}

#[test]
fn name_and_colors_are_required() {
    for text in [r##"{"colors": []}"##, r##"{"name": "p"}"##] {
        let json = parse(text);
        utul::Palette::try_from(json.value()).expect_err("a member is missing");
    }
}

#[test]
fn a_palette_may_not_hold_a_member_it_does_not_define() {
    let json = parse(r##"{"name": "p", "colors": [], "default": "#000000"}"##);
    utul::Palette::try_from(json.value()).expect_err("a palette has no `default` of its own");
}

#[test]
fn a_rule_may_not_hold_a_member_it_does_not_define() {
    let json = parse(r##"{"name": "p", "colors": [{"ink": "#000000", "all": true}]}"##);
    utul::Palette::try_from(json.value()).expect_err("a rule has no `all`");
}

#[test]
fn an_ink_that_is_not_a_color_is_an_error() {
    for text in [
        r##"{"name": "p", "colors": [{"ink": "#c33"}]}"##,
        r##"{"name": "p", "colors": [{"blank": "333"}]}"##,
        r##"{"name": "p", "colors": [{"ink": 333}]}"##,
    ] {
        let json = parse(text);
        utul::Palette::try_from(json.value()).expect_err("the color is not a color");
    }
}

#[test]
fn a_palette_is_written_back_as_it_was_read() {
    for text in [
        r##"{"name":"p","colors":[]}"##,
        r##"{"name":"p","colors":[{"tint":"red","ink":"#cc3333"}]}"##,
        r##"{"name":"p","colors":[{"tint":"red@other.json"}]}"##,
        r##"{"name":"p","colors":[{"class":"body","blank":"#ffffff00"}]}"##,
        r##"{"name":"p","colors":[{"tint":"red","class":"body","ink":"#000000","blank":"#00000000"}]}"##,
    ] {
        let json = parse(text);
        let palette = utul::Palette::try_from(json.value()).expect("the palette is valid");

        assert_eq!(nojson::json(|f| f.value(&palette)).to_string(), text);
    }
}
