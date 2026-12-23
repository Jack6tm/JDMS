use jdms_domain::time::{Moment, MonotonicMillis, UtcMillis};

/// Creates a moment at which both clocks show the same number of milliseconds.
///
/// # Examples
///
/// ```
/// use jdms_domain::time::{MonotonicMillis, UtcMillis};
/// use jdms_test_support::builders::moment;
///
/// assert_eq!(moment(2_000).utc, UtcMillis(2_000));
/// assert_eq!(moment(2_000).monotonic, MonotonicMillis(2_000));
/// ```
pub fn moment(millis: u32) -> Moment {
    Moment {
        utc: UtcMillis(millis.into()),
        monotonic: MonotonicMillis(millis.into()),
    }
}
