//! A timeline: pictures shown one after another in time.

use crate::ItemName;
use crate::ItemRef;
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

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for TimelineFrame {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        crate::check_members(value, &["item", "start", "duration"])?;
        Ok(Self {
            item: value.to_member("item")?.required()?.try_into()?,
            start: match value.to_member("start")?.optional() {
                Some(start) => start.try_into()?,
                None => Ticks::new(0),
            },
            duration: match value.to_member("duration")?.optional() {
                Some(duration) => duration.try_into()?,
                None => Ticks::new(1),
            },
        })
    }
}

impl nojson::DisplayJson for TimelineFrame {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| {
            f.member("item", &self.item)?;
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

impl Timeline {
    /// Writes the timeline's members into `f`.
    pub fn fmt_members(&self, f: &mut nojson::JsonObjectFormatter<'_, '_, '_>) -> std::fmt::Result {
        f.member("name", &self.name)?;
        f.member("frames", &self.frames)?;
        Ok(())
    }
}

impl nojson::DisplayJson for Timeline {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.object(|f| self.fmt_members(f))
    }
}
