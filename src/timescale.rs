//! How many ticks make one second.

use core::num::NonZeroU16;

/// A count of ticks per second.
///
/// The `timescale` of a `rendering` says how many ticks make one second. It
/// is never 0: a tick would take no time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Timescale(NonZeroU16);

impl Timescale {
    /// Makes a timescale from `ticks_per_second`, or returns `None` if it is
    /// 0.
    pub const fn new(ticks_per_second: u16) -> Option<Self> {
        match NonZeroU16::new(ticks_per_second) {
            Some(ticks_per_second) => Some(Self(ticks_per_second)),
            None => None,
        }
    }

    /// Makes a timescale from `ticks_per_second`, which cannot be 0.
    pub const fn from_non_zero(ticks_per_second: NonZeroU16) -> Self {
        Self(ticks_per_second)
    }

    /// The timescale a `rendering` has when it does not say: 8.
    pub const fn default_val() -> Self {
        Self(NonZeroU16::new(8).expect("8 is not 0"))
    }

    /// How many ticks make one second.
    pub const fn get(self) -> u16 {
        self.0.get()
    }
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Timescale {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        Ok(Self(value.try_into()?))
    }
}

impl nojson::DisplayJson for Timescale {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> core::fmt::Result {
        f.value(self.0)
    }
}
