use std::time::Duration;

/// A UTC date, in milliseconds since January 1st, 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UtcMillis(pub i64);

impl UtcMillis {
    /// Returns the time elapsed since an earlier date.
    ///
    /// The result is [`Duration::ZERO`] when `earlier` is actually later.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use jdms_domain::time::UtcMillis;
    ///
    /// let elapsed = UtcMillis(5_000).since(UtcMillis(2_000));
    ///
    /// assert_eq!(elapsed, Duration::from_secs(3));
    /// ```
    pub fn since(self, earlier: Self) -> Duration {
        let elapsed = self.0.saturating_sub(earlier.0).max(0);

        Duration::from_millis(elapsed.unsigned_abs())
    }

    /// Moves the date forward by a duration, truncated to the millisecond.
    ///
    /// The result stops at the last representable date.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use jdms_domain::time::UtcMillis;
    ///
    /// let later = UtcMillis(2_000).plus(Duration::from_secs(3));
    ///
    /// assert_eq!(later, UtcMillis(5_000));
    /// ```
    pub fn plus(self, duration: Duration) -> Self {
        Self(self.0.saturating_add(whole_millis(duration)))
    }

    /// Moves the date back by a duration, truncated to the millisecond.
    ///
    /// The result stops at the first representable date.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use jdms_domain::time::UtcMillis;
    ///
    /// let sooner = UtcMillis(5_000).minus(Duration::from_secs(3));
    ///
    /// assert_eq!(sooner, UtcMillis(2_000));
    /// ```
    pub fn minus(self, duration: Duration) -> Self {
        Self(self.0.saturating_sub(whole_millis(duration)))
    }
}

/// Converts a duration to whole milliseconds, capped at [`i64::MAX`].
fn whole_millis(duration: Duration) -> i64 {
    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}
