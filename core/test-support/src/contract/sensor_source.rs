use std::{collections::HashSet, time::Duration};

use jdms_application::monitoring::port::SensorSource;
use jdms_domain::sensor::SensorId;

/// Checks the rules that every [`SensorSource`] follows, whatever the PC.
///
/// A source has a period, does not fail for lack of hardware, gives each sensor
/// a name and an identifier of its own, finds the same sensors every time, and
/// gives exactly one reading per sensor.
///
/// # Examples
///
/// ```
/// use jdms_domain::reading::Availability;
/// use jdms_test_support::{
///     builders::processor_temperature, contract::check_sensor_source, fakes::FakeSensorSource,
/// };
///
/// let mut source = FakeSensorSource::new(
///     "hp-wmi",
///     [(processor_temperature(), Availability::Measured(48.0))],
/// );
///
/// check_sensor_source(&mut source);
/// ```
///
/// # Panics
///
/// Panics with the first rule that the source breaks.
pub fn check_sensor_source(source: &mut dyn SensorSource) {
    assert!(
        source.period() > Duration::ZERO,
        "the period must not be zero"
    );

    let sensors = source
        .discover()
        .expect("finding the sensors must not fail, even without the hardware");
    let ids: HashSet<SensorId> = sensors.iter().map(|sensor| sensor.id.clone()).collect();

    assert_eq!(ids.len(), sensors.len(), "each sensor must have its own id");
    assert!(
        sensors.iter().all(|sensor| !sensor.name.trim().is_empty()),
        "each sensor must have a name"
    );
    assert_eq!(
        source.discover().as_ref(),
        Ok(&sensors),
        "the same sensors must be found every time"
    );

    if sensors.is_empty() {
        return;
    }

    let readings = source.read().expect("the sensors found must be readable");
    let read_ids: HashSet<SensorId> = readings
        .iter()
        .map(|raw_reading| raw_reading.sensor_id.clone())
        .collect();

    assert_eq!(read_ids, ids, "all the sensors found must be read");
    assert_eq!(
        readings.len(),
        sensors.len(),
        "each sensor must be read once"
    );
}
