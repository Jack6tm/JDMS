/// What a sensor gave when it was read.
///
/// Only `Measured` carries a value. `Absent` means that the hardware reports the
/// sensor as not fitted, `Unreadable` that the reading failed or gave an
/// impossible value, and `Stale` that the last value is too old to be trusted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Availability {
    Measured(f64),
    Absent,
    Unreadable,
    Stale,
}

impl Availability {
    /// Returns the measured value, or [`None`] when there is nothing to show.
    ///
    /// # Examples
    ///
    /// ```
    /// use jdms_domain::reading::Availability;
    ///
    /// assert_eq!(Availability::Measured(48.0).value(), Some(48.0));
    /// assert_eq!(Availability::Absent.value(), None);
    /// ```
    pub fn value(self) -> Option<f64> {
        match self {
            Self::Measured(value) => Some(value),
            Self::Absent | Self::Unreadable | Self::Stale => None,
        }
    }
}
