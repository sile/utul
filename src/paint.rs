//! What colours paint a sprite's cells under a palette.

use crate::Colors;
use crate::ItemName;
use crate::ItemRef;
use crate::Library;
use crate::Palette;
use crate::PaletteColor;
use crate::SpriteItem;

/// The colours a sprite's two kinds of cell take under `palettes`.
///
/// The rules of `palettes` are applied top to bottom, each painting the
/// sprites it matches, and a rule sets only the parts it holds: an `ink`
/// alone leaves `blank` as the rules before it left it, and the other way
/// round. A sprite no rule matches keeps the colours a painting starts
/// from, [`Colors::default`].
///
/// `tints` are the tints the sprite sits inside: every rule's `tint` is
/// resolved through `library` before it is compared, as `Library::resolve`
/// gives it, so `red`, `red@shared.json` and an alias of `red` match the
/// same tint. A rule with no `tint` or `class` matches every sprite; a rule
/// with both matches only a sprite inside that tint and carrying that class.
///
/// Every reference is taken to have been checked by `library`:
/// `Document::check` refuses a palette whose `tint` is not a tint, so a
/// `tint` a rule names resolves here.
pub(crate) fn colors_for(
    library: &Library,
    palettes: &[&Palette],
    sprite: &SpriteItem,
    tints: &[&ItemName],
) -> Colors {
    let mut colors = Colors::default();
    for palette in palettes {
        for rule in &palette.colors {
            if matches_rule(library, rule, sprite, tints) {
                if let Some(ink) = rule.ink {
                    colors.ink = ink;
                }
                if let Some(blank) = rule.blank {
                    colors.blank = blank;
                }
            }
        }
    }
    colors
}

/// Whether `rule` paints `sprite`, which sits inside `tints`.
fn matches_rule(
    library: &Library,
    rule: &PaletteColor,
    sprite: &SpriteItem,
    tints: &[&ItemName],
) -> bool {
    let tint = match &rule.tint {
        None => true,
        Some(reference) => in_tint(library, reference, tints),
    };
    let class = match &rule.class {
        None => true,
        Some(class) => sprite.classes.contains(class),
    };
    tint && class
}

/// `tints` with the tint `reference` resolves to added.
///
/// The item the reference resolves to is added, so a tint named by an alias
/// adds the item at the end of its chain, the same as one named by its own
/// name: two names for one tint leave one tint in the list.
pub(crate) fn with_tint(library: &Library, tints: &[ItemName], reference: &ItemRef) -> Vec<ItemName> {
    let mut tints = tints.to_vec();
    if let Some(item) = library.resolve(reference) {
        push_tint(&mut tints, item.name());
    }
    tints
}

/// Adds `tint` to `tints` unless it is already there.
fn push_tint(tints: &mut Vec<ItemName>, tint: &ItemName) {
    if !tints.contains(tint) {
        tints.push(tint.clone());
    }
}

