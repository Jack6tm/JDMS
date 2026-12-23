use std::time::Duration;

use crate::{
    reading::{Availability, Reading},
    sensor::{Component, Quantity, Sensor, SensorId},
    time::{Moment, MonotonicMillis, UtcMillis},
};

const PERIOD: Duration = Duration::from_secs(2);

fn processor_temperature() -> Sensor {
    Sensor {
        id: SensorId::new("hp-wmi", "cpu0-temperature").unwrap(),
        name: "CPU0 Temperature".to_owned(),
        component: Component::Processor,
        quantity: Quantity::Temperature,
    }
}

fn moment(utc: i64, monotonic: u64) -> Moment {
    Moment {
        utc: UtcMillis(utc),
        monotonic: MonotonicMillis(monotonic),
    }
}

fn reading(availability: Availability) -> Reading {
    Reading::new(&processor_temperature(), availability, moment(0, 0))
}

#[test]
fn should_remember_the_sensor_and_the_moment_when_created() {
    let taken_at = moment(1_000, 500);
    let reading = Reading::new(
        &processor_temperature(),
        Availability::Measured(48.0),
        taken_at,
    );

    assert_eq!(reading.sensor_id().as_str(), "hp-wmi/cpu0-temperature");
    assert_eq!(reading.taken_at(), taken_at);
}

#[test]
fn should_keep_the_value_when_exactly_three_periods_have_passed() {
    let availability =
        reading(Availability::Measured(48.0)).availability_at(moment(6_000, 6_000), PERIOD);

    assert_eq!(availability, Availability::Measured(48.0));
}

#[test]
fn should_be_stale_when_more_than_three_periods_have_passed() {
    let availability =
        reading(Availability::Measured(48.0)).availability_at(moment(6_001, 6_001), PERIOD);

    assert_eq!(availability, Availability::Stale);
}

#[test]
fn should_be_stale_when_the_pc_slept_since_the_reading() {
    let availability =
        reading(Availability::Measured(48.0)).availability_at(moment(3_600_000, 1_000), PERIOD);

    assert_eq!(availability, Availability::Stale);
}

#[test]
fn should_stay_absent_when_the_reading_is_old() {
    let availability =
        reading(Availability::Absent).availability_at(moment(3_600_000, 3_600_000), PERIOD);

    assert_eq!(availability, Availability::Absent);
}

#[test]
fn should_be_unreadable_when_a_faulty_sensor_reports_zero_degrees() {
    let availability = reading(Availability::Measured(0.0)).availability_at(moment(0, 0), PERIOD);

    assert_eq!(availability, Availability::Unreadable);
}

#[test]
fn should_give_no_value_when_nothing_was_measured() {
    assert_eq!(Availability::Measured(48.0).value(), Some(48.0));
    assert_eq!(Availability::Absent.value(), None);
    assert_eq!(Availability::Unreadable.value(), None);
    assert_eq!(Availability::Stale.value(), None);
}
