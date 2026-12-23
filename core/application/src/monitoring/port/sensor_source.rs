use std::time::Duration;

use jdms_domain::{
    reading::Availability,
    sensor::{Sensor, SensorId},
};
use thiserror::Error;

/// A technology that finds sensors on the PC and reads them.
///
/// A source stays on the thread that created it, because it may hold resources
/// that cannot move to another one, such as a WMI connection.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
///
/// use jdms_application::monitoring::port::{RawReading, SensorSource, SourceError};
/// use jdms_domain::sensor::Sensor;
///
/// struct MissingHardware;
///
/// impl SensorSource for MissingHardware {
///     fn name(&self) -> &'static str {
///         "missing-hardware"
///     }
///
///     fn period(&self) -> Duration {
///         Duration::from_secs(2)
///     }
///
///     fn discover(&mut self) -> Result<Vec<Sensor>, SourceError> {
///         Ok(Vec::new())
///     }
///
///     fn read(&mut self) -> Result<Vec<RawReading>, SourceError> {
///         Ok(Vec::new())
///     }
/// }
///
/// assert_eq!(MissingHardware.discover(), Ok(Vec::new()));
/// ```
pub trait SensorSource {
    /// Returns the name of the source, which no other source may use.
    fn name(&self) -> &'static str;

    /// Returns the time between two readings, which is never zero.
    fn period(&self) -> Duration;

    /// Finds the sensors, including those the hardware reports as not fitted.
    ///
    /// The list is empty when the PC lacks the hardware or the driver that the
    /// source needs.
    ///
    /// # Errors
    ///
    /// Returns [`SourceError`] when the source exists on this PC but does not
    /// answer.
    fn discover(&mut self) -> Result<Vec<Sensor>, SourceError>;

    /// Reads all the sensors found by [`SensorSource::discover`].
    ///
    /// A sensor that the hardware reports as not fitted is given as
    /// [`Availability::Absent`], even when it comes with a value, and a sensor
    /// that could not be read as [`Availability::Unreadable`].
    ///
    /// # Errors
    ///
    /// Returns [`SourceError`] when no sensor could be read.
    fn read(&mut self) -> Result<Vec<RawReading>, SourceError>;
}

/// What a source gives for one of its sensors, neither checked nor dated yet.
#[derive(Debug, Clone, PartialEq)]
pub struct RawReading {
    pub sensor_id: SensorId,
    pub availability: Availability,
}

/// The reason why a [`SensorSource`] did not answer.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("La source de mesures n'a pas répondu : {0}")]
pub struct SourceError(pub String);
