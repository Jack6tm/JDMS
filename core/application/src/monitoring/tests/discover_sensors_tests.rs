use jdms_application::monitoring::port::SourceError;
use jdms_domain::reading::Availability;
use jdms_test_support::{
    builders::{processor_fan, processor_temperature},
    fakes::FakeSensorSource,
};

use super::setup::Setup;

fn hp_source() -> FakeSensorSource {
    FakeSensorSource::new(
        "hp-wmi",
        [
            (processor_temperature(), Availability::Measured(48.0)),
            (processor_fan(), Availability::Measured(900.0)),
        ],
    )
}

#[test]
fn should_return_the_sensors_when_the_source_finds_some() {
    let setup = Setup::new(["hp-wmi"]);

    let sensors = setup.discover_sensors.execute(&mut hp_source());

    assert_eq!(sensors, Ok(vec![processor_temperature(), processor_fan()]));
}

#[test]
fn should_return_no_sensor_when_the_pc_lacks_the_hardware() {
    let setup = Setup::new(["hp-wmi"]);

    let sensors = setup
        .discover_sensors
        .execute(&mut FakeSensorSource::new("hp-wmi", []));

    assert_eq!(sensors, Ok(Vec::new()));
}

#[test]
fn should_return_the_error_when_the_source_does_not_answer() {
    let setup = Setup::new(["hp-wmi"]);
    let failure = SourceError("WMI injoignable".to_owned());
    let mut source = hp_source();
    source.sensors = Err(failure.clone());

    assert_eq!(setup.discover_sensors.execute(&mut source), Err(failure));
}

#[test]
fn should_keep_the_known_sensors_when_the_source_stops_answering() {
    let setup = Setup::new(["hp-wmi"]);
    let mut source = hp_source();
    setup
        .discover_and_collect(&mut source)
        .expect("a source in working order");
    source.sensors = Err(SourceError("WMI injoignable".to_owned()));

    setup
        .discover_sensors
        .execute(&mut source)
        .expect_err("a source that stopped answering");

    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Measured(48.0))
    );
}

#[test]
fn should_keep_the_last_reading_when_the_sensor_is_found_again() {
    let setup = Setup::new(["hp-wmi"]);
    let mut source = hp_source();
    setup
        .discover_and_collect(&mut source)
        .expect("a source in working order");

    setup
        .discover_sensors
        .execute(&mut source)
        .expect("a source in working order");

    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Measured(48.0))
    );
    assert_eq!(
        setup.availability_of(&processor_fan()),
        Some(Availability::Measured(900.0))
    );
}

#[test]
fn should_forget_the_sensor_when_it_is_no_longer_found() {
    let setup = Setup::new(["hp-wmi"]);
    let mut source = hp_source();
    setup
        .discover_and_collect(&mut source)
        .expect("a source in working order");
    source.sensors = Ok(vec![processor_fan()]);

    setup
        .discover_sensors
        .execute(&mut source)
        .expect("a source in working order");

    assert_eq!(setup.availability_of(&processor_temperature()), None);
    assert_eq!(
        setup.availability_of(&processor_fan()),
        Some(Availability::Measured(900.0))
    );
}
