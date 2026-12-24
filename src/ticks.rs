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

    /// This tick folded into a picture `length` ticks long.
    ///
    /// A picture of length `n` is drawn at `self % n`: a tick shorter
    /// than the picture is left as it is, and one that has reached the
    /// last tick comes round to tick 0.
    ///
    /// `length` 0 says there is no tick to fold into, so the answer is 0.
    pub const fn wrapped_to(self, length: Self) -> Self {
        if length.0 == 0 {
            return Self(0);
        }
        Self(self.0 % length.0)
    }

    /// The least common multiple of two lengths, or `None` if it does not
    /// fit in a tick count.
    ///
    /// A composition or a tilemap is as long as the LCM of the lengths of
    /// its elements: that is how long one turn takes before every element
    /// has been seen a whole number of times.
    pub fn lcm(self, other: Self) -> Option<Self> {
        if self.0 == 0 || other.0 == 0 {
            return Some(Self(0));
        }
        let gcd = gcd(self.0, other.0);
        self.0.checked_div(gcd)?.checked_mul(other.0).map(Self)
    }

    /// The least common multiple of many, or `None` if it does not fit in a
    /// tick count.
    ///
    /// A count of 0 says nothing about how long a combination lasts, so it
    /// is left out rather than making the answer 0. With nothing left the
    /// answer is 1.
    pub fn lcm_all<I: IntoIterator<Item = Self>>(iter: I) -> Option<Self> {
        iter.into_iter()
            .filter(|ticks| ticks.0 != 0)
            .try_fold(Self(1), Self::lcm)
    }
}

/// The greatest common divisor of two counts, neither of them 0.
const fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

impl<'text, 'raw> TryFrom<nojson::RawJsonValue<'text, 'raw>> for Ticks {
    type Error = nojson::JsonParseError;

    fn try_from(value: nojson::RawJsonValue<'text, 'raw>) -> Result<Self, Self::Error> {
        Ok(Self(value.try_into()?))
    }
}

impl nojson::DisplayJson for Ticks {
    fn fmt(&self, f: &mut nojson::JsonFormatter<'_, '_>) -> core::fmt::Result {
        f.value(self.0)
    }
}
