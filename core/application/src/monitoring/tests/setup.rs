use std::sync::Arc;

use jdms_application::monitoring::{
    port::{SensorSource, SourceError},
    state::SensorRegistry,
    usecase::{CollectReadings, DiscoverSensors, GetSnapshot, SelectSource},
};
use jdms_domain::{reading::Availability, sensor::Sensor};
use jdms_test_support::{
    builders::moment,
    fakes::{FakeClock, FakeSnapshotPublisher},
};

pub struct Setup {
    pub clock: Arc<FakeClock>,
    pub publisher: Arc<FakeSnapshotPublisher>,
    pub discover_sensors: DiscoverSensors,
    pub select_source: SelectSource,
    pub collect_readings: CollectReadings,
    pub get_snapshot: GetSnapshot,
}

impl Setup {
    pub fn new<const COUNT: usize>(source_names: [&'static str; COUNT]) -> Self {
        let clock = Arc::new(FakeClock::stopped_at(moment(0)));
        let publisher = Arc::new(FakeSnapshotPublisher::default());
        let registry = Arc::new(SensorRegistry::new(source_names));

        Self {
            discover_sensors: DiscoverSensors::new(Arc::clone(&registry)),
            select_source: SelectSource::new(clock.clone(), Arc::clone(&registry)),
            collect_readings: CollectReadings::new(
                clock.clone(),
                Arc::clone(&registry),
                publisher.clone(),
            ),
            get_snapshot: GetSnapshot::new(clock.clone(), registry),
            clock,
            publisher,
        }
    }

    pub fn discover_and_collect(&self, source: &mut dyn SensorSource) -> Result<(), SourceError> {
        self.discover_sensors.execute(source)?;
        self.collect_readings.execute(source)
    }

    pub fn availability_of(&self, sensor: &Sensor) -> Option<Availability> {
        self.get_snapshot
            .execute()
            .sensors
            .into_iter()
            .find(|state| state.sensor == *sensor)
            .map(|state| state.availability)
    }
}
