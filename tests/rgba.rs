#[test]
fn a_color_is_read_from_six_hex_digits() {
    let color = "#cc3333".parse::<utul::Rgba>().expect("the color is valid");

    assert_eq!(
        color,
        utul::Rgba {
            r: 0xcc,
            g: 0x33,
            b: 0x33,
            a: 255
        }
    );
}

#[test]
fn a_color_with_eight_digits_takes_its_alpha() {
    let color = "#cc333300"
        .parse::<utul::Rgba>()
        .expect("the color is valid");

    assert_eq!(color.a, 0);
    assert_eq!(color.r, 0xcc);
}

#[test]
fn a_color_may_be_written_in_capital_letters() {
    let color = "#CC3333".parse::<utul::Rgba>().expect("the color is valid");

    assert_eq!(color.r, 0xcc);
}

#[test]
fn an_opaque_color_is_written_with_six_digits() {
    let color = utul::Rgba {
        r: 0xcc,
        g: 0x33,
        b: 0x33,
        a: 255,
    };

    assert_eq!(color.to_string(), "#cc3333");
}

#[test]
fn a_transparent_color_is_written_with_eight_digits() {
    let color = utul::Rgba {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    };

    assert_eq!(color.to_string(), "#00000000");
}

#[test]
fn a_color_written_without_a_hash_is_refused() {
    "cc3333"
        .parse::<utul::Rgba>()
        .expect_err("a color starts with `#`");
}

#[test]
fn a_color_with_the_wrong_number_of_digits_is_refused() {
    for text in ["#c33", "#cc333", "#cc3333ff00", "#"] {
        text.parse::<utul::Rgba>()
            .expect_err("a color has 6 or 8 digits");
    }
}

#[test]
fn a_digit_that_is_not_hex_is_refused() {
    "#cc333g"
        .parse::<utul::Rgba>()
        .expect_err("`g` is not a hex digit");
}
