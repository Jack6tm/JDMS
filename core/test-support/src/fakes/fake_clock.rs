use std::{sync::Mutex, time::Duration};

use jdms_application::clock::Clock;
use jdms_domain::time::{Moment, MonotonicMillis};

/// A [`Clock`] that only moves when the test asks for it.
#[derive(Debug)]
pub struct FakeClock {
    now: Mutex<Moment>,
}

impl FakeClock {
    /// Creates a clock stopped at a moment.
    pub fn stopped_at(moment: Moment) -> Self {
        Self {
            now: Mutex::new(moment),
        }
    }

    /// Moves both clocks forward, whether the PC is awake or asleep.
    ///
    /// They stop at the last moment they can represent.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use jdms_application::clock::Clock;
    /// use jdms_test_support::{builders::moment, fakes::FakeClock};
    ///
    /// let clock = FakeClock::stopped_at(moment(1_000));
    /// clock.advance(Duration::from_secs(2));
    ///
    /// assert_eq!(clock.now(), moment(3_000));
    /// ```
    pub fn advance(&self, duration: Duration) {
        let millis = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
        let mut now = self.now.lock().expect("a clock no test broke");

        *now = Moment {
            utc: now.utc.plus(duration),
            monotonic: MonotonicMillis(now.monotonic.0.saturating_add(millis)),
        };
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Moment {
        *self.now.lock().expect("a clock no test broke")
    }
}
