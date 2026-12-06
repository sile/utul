//! A timeline: pictures shown one after another in time.

use crate::ItemName;
use crate::ItemRef;

/// One picture a timeline shows, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineFrame {
    /// The picture to show.
    pub item: ItemRef,
    /// Where in the picture playback begins, in units. It is lower than the
    /// length of the picture.
    pub start: u32,
    /// How long the picture is shown, in units. May be 0.
    pub duration: u32,
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for TimelineFrame {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["item", "start", "duration"])?;
        Ok(Self {
            item: value.to_member("item")?.required()?.try_into()?,
            start: match value.to_member("start")?.optional() {
                Some(start) => start.try_into()?,
                None => 0,
            },
            duration: match value.to_member("duration")?.optional() {
                Some(duration) => duration.try_into()?,
                None => 1,
            },
        })
    }
}

impl nojson::DisplayJson for TimelineFrame {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| {
            f.member("item", &self.item)?;
            if self.start != 0 {
                f.member("start", self.start)?;
            }
            if self.duration != 1 {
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

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Timeline {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["type", "name", "frames"])?;
        Ok(Self {
            name: value.to_member("name")?.required()?.try_into()?,
            frames: value.to_member("frames")?.required()?.try_into()?,
        })
    }
}

impl nojson::DisplayJson for Timeline {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| {
            f.member("name", &self.name)?;
            f.member("frames", &self.frames)?;
            Ok(())
        })
    }
}
