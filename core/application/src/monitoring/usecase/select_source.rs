use std::sync::Arc;

use jdms_domain::{sensor::Sensor, time::Moment};

use crate::{
    clock::Clock,
    monitoring::state::{MonitoredSource, SensorRegistry},
};

/// Chooses which source reads each part of the PC.
///
/// Two sources may measure the same thing, such as the temperature of the
/// processor. Only the preferred one is used, for as long as it gives a value.
pub struct SelectSource {
    clock: Arc<dyn Clock>,
    registry: Arc<SensorRegistry>,
}

impl SelectSource {
    /// Creates the use case from the registry that all of them share.
    pub fn new(clock: Arc<dyn Clock>, registry: Arc<SensorRegistry>) -> Self {
        Self { clock, registry }
    }

    /// Returns the sensors that a source has to read.
    ///
    /// A sensor is left out while a preferred source has a value for the same
    /// quantity of the same component. An absent, unreadable or stale sensor has
    /// none, so the next source takes over. There is nothing to read for a source
    /// whose sensors were not discovered.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use jdms_application::monitoring::{
    ///     state::SensorRegistry,
    ///     usecase::{CollectReadings, DiscoverSensors, SelectSource},
    /// };
    /// use jdms_domain::{
    ///     reading::Availability,
    ///     sensor::{Component, Quantity},
    /// };
    /// use jdms_test_support::{
    ///     builders::{moment, processor_temperature, sensor},
    ///     fakes::{FakeClock, FakeSensorSource, FakeSnapshotPublisher},
    /// };
    ///
    /// let value = Availability::Measured(48.0);
    /// let package = sensor("lhm/cpu/0", Component::Processor, Quantity::Temperature);
    /// let disk = sensor("lhm/disk/0", Component::Storage, Quantity::Temperature);
    /// let mut hp = FakeSensorSource::new("hp-wmi", [(processor_temperature(), value)]);
    /// let mut lhm = FakeSensorSource::new("lhm", [(package, value), (disk.clone(), value)]);
    ///
    /// let clock = Arc::new(FakeClock::stopped_at(moment(0)));
    /// let registry = Arc::new(SensorRegistry::new(["hp-wmi", "lhm"]));
    /// let publisher = Arc::new(FakeSnapshotPublisher::default());
    /// let discover_sensors = DiscoverSensors::new(registry.clone());
    /// discover_sensors.execute(&mut hp)?;
    /// discover_sensors.execute(&mut lhm)?;
    /// CollectReadings::new(clock.clone(), registry.clone(), publisher).execute(&mut hp)?;
    ///
    /// assert_eq!(SelectSource::new(clock, registry).execute("lhm"), [disk]);
    /// # Ok::<(), jdms_application::monitoring::port::SourceError>(())
    /// ```
    pub fn execute(&self, source_name: &str) -> Vec<Sensor> {
        let now = self.clock.now();

        self.registry.read(|sources| {
            let Some(rank) = sources
                .iter()
                .position(|source| source.name() == source_name)
            else {
                return Vec::new();
            };

            sources[rank]
                .sensors()
                .filter(|sensor| !is_measured_by(&sources[..rank], sensor, now))
                .cloned()
                .collect()
        })
    }
}

/// Tells whether one of the sources has a value for the same quantity of the
/// same component as a sensor.
pub(super) fn is_measured_by(sources: &[MonitoredSource], sensor: &Sensor, now: Moment) -> bool {
    sources
        .iter()
        .any(|source| source.measures(sensor.component, sensor.quantity, now))
}
