use std::time::Duration;

use super::{Availability, validation::validate};
use crate::{
    sensor::{Sensor, SensorId},
    time::Moment,
};

const STALE_AFTER_PERIODS: u32 = 3;

/// The result of reading a sensor at a given moment.
///
/// It never holds a value that the quantity of the sensor refuses.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    sensor_id: SensorId,
    availability: Availability,
    taken_at: Moment,
}

impl Reading {
    /// Creates the reading of a sensor.
    ///
    /// An impossible value, such as the 0 °C of a faulty sensor, is kept as
    /// [`Availability::Unreadable`].
    pub fn new(sensor: &Sensor, availability: Availability, taken_at: Moment) -> Self {
        Self {
            sensor_id: sensor.id.clone(),
            availability: validate(availability, sensor.quantity),
            taken_at,
        }
    }

    /// Returns the identifier of the sensor that was read.
    pub fn sensor_id(&self) -> &SensorId {
        &self.sensor_id
    }

    /// Returns the moment the sensor was read.
    pub fn taken_at(&self) -> Moment {
        self.taken_at
    }

    /// Returns what the reading is still worth at a later moment.
    ///
    /// A measured value becomes [`Availability::Stale`] once more than three
    /// reading periods have passed, sleep included.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use jdms_domain::reading::{Availability, Reading};
    /// use jdms_domain::sensor::{Component, Quantity, Sensor, SensorId};
    /// use jdms_domain::time::{Moment, MonotonicMillis, UtcMillis};
    ///
    /// let sensor = Sensor {
    ///     id: SensorId::new("hp-wmi", "cpu0-temperature")?,
    ///     name: "CPU0 Temperature".to_owned(),
    ///     component: Component::Processor,
    ///     quantity: Quantity::Temperature,
    /// };
    /// let at = |millis: u32| Moment {
    ///     utc: UtcMillis(millis.into()),
    ///     monotonic: MonotonicMillis(millis.into()),
    /// };
    /// let period = Duration::from_secs(2);
    /// let reading = Reading::new(&sensor, Availability::Measured(48.0), at(0));
    ///
    /// assert_eq!(reading.availability_at(at(2_000), period), Availability::Measured(48.0));
    /// assert_eq!(reading.availability_at(at(7_000), period), Availability::Stale);
    /// # Ok::<(), jdms_domain::sensor::SensorIdError>(())
    /// ```
    pub fn availability_at(&self, now: Moment, period: Duration) -> Availability {
        let lifetime = period.saturating_mul(STALE_AFTER_PERIODS);

        match self.availability {
            Availability::Measured(_) if now.gap_since(self.taken_at) > lifetime => {
                Availability::Stale
            }
            availability => availability,
        }
    }
}
