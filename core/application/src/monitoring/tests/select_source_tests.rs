use std::time::Duration;

use jdms_application::monitoring::port::SourceError;
use jdms_domain::{
    reading::Availability,
    sensor::{Component, Quantity, Sensor},
};
use jdms_test_support::{
    builders::{processor_fan, processor_temperature, sensor},
    fakes::FakeSensorSource,
};

use super::setup::Setup;

const VALUE: Availability = Availability::Measured(48.0);

fn lhm_processor_temperature() -> Sensor {
    sensor(
        "lhm/cpu/0/temperature/0",
        Component::Processor,
        Quantity::Temperature,
    )
}

fn lhm_processor_fan() -> Sensor {
    sensor("lhm/board/fan/0", Component::Processor, Quantity::FanSpeed)
}

fn lhm_disk_temperature() -> Sensor {
    sensor(
        "lhm/disk/0/temperature/0",
        Component::Storage,
        Quantity::Temperature,
    )
}

fn lhm_source() -> FakeSensorSource {
    FakeSensorSource::new(
        "lhm",
        [
            (lhm_processor_temperature(), VALUE),
            (lhm_processor_fan(), VALUE),
            (lhm_disk_temperature(), VALUE),
        ],
    )
}

fn hp_source(availability: Availability) -> FakeSensorSource {
    FakeSensorSource::new("hp-wmi", [(processor_temperature(), availability)])
}

fn setup_with_lhm() -> Setup {
    let setup = Setup::new(["hp-wmi", "lhm"]);
    setup.discover_sensors.execute(&mut lhm_source()).ok();

    setup
}

fn selects_lhm_processor_temperature(setup: &Setup) -> bool {
    setup
        .select_source
        .execute("lhm")
        .contains(&lhm_processor_temperature())
}

#[test]
fn should_select_every_sensor_when_the_source_is_alone() {
    let setup = setup_with_lhm();

    assert_eq!(
        setup.select_source.execute("lhm"),
        [
            lhm_processor_temperature(),
            lhm_processor_fan(),
            lhm_disk_temperature()
        ]
    );
}

#[test]
fn should_only_leave_out_the_same_quantity_of_the_same_component_when_it_has_a_value() {
    let setup = setup_with_lhm();

    setup
        .discover_and_collect(&mut hp_source(VALUE))
        .expect("a source in working order");

    assert_eq!(
        setup.select_source.execute("hp-wmi"),
        [processor_temperature()]
    );
    assert_eq!(
        setup.select_source.execute("lhm"),
        [lhm_processor_fan(), lhm_disk_temperature()]
    );
}

#[test]
fn should_follow_the_order_of_preference_when_the_other_source_was_read_first() {
    let setup = Setup::new(["hp-wmi", "lhm"]);
    setup
        .discover_and_collect(&mut lhm_source())
        .expect("a source in working order");

    setup
        .discover_and_collect(&mut hp_source(VALUE))
        .expect("a source in working order");

    assert_eq!(
        setup.select_source.execute("hp-wmi"),
        [processor_temperature()]
    );
    assert!(!selects_lhm_processor_temperature(&setup));
}

#[test]
fn should_select_the_next_source_when_the_preferred_one_was_not_read_yet() {
    let setup = setup_with_lhm();

    setup
        .discover_sensors
        .execute(&mut hp_source(VALUE))
        .expect("a source in working order");

    assert!(selects_lhm_processor_temperature(&setup));
}

#[test]
fn should_select_the_next_source_when_the_preferred_sensor_is_absent() {
    let setup = setup_with_lhm();

    setup
        .discover_and_collect(&mut hp_source(Availability::Absent))
        .expect("a source in working order");

    assert_eq!(
        setup.select_source.execute("hp-wmi"),
        [processor_temperature()]
    );
    assert!(selects_lhm_processor_temperature(&setup));
}

#[test]
fn should_select_the_next_source_when_the_preferred_one_fails() {
    let setup = setup_with_lhm();
    let mut hp = hp_source(VALUE);
    setup
        .discover_and_collect(&mut hp)
        .expect("a source in working order");
    hp.readings = Err(SourceError("WMI injoignable".to_owned()));

    setup
        .collect_readings
        .execute(&mut hp)
        .expect_err("a source that stopped answering");

    assert_eq!(
        setup.select_source.execute("hp-wmi"),
        [processor_temperature()]
    );
    assert!(selects_lhm_processor_temperature(&setup));
}

#[test]
fn should_select_the_next_source_when_the_preferred_value_is_stale() {
    let setup = setup_with_lhm();
    setup
        .discover_and_collect(&mut hp_source(VALUE))
        .expect("a source in working order");

    setup.clock.advance(Duration::from_secs(3));
    assert!(!selects_lhm_processor_temperature(&setup));

    setup.clock.advance(Duration::from_millis(1));
    assert!(selects_lhm_processor_temperature(&setup));
}

#[test]
fn should_select_the_next_source_when_the_preferred_one_loses_its_sensors() {
    let setup = setup_with_lhm();
    let mut hp = hp_source(VALUE);
    setup
        .discover_and_collect(&mut hp)
        .expect("a source in working order");
    hp.sensors = Ok(Vec::new());

    setup
        .discover_sensors
        .execute(&mut hp)
        .expect("a source in working order");

    assert!(setup.select_source.execute("hp-wmi").is_empty());
    assert!(selects_lhm_processor_temperature(&setup));
}

#[test]
fn should_prefer_the_listed_source_when_the_other_one_is_not_listed() {
    let setup = Setup::new(["hp-wmi"]);
    setup
        .discover_and_collect(&mut lhm_source())
        .expect("a source in working order");

    setup
        .discover_and_collect(&mut FakeSensorSource::new(
            "hp-wmi",
            [(processor_temperature(), VALUE), (processor_fan(), VALUE)],
        ))
        .expect("a source in working order");

    assert_eq!(setup.select_source.execute("lhm"), [lhm_disk_temperature()]);
}

#[test]
fn should_select_nothing_when_the_source_is_unknown() {
    let setup = setup_with_lhm();

    assert!(setup.select_source.execute("nvml").is_empty());
}
