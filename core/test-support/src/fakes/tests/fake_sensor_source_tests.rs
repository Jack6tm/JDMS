use jdms_application::monitoring::port::{SensorSource, SourceError};
use jdms_domain::reading::Availability;

use crate::{
    builders::{processor_fan, processor_temperature, raw_reading},
    fakes::FakeSensorSource,
};

#[test]
fn should_give_one_reading_per_sensor_when_created() {
    let mut source = FakeSensorSource::new(
        "hp-wmi",
        [
            (processor_temperature(), Availability::Measured(48.0)),
            (processor_fan(), Availability::Absent),
        ],
    );

    assert_eq!(source.name(), "hp-wmi");
    assert_eq!(
        source.discover(),
        Ok(vec![processor_temperature(), processor_fan()])
    );
    assert_eq!(
        source.read(),
        Ok(vec![
            raw_reading(&processor_temperature(), Availability::Measured(48.0)),
            raw_reading(&processor_fan(), Availability::Absent),
        ])
    );
}

#[test]
fn should_give_the_new_answer_when_the_test_changes_it() {
    let failure = SourceError("sonde débranchée".to_owned());
    let mut source = FakeSensorSource::new("hp-wmi", []);

    source.readings = Err(failure.clone());

    assert_eq!(source.read(), Err(failure));
}

#[test]
fn should_count_the_readings_when_read() {
    let mut source = FakeSensorSource::new("hp-wmi", []);

    assert_eq!(source.read(), Ok(Vec::new()));
    assert_eq!(source.read(), Ok(Vec::new()));

    assert_eq!(source.read_count, 2);
}
