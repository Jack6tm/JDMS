use crate::sensor::Quantity;

const ALL_QUANTITIES: [Quantity; 3] = [
    Quantity::Temperature,
    Quantity::FanSpeed,
    Quantity::FanLevel,
];

#[test]
fn should_refuse_the_temperature_when_it_is_a_faulty_sensor_value() {
    assert!(!Quantity::Temperature.accepts(-1.0));
    assert!(!Quantity::Temperature.accepts(0.0));
    assert!(!Quantity::Temperature.accepts(127.0));
    assert!(!Quantity::Temperature.accepts(255.0));
}

#[test]
fn should_accept_the_temperature_when_it_is_just_inside_the_limits() {
    assert!(Quantity::Temperature.accepts(0.5));
    assert!(Quantity::Temperature.accepts(126.5));
}

#[test]
fn should_accept_zero_when_the_fan_is_stopped() {
    assert!(Quantity::FanSpeed.accepts(0.0));
    assert!(Quantity::FanLevel.accepts(0.0));
}

#[test]
fn should_accept_the_fan_level_when_it_exceeds_one_hundred_percent() {
    assert!(Quantity::FanLevel.accepts(110.0));
    assert!(Quantity::FanLevel.accepts(200.0));
    assert!(!Quantity::FanLevel.accepts(201.0));
}

#[test]
fn should_refuse_the_fan_speed_when_it_is_out_of_reach() {
    assert!(Quantity::FanSpeed.accepts(30_000.0));
    assert!(!Quantity::FanSpeed.accepts(30_001.0));
    assert!(!Quantity::FanSpeed.accepts(65_535.0));
    assert!(!Quantity::FanSpeed.accepts(-1.0));
}

#[test]
fn should_refuse_the_value_when_it_is_not_a_finite_number() {
    for quantity in ALL_QUANTITIES {
        assert!(!quantity.accepts(f64::NAN), "{quantity:?}");
        assert!(!quantity.accepts(f64::INFINITY), "{quantity:?}");
        assert!(!quantity.accepts(f64::NEG_INFINITY), "{quantity:?}");
    }
}
