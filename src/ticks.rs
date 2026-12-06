//! How much time a picture takes.

/// A count of ticks.
///
/// A picture says its length in ticks: how many ticks one turn of it takes.
/// How many ticks make one second is decided by the `timescale` of the
/// `rendering` that draws it, so a tick is a plain count by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ticks(u32);

impl Ticks {
    /// Makes a tick count from `ticks`.
    pub const fn new(ticks: u32) -> Self {
        Self(ticks)
    }

    /// The count.
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Ticks {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        Ok(Self(value.try_into()?))
    }
}

impl nojson::DisplayJson for Ticks {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> std::fmt::Result {
        f.value(self.0)
    }
}
