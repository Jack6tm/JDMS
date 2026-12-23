use std::sync::Arc;

use super::select_source::is_measured_by;
use crate::{
    clock::Clock,
    monitoring::state::{SensorRegistry, Snapshot},
};

/// Gives the current state of the sensors, without reading them again.
pub struct GetSnapshot {
    clock: Arc<dyn Clock>,
    registry: Arc<SensorRegistry>,
}

impl GetSnapshot {
    /// Creates the use case from the registry that all of them share.
    pub fn new(clock: Arc<dyn Clock>, registry: Arc<SensorRegistry>) -> Self {
        Self { clock, registry }
    }

    /// Returns the state of the sensors already read, the preferred source first.
    ///
    /// The sensors left out by [`SelectSource`](super::SelectSource) are not part
    /// of it, so nothing is shown twice. It is empty on a PC where no source finds
    /// a sensor.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use jdms_application::monitoring::{state::SensorRegistry, usecase::GetSnapshot};
    /// use jdms_test_support::{builders::moment, fakes::FakeClock};
    ///
    /// let clock = Arc::new(FakeClock::stopped_at(moment(0)));
    /// let registry = Arc::new(SensorRegistry::new(["hp-wmi", "nvml"]));
    ///
    /// let snapshot = GetSnapshot::new(clock, registry).execute();
    ///
    /// assert!(snapshot.sensors.is_empty());
    /// ```
    pub fn execute(&self) -> Snapshot {
        let taken_at = self.clock.now();
        let sensors = self.registry.read(|sources| {
            sources
                .iter()
                .enumerate()
                .flat_map(|(rank, source)| {
                    source.states_at(taken_at).filter(move |state| {
                        !is_measured_by(&sources[..rank], &state.sensor, taken_at)
                    })
                })
                .collect()
        });

        Snapshot { taken_at, sensors }
    }
}
