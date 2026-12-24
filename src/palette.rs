//! A palette: the colors the two kinds of cell take.

use alloc::{string::ToString, vec::Vec};

use crate::ClassName;
use crate::DocumentPath;
use crate::ItemName;
use crate::ItemRef;
use crate::Library;
use crate::Rgba;
use crate::Sprite;

/// One rule of a palette: which sprites it paints, and with what.
///
/// A rule with neither `tint` nor `class` matches every sprite. A rule sets
/// only the parts it holds: `ink`, `blank`, or both.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteColor {
    /// The tint a sprite must be inside to be painted.
    pub tint: Option<ItemRef>,
    /// The class a sprite must have to be painted.
    pub class: Option<ClassName>,
    /// The color of an ink cell.
    pub ink: Option<Rgba>,
    /// The color of a blank cell.
    pub blank: Option<Rgba>,
}

impl PaletteColor {
    /// Whether this rule paints `sprite`, which sits inside `tints`.
    ///
    /// The rule's `tint`, if it has one, is resolved through `library`
    /// before it is compared, so `red`, `red@shared.json` and an alias of
    /// `red` match the same tint. A rule with neither `tint` nor `class`
    /// matches every sprite; a rule with both needs both.
    ///
    /// Every reference is taken to have been checked by `library`:
    /// `Document::check` refuses a palette whose `tint` is not a tint, so a
    /// `tint` a rule names resolves here.
    pub fn matches(&self, library: &Library, sprite: &Sprite, tints: &[&ItemName]) -> bool {
        if let Some(reference) = &self.tint
            && !library
                .resolve(reference)
                .is_some_and(|item| tints.contains(&item.name()))
        {
            return false;
        }
        if let Some(class) = &self.class
            && !sprite.classes.contains(class)
        {
            return false;
        }
        true
    }

    /// `colors` with the parts this rule holds painted over.
    ///
    /// A rule sets only the parts it holds: an `ink` alone leaves `blank` as
    /// `colors` had it, and the other way round. A rule setting neither
    /// gives `colors` back unchanged.
    pub fn paint(&self, colors: crate::Colors) -> crate::Colors {
        crate::Colors {
            ink: self.ink.unwrap_or(colors.ink),
            blank: self.blank.unwrap_or(colors.blank),
        }
    }

    /// Reads a rule written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["tint", "class", "ink", "blank"])?;
        let mut tint = None;
        if let Some(member) = value.to_member("tint")?.optional() {
            tint = Some(ItemRef::from_json_value(path, member)?);
        }
        let mut class = None;
        if let Some(member) = value.to_member("class")?.optional() {
            class = Some(member.try_into()?);
        }
        Ok(Self {
            tint,
            class,
            ink: color_member(value, "ink")?,
            blank: color_member(value, "blank")?,
        })
    }

    /// Writes the rule as it is written in the document at `path`.
    pub(crate) fn fmt_json_value(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonFormatter<'_, '_>,
    ) -> core::fmt::Result {
        f.object(|f| {
            if let Some(tint) = &self.tint {
                tint.fmt_json_member(path, f, "tint")?;
            }
            if let Some(class) = &self.class {
                f.member("class", class)?;
            }
            if let Some(ink) = &self.ink {
                f.member("ink", ink.to_string())?;
            }
            if let Some(blank) = &self.blank {
                f.member("blank", blank.to_string())?;
            }
            Ok(())
        })
    }
}

/// Reads the color written under `name`, if the rule has one.
fn color_member(
    value: nojson::RawJsonValue<'_, '_>,
    name: &str,
) -> Result<Option<Rgba>, nojson::JsonParseError> {
    match value.to_member(name)?.optional() {
        None => Ok(None),
        Some(color) => {
            let text = color.to_unquoted_string_str()?;
            text.parse::<Rgba>()
                .map(Some)
                .map_err(|message| color.invalid(message))
        }
    }
}

/// What colors the two kinds of cell (ink and blank) take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    /// The name the palette is defined under.
    pub name: ItemName,
    /// The rules, in painting order: a later rule paints over an earlier one.
    pub colors: Vec<PaletteColor>,
}

impl Palette {
    /// Reads a palette written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "colors"])?;
        Ok(Self {
            name: ItemName::from_json_member(path, value)?,
            colors: value
                .to_member("colors")?
                .required()?
                .to_array()?
                .map(|value| PaletteColor::from_json_value(path, value))
                .collect::<Result<Vec<_>, _>>()?,
        })
    }

    /// Writes the palette's members as they are written in the document at
    /// `path`.
    pub(crate) fn fmt_json_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> core::fmt::Result {
        self.name.fmt_json_member(f)?;
        f.member(
            "colors",
            nojson::json(|f| {
                f.array(|f| {
                    for color in &self.colors {
                        f.element(nojson::json(|f| {
                            f.set_indent_size(0);
                            color.fmt_json_value(path, f)
                        }))?;
                    }
                    Ok(())
                })
            }),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::Colors;
    use crate::Document;
    use crate::DocumentPath;
    use crate::Item;
    use crate::Palette;
    use crate::Rgba;
    use alloc::format;

    use super::*;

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

    fn sprite(library: &Library, id: &ItemName) -> Sprite {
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

        let colors = cat.decide_colors(&library, &[p], &[]);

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

        let colors = cat.decide_colors(&library, &[p], &[]);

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

        assert_eq!(cat.decide_colors(&library, &[p], &[]).ink, red());
        assert_eq!(tail.decide_colors(&library, &[p], &[]), Colors::default());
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
            cat.decide_colors(&library, &[p], &[&night]),
            Colors::default()
        );
        // The class holds but the tint does not.
        assert_eq!(cat.decide_colors(&library, &[p], &[]), Colors::default());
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

        assert_eq!(cat.decide_colors(&library, &[p], &[&night]).ink, red());
        assert_eq!(
            cat.decide_colors(&library, &[p], &[&other]),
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

        let colors = cat.decide_colors(&library, &[p], &[&red_tint]);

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

        assert_eq!(cat.decide_colors(&library, &[p], &[&red_tint]).ink, blue());
        // `crimson` is not a tint of its own: put in by mistake, it matches
        // nothing, since the rule resolves to `red`.
        let alias = name("shared.json", "crimson");
        assert_eq!(
            cat.decide_colors(&library, &[p], &[&alias]),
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

        let colors = cat.decide_colors(&library, &[p], &[]);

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

        let colors = cat.decide_colors(&library, &[p], &[]);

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

        let colors = cat.decide_colors(&library, &[base, touch], &[]);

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

        assert_eq!(cat.decide_colors(&library, &[], &[]), Colors::default());
    }
}
