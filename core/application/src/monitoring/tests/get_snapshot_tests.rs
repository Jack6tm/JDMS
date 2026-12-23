use std::time::Duration;

use jdms_application::monitoring::port::SourceError;
use jdms_domain::{
    reading::Availability,
    sensor::{Component, Quantity, Sensor},
};
use jdms_test_support::{
    builders::{graphics_card_temperature, moment, processor_fan, processor_temperature, sensor},
    fakes::FakeSensorSource,
};

use super::setup::Setup;

fn hp_source() -> FakeSensorSource {
    let mut source = FakeSensorSource::new(
        "hp-wmi",
        [
            (processor_temperature(), Availability::Measured(48.0)),
            (processor_fan(), Availability::Measured(900.0)),
        ],
    );
    source.period = Duration::from_secs(2);

    source
}

fn nvidia_source() -> FakeSensorSource {
    FakeSensorSource::new(
        "nvml",
        [(graphics_card_temperature(), Availability::Measured(62.0))],
    )
}

fn lhm_processor_temperature() -> Sensor {
    sensor(
        "lhm/cpu/0/temperature/0",
        Component::Processor,
        Quantity::Temperature,
    )
}

fn lhm_source() -> FakeSensorSource {
    FakeSensorSource::new(
        "lhm",
        [(lhm_processor_temperature(), Availability::Measured(47.0))],
    )
}

#[test]
fn should_be_empty_when_no_source_finds_a_sensor() {
    let setup = Setup::new(["hp-wmi", "nvml"]);
    for name in ["hp-wmi", "nvml"] {
        setup
            .discover_and_collect(&mut FakeSensorSource::new(name, []))
            .expect("missing hardware is not an error");
    }

    assert!(setup.get_snapshot.execute().sensors.is_empty());
}

#[test]
fn should_carry_the_moment_it_was_asked_when_the_readings_are_older() {
    let setup = Setup::new(["hp-wmi"]);
    setup
        .discover_and_collect(&mut hp_source())
        .expect("a source in working order");
    setup.clock.advance(Duration::from_millis(1_500));

    assert_eq!(setup.get_snapshot.execute().taken_at, moment(1_500));
}

#[test]
fn should_leave_out_the_sensor_when_it_was_never_read() {
    let setup = Setup::new(["hp-wmi"]);
    setup
        .discover_sensors
        .execute(&mut hp_source())
        .expect("a source in working order");

    assert!(setup.get_snapshot.execute().sensors.is_empty());
}

#[test]
fn should_list_the_preferred_source_first_when_it_was_read_last() {
    let setup = Setup::new(["hp-wmi", "nvml"]);
    setup
        .discover_and_collect(&mut nvidia_source())
        .expect("a source in working order");
    setup
        .discover_and_collect(&mut hp_source())
        .expect("a source in working order");

    let sensors: Vec<_> = setup
        .get_snapshot
        .execute()
        .sensors
        .into_iter()
        .map(|state| state.sensor)
        .collect();

    assert_eq!(
        sensors,
        [
            processor_temperature(),
            processor_fan(),
            graphics_card_temperature()
        ]
    );
}

#[test]
fn should_show_the_measurement_once_when_two_sources_give_it() {
    let setup = Setup::new(["hp-wmi", "lhm"]);
    setup
        .discover_and_collect(&mut lhm_source())
        .expect("a source in working order");
    assert_eq!(
        setup.availability_of(&lhm_processor_temperature()),
        Some(Availability::Measured(47.0))
    );

    setup
        .discover_and_collect(&mut hp_source())
        .expect("a source in working order");

    assert_eq!(setup.availability_of(&lhm_processor_temperature()), None);
    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Measured(48.0))
    );
}

#[test]
fn should_show_the_failure_and_the_other_value_when_the_preferred_source_fails() {
    let setup = Setup::new(["hp-wmi", "lhm"]);
    let mut hp = hp_source();
    hp.readings = Err(SourceError("WMI injoignable".to_owned()));
    setup
        .discover_and_collect(&mut hp)
        .expect_err("a source that does not answer");

    setup
        .discover_and_collect(&mut lhm_source())
        .expect("a source in working order");

    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Unreadable)
    );
    assert_eq!(
        setup.availability_of(&lhm_processor_temperature()),
        Some(Availability::Measured(47.0))
    );
}

#[test]
fn should_be_stale_after_three_periods_of_its_own_source_when_periods_differ() {
    let setup = Setup::new(["hp-wmi", "nvml"]);
    setup
        .discover_and_collect(&mut hp_source())
        .expect("a source in working order");
    setup
        .discover_and_collect(&mut nvidia_source())
        .expect("a source in working order");

    setup.clock.advance(Duration::from_millis(3_001));

    assert_eq!(
        setup.availability_of(&graphics_card_temperature()),
        Some(Availability::Stale)
    );
    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Measured(48.0))
    );

    setup.clock.advance(Duration::from_secs(3));

    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Stale)
    );
}
