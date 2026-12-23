use jdms_domain::time::Moment;

/// Gives the current time to the use cases.
///
/// # Examples
///
/// ```
/// use jdms_application::clock::Clock;
/// use jdms_domain::time::{Moment, MonotonicMillis, UtcMillis};
///
/// struct StoppedClock;
///
/// impl Clock for StoppedClock {
///     fn now(&self) -> Moment {
///         Moment {
///             utc: UtcMillis(0),
///             monotonic: MonotonicMillis(0),
///         }
///     }
/// }
///
/// assert_eq!(StoppedClock.now(), StoppedClock.now());
/// ```
pub trait Clock: Send + Sync {
    /// Reads the UTC clock and the monotonic clock at the same time.
    ///
    /// The monotonic clock must keep counting while the PC sleeps, so that
    /// [`Moment::gap_since`] includes the sleep even when the UTC clock was moved
    /// back.
    fn now(&self) -> Moment;
}
