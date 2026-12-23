use std::time::Duration;

use jdms_application::clock::Clock;

use crate::{builders::moment, fakes::FakeClock};

#[test]
fn should_give_the_same_moment_when_the_test_does_not_move_it() {
    let clock = FakeClock::stopped_at(moment(1_000));

    assert_eq!(clock.now(), moment(1_000));
    assert_eq!(clock.now(), moment(1_000));
}

#[test]
fn should_move_both_clocks_when_advanced() {
    let clock = FakeClock::stopped_at(moment(1_000));

    clock.advance(Duration::from_millis(2_500));

    assert_eq!(clock.now(), moment(3_500));
}
