use std::sync::Arc;

use jdms_domain::sensor::Sensor;

use crate::monitoring::{
    port::{SensorSource, SourceError},
    state::SensorRegistry,
};

/// Finds the sensors of a source and records them in the registry.
pub struct DiscoverSensors {
    registry: Arc<SensorRegistry>,
}

impl DiscoverSensors {
    /// Creates the use case from the registry that all of them share.
    pub fn new(registry: Arc<SensorRegistry>) -> Self {
        Self { registry }
    }

    /// Finds the sensors of a source, which replace those found before.
    ///
    /// A sensor found again keeps its last reading. All the known sensors are kept
    /// when the source does not answer.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use jdms_application::monitoring::{state::SensorRegistry, usecase::DiscoverSensors};
    /// use jdms_domain::reading::Availability;
    /// use jdms_test_support::{builders::processor_temperature, fakes::FakeSensorSource};
    ///
    /// let mut source = FakeSensorSource::new(
    ///     "hp-wmi",
    ///     [(processor_temperature(), Availability::Measured(48.0))],
    /// );
    /// let registry = Arc::new(SensorRegistry::new(["hp-wmi"]));
    ///
    /// let sensors = DiscoverSensors::new(registry).execute(&mut source)?;
    ///
    /// assert_eq!(sensors, [processor_temperature()]);
    /// # Ok::<(), jdms_application::monitoring::port::SourceError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the [`SourceError`] of [`SensorSource::discover`].
    pub fn execute(&self, source: &mut dyn SensorSource) -> Result<Vec<Sensor>, SourceError> {
        let sensors = source.discover()?;

        self.registry
            .update(source, |known| known.replace_sensors(&sensors));

        Ok(sensors)
    }
}
