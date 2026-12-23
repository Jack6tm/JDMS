use std::time::Duration;

use super::{MonotonicMillis, UtcMillis};

/// A single instant read on both the UTC clock and the monotonic clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    pub utc: UtcMillis,
    pub monotonic: MonotonicMillis,
}

impl Moment {
    /// Returns the time elapsed since an earlier moment, sleep included.
    ///
    /// The result is the longest of the durations given by
    /// [`UtcMillis::since`] and [`MonotonicMillis::since`].
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use jdms_domain::time::{Moment, MonotonicMillis, UtcMillis};
    ///
    /// let before_sleep = Moment {
    ///     utc: UtcMillis(0),
    ///     monotonic: MonotonicMillis(0),
    /// };
    /// let after_sleep = Moment {
    ///     utc: UtcMillis(60_000),
    ///     monotonic: MonotonicMillis(1_000),
    /// };
    ///
    /// assert_eq!(after_sleep.gap_since(before_sleep), Duration::from_secs(60));
    /// ```
    pub fn gap_since(self, earlier: Self) -> Duration {
        self.utc
            .since(earlier.utc)
            .max(self.monotonic.since(earlier.monotonic))
    }
}
