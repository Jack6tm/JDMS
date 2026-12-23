use std::time::Duration;

/// An instant of a clock that never goes backwards, in milliseconds.
///
/// The origin is arbitrary: two instants are only comparable when they come
/// from the same Windows boot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonotonicMillis(pub u64);

impl MonotonicMillis {
    /// Returns the time elapsed since an earlier instant.
    ///
    /// The result is [`Duration::ZERO`] when `earlier` is actually later.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use jdms_domain::time::MonotonicMillis;
    ///
    /// let elapsed = MonotonicMillis(5_000).since(MonotonicMillis(2_000));
    ///
    /// assert_eq!(elapsed, Duration::from_secs(3));
    /// ```
    pub fn since(self, earlier: Self) -> Duration {
        Duration::from_millis(self.0.saturating_sub(earlier.0))
    }
}
