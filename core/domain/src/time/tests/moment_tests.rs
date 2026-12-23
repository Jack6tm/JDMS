use std::time::Duration;

use crate::time::{Moment, MonotonicMillis, UtcMillis};

fn moment(utc: i64, monotonic: u64) -> Moment {
    Moment {
        utc: UtcMillis(utc),
        monotonic: MonotonicMillis(monotonic),
    }
}

#[test]
fn should_return_zero_when_earlier_time_is_in_the_future() {
    assert_eq!(UtcMillis(1_000).since(UtcMillis(5_000)), Duration::ZERO);
    assert_eq!(
        MonotonicMillis(1_000).since(MonotonicMillis(5_000)),
        Duration::ZERO
    );
}

#[test]
fn should_move_time_both_ways_when_adding_or_removing_a_duration() {
    let noon = UtcMillis(43_200_000);

    assert_eq!(noon.plus(Duration::from_secs(60)), UtcMillis(43_260_000));
    assert_eq!(noon.minus(Duration::from_secs(60)), UtcMillis(43_140_000));
}

#[test]
fn should_stop_at_the_last_date_when_the_duration_is_too_long() {
    assert_eq!(UtcMillis(1).plus(Duration::MAX), UtcMillis(i64::MAX));
    assert_eq!(UtcMillis(-2).minus(Duration::MAX), UtcMillis(i64::MIN));
}

#[test]
fn should_measure_the_sleep_when_only_the_utc_clock_moved() {
    let before_sleep = moment(0, 0);
    let after_sleep = moment(3_600_000, 1_000);

    assert_eq!(
        after_sleep.gap_since(before_sleep),
        Duration::from_secs(3_600)
    );
}

#[test]
fn should_measure_the_sleep_when_the_utc_clock_was_moved_back() {
    let before_sleep = moment(3_600_000, 0);
    let after_sleep = moment(0, 90_000);

    assert_eq!(after_sleep.gap_since(before_sleep), Duration::from_secs(90));
}
