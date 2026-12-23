use crate::{
    reading::{Availability, validation::validate},
    sensor::Quantity,
};

#[test]
fn should_keep_the_value_when_the_quantity_accepts_it() {
    assert_eq!(
        validate(Availability::Measured(48.0), Quantity::Temperature),
        Availability::Measured(48.0)
    );
    assert_eq!(
        validate(Availability::Measured(0.0), Quantity::FanSpeed),
        Availability::Measured(0.0)
    );
}

#[test]
fn should_be_unreadable_when_the_quantity_refuses_the_value() {
    assert_eq!(
        validate(Availability::Measured(0.0), Quantity::Temperature),
        Availability::Unreadable
    );
    assert_eq!(
        validate(Availability::Measured(f64::NAN), Quantity::FanLevel),
        Availability::Unreadable
    );
}

#[test]
fn should_keep_the_reason_when_there_is_no_value() {
    for availability in [
        Availability::Absent,
        Availability::Unreadable,
        Availability::Stale,
    ] {
        assert_eq!(validate(availability, Quantity::Temperature), availability);
    }
}
