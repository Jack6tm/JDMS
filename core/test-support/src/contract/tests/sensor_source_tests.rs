use std::time::Duration;

use jdms_application::monitoring::port::{RawReading, SensorSource, SourceError};
use jdms_domain::{reading::Availability, sensor::Sensor};

use crate::{
    builders::{processor_fan, processor_temperature, raw_reading},
    contract::check_sensor_source,
    fakes::FakeSensorSource,
};

fn valid_source() -> FakeSensorSource {
    FakeSensorSource::new(
        "hp-wmi",
        [
            (processor_temperature(), Availability::Measured(48.0)),
            (processor_fan(), Availability::Absent),
        ],
    )
}

struct ForgetfulSource(FakeSensorSource);

impl SensorSource for ForgetfulSource {
    fn name(&self) -> &'static str {
        self.0.name()
    }

    fn period(&self) -> Duration {
        self.0.period()
    }

    fn discover(&mut self) -> Result<Vec<Sensor>, SourceError> {
        std::mem::replace(&mut self.0.sensors, Ok(Vec::new()))
    }

    fn read(&mut self) -> Result<Vec<RawReading>, SourceError> {
        self.0.read()
    }
}

#[test]
fn should_pass_when_the_source_follows_every_rule() {
    check_sensor_source(&mut valid_source());
}

#[test]
fn should_pass_when_the_hardware_is_missing() {
    let mut source = FakeSensorSource::new("hp-wmi", []);
    source.readings = Err(SourceError("matériel absent".to_owned()));

    check_sensor_source(&mut source);
}

#[test]
#[should_panic(expected = "the period must not be zero")]
fn should_fail_when_the_period_is_zero() {
    let mut source = valid_source();
    source.period = Duration::ZERO;

    check_sensor_source(&mut source);
}

#[test]
#[should_panic(expected = "finding the sensors must not fail")]
fn should_fail_when_the_discovery_fails() {
    let mut source = valid_source();
    source.sensors = Err(SourceError("matériel absent".to_owned()));

    check_sensor_source(&mut source);
}

#[test]
#[should_panic(expected = "each sensor must have its own id")]
fn should_fail_when_two_sensors_share_an_id() {
    let mut source = valid_source();
    source.sensors = Ok(vec![processor_temperature(), processor_temperature()]);

    check_sensor_source(&mut source);
}

#[test]
#[should_panic(expected = "each sensor must have a name")]
fn should_fail_when_a_sensor_has_a_blank_name() {
    let mut source = valid_source();
    source.sensors = Ok(vec![Sensor {
        name: " ".to_owned(),
        ..processor_temperature()
    }]);

    check_sensor_source(&mut source);
}

#[test]
#[should_panic(expected = "the same sensors must be found every time")]
fn should_fail_when_the_second_discovery_differs() {
    check_sensor_source(&mut ForgetfulSource(valid_source()));
}

#[test]
#[should_panic(expected = "the sensors found must be readable")]
fn should_fail_when_the_reading_fails() {
    let mut source = valid_source();
    source.readings = Err(SourceError("délai dépassé".to_owned()));

    check_sensor_source(&mut source);
}

#[test]
#[should_panic(expected = "all the sensors found must be read")]
fn should_fail_when_a_sensor_is_not_read() {
    let mut source = valid_source();
    source.readings = Ok(vec![raw_reading(
        &processor_temperature(),
        Availability::Measured(48.0),
    )]);

    check_sensor_source(&mut source);
}

#[test]
#[should_panic(expected = "each sensor must be read once")]
fn should_fail_when_a_sensor_is_read_twice() {
    let mut source = valid_source();
    source.readings = Ok(vec![
        raw_reading(&processor_temperature(), Availability::Measured(48.0)),
        raw_reading(&processor_temperature(), Availability::Measured(49.0)),
        raw_reading(&processor_fan(), Availability::Absent),
    ]);

    check_sensor_source(&mut source);
}
