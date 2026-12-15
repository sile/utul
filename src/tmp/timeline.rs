//! A timeline: pictures shown one after another in time.

use crate::tmp::{DocumentPath, ItemName, ItemRef};
use crate::Ticks;

/// One picture a timeline shows, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineFrame {
    /// The picture to show.
    pub item: ItemRef,
    /// Where in the picture playback begins. It is lower than the picture.
    pub start: Ticks,
    /// How long the picture is shown. May be 0.
    pub duration: Ticks,
}

impl TimelineFrame {
    /// Reads a frame written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["item", "start", "duration"])?;
        let start = match value.to_member("start")?.optional() {
            Some(start) => start.try_into()?,
            None => Ticks::new(0),
        };
        let duration = match value.to_member("duration")?.optional() {
            Some(duration) => duration.try_into()?,
            None => Ticks::new(1),
        };
        Ok(Self {
            item: ItemRef::from_json_member(path, value, "item")?,
            start,
            duration,
        })
    }

    /// Writes the frame as it is written in the document at `path`.
    pub(crate) fn fmt_json_value(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonFormatter<'_, '_>,
    ) -> std::fmt::Result {
        f.object(|f| {
            self.item.fmt_json_member(path, f, "item")?;
            if self.start.get() != 0 {
                f.member("start", self.start)?;
            }
            if self.duration.get() != 1 {
                f.member("duration", self.duration)?;
            }
            Ok(())
        })
    }
}

/// Pictures shown one after another in time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timeline {
    /// The name the timeline is defined under.
    pub name: ItemName,
    /// The pictures shown, in order.
    pub frames: Vec<TimelineFrame>,
}

impl Timeline {
    /// Reads a timeline written in the document at `path`.
    pub(crate) fn from_json_value(
        path: &DocumentPath,
        value: nojson::RawJsonValue<'_, '_>,
    ) -> Result<Self, nojson::JsonParseError> {
        crate::check_members(value, &["type", "name", "frames"])?;
        Ok(Self {
            name: ItemName::from_json_member(path, value)?,
            frames: value
                .to_member("frames")?
                .required()?
                .to_array()?
                .map(|value| TimelineFrame::from_json_value(path, value))
                .collect::<Result<Vec<_>, _>>()?,
        })
    }

    /// Writes the timeline's members as they are written in the document at
    /// `path`.
    pub(crate) fn fmt_json_members(
        &self,
        path: &DocumentPath,
        f: &mut nojson::JsonObjectFormatter<'_, '_, '_>,
    ) -> std::fmt::Result {
        self.name.fmt_json_member(f)?;
        f.member(
            "frames",
            nojson::json(|f| {
                f.array(|f| {
                    for frame in &self.frames {
                        f.element(nojson::json(|f| frame.fmt_json_value(path, f)))?;
                    }
                    Ok(())
                })
            }),
        )
    }
}