/// Whether `tints` holds the tint `reference` resolves to.
fn in_tint(library: &Library, reference: &ItemRef, tints: &[&ItemName]) -> bool {
    let Some(item) = library.resolve(reference) else {
        return false;
    };
    let name = item.name();
    tints.contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Document;
    use crate::DocumentPath;
    use crate::Item;
    use crate::Rgba;

    fn path(text: &str) -> DocumentPath {
        DocumentPath::new(text).expect("the test path is a path")
    }

    fn document(name: &str, items: &str) -> Document {
        let text = format!(r#"[{{"utul":"0.1"}},{items}]"#);
        Document::parse(path(name), &text).expect("the test document is valid")
    }

    fn library(documents: &[(&str, &str)]) -> Library {
        let mut library = Library::new();
        for (name, items) in documents {
            library
                .add(document(name, items))
                .expect("the document is checked");
        }
        library
    }

    fn sprite(library: &Library, id: &ItemName) -> SpriteItem {
        match library.get_item(id).expect("the sprite is there") {
            Item::Sprite(sprite) => sprite.clone(),
            item => panic!("`{id}` is a sprite, not {:?}", item.kind()),
        }
    }

    fn palette<'a>(library: &'a Library, id: &ItemName) -> &'a Palette {
        match library.get_item(id).expect("the palette is there") {
            Item::Palette(palette) => palette,
            item => panic!("`{id}` is a palette, not {:?}", item.kind()),
        }
    }

    fn name(document: &str, local_name: &str) -> ItemName {
        ItemName::new(path(document), local_name).expect("the test name has no `@`")
    }

    fn red() -> Rgba {
        "#ff0000".parse().expect("red is a color")
    }

    fn blue() -> Rgba {
        "#0000ff".parse().expect("blue is a color")
    }

    fn black() -> Rgba {
        "#000000".parse().expect("black is a color")
    }

    #[test]
    fn a_rule_without_a_tint_or_class_paints_every_sprite() {
        let library = library(&[(
            "a.json",
            r##"{
                "type":"sprite","name":"cat","pixels":["⬛"]
            },
            {
                "type":"palette","name":"p","colors":[{"ink":"#ff0000"}]
            }"##,
        )]);
        let cat = sprite(&library, &name("a.json", "cat"));
        let p = palette(&library, &name("a.json", "p"));

        let colors = colors_for(&library, &[p], &cat, &[]);

        assert_eq!(colors.ink, red());
        assert_eq!(colors.blank, Colors::default().blank);
    }

    #[test]
    fn a_sprite_no_rule_matches_keeps_the_colors_a_painting_starts_from() {
        let library = library(&[(
            "a.json",
            r##"{
                "type":"sprite","name":"cat","pixels":["⬛"]
            },
            {
                "type":"palette","name":"p","colors":[{"class":"body","ink":"#ff0000"}]
            }"##,
        )]);
        let cat = sprite(&library, &name("a.json", "cat"));
        let p = palette(&library, &name("a.json", "p"));

        let colors = colors_for(&library, &[p], &cat, &[]);

        assert_eq!(colors, Colors::default());
    }

    #[test]
    fn a_rule_matches_a_class_the_sprite_carries() {
        let library = library(&[(
            "a.json",
            r##"{
                "type":"sprite","name":"cat","classes":["body"],"pixels":["⬛"]
            },
            {
                "type":"sprite","name":"tail","classes":["tail"],"pixels":["⬛"]
            },
            {
                "type":"palette","name":"p","colors":[{"class":"body","ink":"#ff0000"}]
            }"##,
        )]);
        let p = palette(&library, &name("a.json", "p"));
        let cat = sprite(&library, &name("a.json", "cat"));
        let tail = sprite(&library, &name("a.json", "tail"));

        assert_eq!(colors_for(&library, &[p], &cat, &[]).ink, red());
        assert_eq!(colors_for(&library, &[p], &tail, &[]), Colors::default());
    }

    #[test]
    fn a_rule_with_tint_and_class_needs_both() {
        let library = library(&[(
            "a.json",
            r##"{
                "type":"sprite","name":"cat","classes":["body"],"pixels":["⬛"]
            },
            {
                "type":"tint","name":"night","item":"cat"
            },
            {
                "type":"palette","name":"p",
                "colors":[{"tint":"night","class":"tail","ink":"#ff0000"}]
            }"##,
        )]);
        let p = palette(&library, &name("a.json", "p"));
        let cat = sprite(&library, &name("a.json", "cat"));
        let night = name("a.json", "night");

        // The tint holds but the class does not.
        assert_eq!(
            colors_for(&library, &[p], &cat, &[&night]),
            Colors::default()
        );
        // The class holds but the tint does not.
        assert_eq!(colors_for(&library, &[p], &cat, &[]), Colors::default());
    }

    #[test]
    fn a_tint_rule_matches_only_the_tint_it_names() {
        let library = library(&[(
            "a.json",
            r##"{
                "type":"sprite","name":"cat","pixels":["⬛"]
            },
            {
                "type":"tint","name":"night","item":"cat"
            },
            {
                "type":"tint","name":"red","item":"cat"
            },
            {
                "type":"palette","name":"p","colors":[{"tint":"night","ink":"#ff0000"}]
            }"##,
        )]);
        let p = palette(&library, &name("a.json", "p"));
        let cat = sprite(&library, &name("a.json", "cat"));
        let night = name("a.json", "night");
        let other = name("a.json", "red");

        assert_eq!(colors_for(&library, &[p], &cat, &[&night]).ink, red());
        assert_eq!(
            colors_for(&library, &[p], &cat, &[&other]),
            Colors::default()
        );
    }

    #[test]
    fn a_tint_in_another_document_matches_by_the_item_it_reaches() {
        let library = library(&[
            (
                "shared.json",
                r##"{
                    "type":"sprite","name":"cat","pixels":["⬛"]
                },
                {
                    "type":"tint","name":"red","item":"cat"
                }"##,
            ),
            (
                "main.json",
                r##"{
                    "type":"palette","name":"p",
                    "colors":[{"tint":"red@shared.json","ink":"#ff0000"}]
                }"##,
            ),
        ]);
        let p = palette(&library, &name("main.json", "p"));
        let cat = sprite(&library, &name("shared.json", "cat"));
        let red_tint = name("shared.json", "red");

        let colors = colors_for(&library, &[p], &cat, &[&red_tint]);

        assert_eq!(colors.ink, red());
    }

    #[test]
    fn a_tint_named_through_an_alias_matches_the_same_tint() {
        let library = library(&[
            (
                "shared.json",
                r##"{
                    "type":"sprite","name":"cat","pixels":["⬛"]
                },
                {
                    "type":"tint","name":"red","item":"cat"
                },
                {
                    "type":"alias","name":"crimson","item":"red"
                }"##,
            ),
            (
                "main.json",
                r##"{
                    "type":"palette","name":"p",
                    "colors":[{"tint":"crimson@shared.json","ink":"#0000ff"}]
                }"##,
            ),
        ]);
        let p = palette(&library, &name("main.json", "p"));
        let cat = sprite(&library, &name("shared.json", "cat"));
        // `tints` holds the item a tint resolves to, so the alias is the
        // tint `crimson` resolves to, which is `red`.
        let red_tint = name("shared.json", "red");

        assert_eq!(colors_for(&library, &[p], &cat, &[&red_tint]).ink, blue());
        // `crimson` is not a tint of its own: put in by mistake, it matches
        // nothing, since the rule resolves to `red`.
        let alias = name("shared.json", "crimson");
        assert_eq!(
            colors_for(&library, &[p], &cat, &[&alias]),
            Colors::default()
        );
    }

    #[test]
    fn a_later_rule_paints_over_an_earlier_one_only_in_the_part_it_sets() {
        let library = library(&[(
            "a.json",
            r##"{
                "type":"sprite","name":"cat","pixels":["⬛"]
            },
            {
                "type":"palette","name":"p","colors":[
                    {"ink":"#ff0000","blank":"#0000ff"},
                    {"ink":"#000000"}
                ]
            }"##,
        )]);
        let p = palette(&library, &name("a.json", "p"));
        let cat = sprite(&library, &name("a.json", "cat"));

        let colors = colors_for(&library, &[p], &cat, &[]);

        assert_eq!(colors.ink, black());
        assert_eq!(colors.blank, blue());
    }

    #[test]
    fn a_rule_setting_nothing_sets_nothing() {
        let library = library(&[(
            "a.json",
            r##"{
                "type":"sprite","name":"cat","pixels":["⬛"]
            },
            {
                "type":"palette","name":"p","colors":[
                    {"ink":"#ff0000"},
                    {}
                ]
            }"##,
        )]);
        let p = palette(&library, &name("a.json", "p"));
        let cat = sprite(&library, &name("a.json", "cat"));

        let colors = colors_for(&library, &[p], &cat, &[]);

        assert_eq!(
            colors,
            Colors {
                ink: red(),
                blank: Colors::default().blank
            }
        );
    }

    #[test]
    fn palettes_are_laid_end_to_end_in_the_order_given() {
        let library = library(&[(
            "a.json",
            r##"{
                "type":"sprite","name":"cat","pixels":["⬛"]
            },
            {
                "type":"palette","name":"base",
                "colors":[{"ink":"#000000","blank":"#0000ff"}]
            },
            {
                "type":"palette","name":"touch",
                "colors":[{"ink":"#ff0000"}]
            }"##,
        )]);
        let cat = sprite(&library, &name("a.json", "cat"));
        let base = palette(&library, &name("a.json", "base"));
        let touch = palette(&library, &name("a.json", "touch"));

        let colors = colors_for(&library, &[base, touch], &cat, &[]);

        assert_eq!(colors.ink, red());
        assert_eq!(colors.blank, blue());
    }

    #[test]
    fn no_palette_leaves_the_colors_a_painting_starts_from() {
        let library = library(&[(
            "a.json",
            r##"{
                "type":"sprite","name":"cat","pixels":["⬛"]
            }"##,
        )]);
        let cat = sprite(&library, &name("a.json", "cat"));

        assert_eq!(colors_for(&library, &[], &cat, &[]), Colors::default());
    }
}
