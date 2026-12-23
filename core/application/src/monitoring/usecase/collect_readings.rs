use std::sync::{Arc, Mutex, PoisonError};

use super::{GetSnapshot, SelectSource};
use crate::{
    clock::Clock,
    monitoring::{
        port::{SensorSource, SnapshotPublisher, SourceError},
        state::SensorRegistry,
    },
};

/// Reads a source, records its readings and publishes the new state.
///
/// All the sources share a single instance, even from different threads, so that
/// the states are published in order.
pub struct CollectReadings {
    clock: Arc<dyn Clock>,
    registry: Arc<SensorRegistry>,
    select_source: SelectSource,
    get_snapshot: GetSnapshot,
    publisher: Mutex<Arc<dyn SnapshotPublisher>>,
}

impl CollectReadings {
    /// Creates the use case from the registry that all of them share.
    pub fn new(
        clock: Arc<dyn Clock>,
        registry: Arc<SensorRegistry>,
        publisher: Arc<dyn SnapshotPublisher>,
    ) -> Self {
        Self {
            select_source: SelectSource::new(Arc::clone(&clock), Arc::clone(&registry)),
            get_snapshot: GetSnapshot::new(Arc::clone(&clock), Arc::clone(&registry)),
            publisher: Mutex::new(publisher),
            clock,
            registry,
        }
    }

    /// Reads the sensors that [`SelectSource`] assigns to a source.
    ///
    /// The readings of its other sensors are forgotten, and the source is not read
    /// at all when none is assigned. A sensor missing from the answer becomes
    /// [`Availability::Unreadable`], unless it is already known to be
    /// [`Availability::Absent`]. The readings are dated from the moment the source
    /// was asked, so that a slow answer never looks more recent than it is.
    ///
    /// [`Availability::Unreadable`]: jdms_domain::reading::Availability::Unreadable
    /// [`Availability::Absent`]: jdms_domain::reading::Availability::Absent
    ///
    /// # Examples
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use jdms_application::monitoring::{
    ///     state::SensorRegistry,
    ///     usecase::{CollectReadings, DiscoverSensors},
    /// };
    /// use jdms_domain::reading::Availability;
    /// use jdms_test_support::{
    ///     builders::{moment, processor_temperature},
    ///     fakes::{FakeClock, FakeSensorSource, FakeSnapshotPublisher},
    /// };
    ///
    /// let mut source = FakeSensorSource::new(
    ///     "hp-wmi",
    ///     [(processor_temperature(), Availability::Measured(48.0))],
    /// );
    /// let clock = Arc::new(FakeClock::stopped_at(moment(0)));
    /// let registry = Arc::new(SensorRegistry::new(["hp-wmi"]));
    /// let publisher = Arc::new(FakeSnapshotPublisher::default());
    ///
    /// DiscoverSensors::new(Arc::clone(&registry)).execute(&mut source)?;
    /// CollectReadings::new(clock, registry, publisher.clone()).execute(&mut source)?;
    ///
    /// let published = publisher.snapshots();
    /// assert_eq!(published[0].sensors[0].availability, Availability::Measured(48.0));
    /// # Ok::<(), jdms_application::monitoring::port::SourceError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the [`SourceError`] of [`SensorSource::read`], once the failure has
    /// been recorded and published.
    pub fn execute(&self, source: &mut dyn SensorSource) -> Result<(), SourceError> {
        let sensors = self.select_source.execute(source.name());
        let asked_at = self.clock.now();
        let answer = if sensors.is_empty() {
            Ok(Vec::new())
        } else {
            source.read()
        };
        let raw_readings = answer.as_deref().unwrap_or_default();

        self.registry.update(source, |known| {
            known.record(&sensors, raw_readings, asked_at);
        });
        self.publish();

        answer.map(drop)
    }

    /// Publishes the current state, one thread at a time, so that the last state
    /// published is always the latest one.
    fn publish(&self) {
        let publisher = self
            .publisher
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        publisher.publish(&self.get_snapshot.execute());
    }
}
