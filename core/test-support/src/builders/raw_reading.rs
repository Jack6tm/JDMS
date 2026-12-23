use jdms_application::monitoring::port::RawReading;
use jdms_domain::{reading::Availability, sensor::Sensor};

/// Creates what a source gives for a sensor.
///
/// # Examples
///
/// ```
/// use jdms_domain::reading::Availability;
/// use jdms_test_support::builders::{processor_temperature, raw_reading};
///
/// let raw_reading = raw_reading(&processor_temperature(), Availability::Absent);
///
/// assert_eq!(raw_reading.sensor_id, processor_temperature().id);
/// ```
pub fn raw_reading(sensor: &Sensor, availability: Availability) -> RawReading {
    RawReading {
        sensor_id: sensor.id.clone(),
        availability,
    }
}
