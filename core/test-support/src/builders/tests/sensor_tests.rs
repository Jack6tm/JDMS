use std::collections::HashSet;

use jdms_domain::sensor::{Component, Quantity};

use crate::builders::{graphics_card_temperature, processor_fan, processor_temperature, sensor};

#[test]
fn should_have_distinct_ids_when_the_sensors_are_ready_made() {
    let ids: HashSet<_> = [
        processor_temperature(),
        processor_fan(),
        graphics_card_temperature(),
    ]
    .map(|sensor| sensor.id)
    .into();

    assert_eq!(ids.len(), 3);
}

#[test]
#[should_panic(expected = "a valid sensor id")]
fn should_stop_the_test_when_the_id_is_not_valid() {
    sensor("CPU0", Component::Processor, Quantity::Temperature);
}
