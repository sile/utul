//! A sprite: a grid of ink and blank cells.

use std::collections::BTreeSet;

use crate::ClassName;
use crate::Sprite;
use crate::SpriteLine;
use crate::SpritePixels;
use crate::tmp::{DocumentPath, ItemName};

/// One sprite of a document, with its name carrying the document it is
/// written in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpriteItem {
    /// The name the sprite is defined under.
    pub name: ItemName,
    /// The classes the sprite carries. The order carries no meaning.
    pub classes: BTreeSet<ClassName>,
    /// The sprite's rows.
    pub pixels: SpritePixels,
}

impl SpriteItem {
    /// Reads a sprite written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "classes", "pixels"])?;
        let name = ItemName::from_json_member(path, value)?;
        let classes: BTreeSet<ClassName> = match value.to_member("classes")?.optional() {
            Some(member) => member.try_into()?,
            None => BTreeSet::new(),
        };
        let pixels = value.to_member("pixels")?.required()?.try_into()?;
        Ok(Self {
            name,
            classes,
            pixels,
        })
    }

    /// Writes the sprite's members as they are written in the document at
    /// `path`.
    pub(crate) fn fmt_members(
        &self,
        _path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> std::fmt::Result {
        self.name.fmt_json_member(f)?;
        if !self.classes.is_empty() {
            f.member("classes", &self.classes)?;
        }
        f.member("pixels", &self.pixels)?;
        Ok(())
    }

    /// The size of the sprite: the size of its grid.
    pub fn size(&self) -> crate::Size {
        self.pixels.size()
    }

    /// The sprite as the shape moved out of `src/tmp/` holds it.
    pub fn to_sprite(&self) -> Sprite {
        Sprite {
            name: crate::ItemName::new(self.name.local_name())
                .expect("a name in an item never contains `@`"),
            classes: self.classes.clone(),
            pixels: SpritePixels::new(
                self.pixels
                    .lines()
                    .iter()
                    .map(|line| SpriteLine::new(line.pixels().to_vec()))
                    .collect(),
            )
            .expect("the rows of a sprite are one length"),
        }
    }
}
