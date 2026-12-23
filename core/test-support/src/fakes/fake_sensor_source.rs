use std::time::Duration;

use jdms_application::monitoring::port::{RawReading, SensorSource, SourceError};
use jdms_domain::{reading::Availability, sensor::Sensor};

use crate::builders::raw_reading;

/// A [`SensorSource`] whose answers are chosen by the test.
///
/// The fields can be changed between two calls, for example to simulate a
/// failure. `read_count` tells how many times the source was read.
#[derive(Debug, Clone)]
pub struct FakeSensorSource {
    pub name: &'static str,
    pub period: Duration,
    pub sensors: Result<Vec<Sensor>, SourceError>,
    pub readings: Result<Vec<RawReading>, SourceError>,
    pub read_count: usize,
}

impl FakeSensorSource {
    /// Creates a source read every second, from its sensors and what they give.
    ///
    /// # Examples
    ///
    /// ```
    /// use jdms_application::monitoring::port::SensorSource;
    /// use jdms_domain::reading::Availability;
    /// use jdms_test_support::{builders::processor_temperature, fakes::FakeSensorSource};
    ///
    /// let mut source = FakeSensorSource::new(
    ///     "hp-wmi",
    ///     [(processor_temperature(), Availability::Measured(48.0))],
    /// );
    ///
    /// assert_eq!(source.discover(), Ok(vec![processor_temperature()]));
    /// ```
    pub fn new(
        name: &'static str,
        sensors: impl IntoIterator<Item = (Sensor, Availability)>,
    ) -> Self {
        let (sensors, readings) = sensors
            .into_iter()
            .map(|(sensor, availability)| {
                let raw_reading = raw_reading(&sensor, availability);

                (sensor, raw_reading)
            })
            .unzip();

        Self {
            name,
            period: Duration::from_secs(1),
            sensors: Ok(sensors),
            readings: Ok(readings),
            read_count: 0,
        }
    }
}

impl SensorSource for FakeSensorSource {
    fn name(&self) -> &'static str {
        self.name
    }

    fn period(&self) -> Duration {
        self.period
    }

    fn discover(&mut self) -> Result<Vec<Sensor>, SourceError> {
        self.sensors.clone()
    }

    fn read(&mut self) -> Result<Vec<RawReading>, SourceError> {
        self.read_count += 1;

        self.readings.clone()
    }
}
