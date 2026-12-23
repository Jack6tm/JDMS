use std::sync::{Mutex, MutexGuard, PoisonError};

use super::MonitoredSource;
use crate::monitoring::port::SensorSource;

/// The sensors and the last readings of all the sources, the preferred source
/// first.
///
/// The use cases share a single registry, which each source fills from its own
/// thread.
#[derive(Debug)]
pub struct SensorRegistry {
    sources: Mutex<Vec<MonitoredSource>>,
}

impl SensorRegistry {
    /// Creates an empty registry from the names of the sources, the preferred
    /// one first.
    ///
    /// A source that is not in the list comes after the others.
    pub fn new(source_names: impl IntoIterator<Item = &'static str>) -> Self {
        let sources = source_names.into_iter().map(MonitoredSource::new).collect();

        Self {
            sources: Mutex::new(sources),
        }
    }

    /// Looks at all the sources, in order of preference.
    pub(in crate::monitoring) fn read<T>(&self, query: impl FnOnce(&[MonitoredSource]) -> T) -> T {
        query(&self.lock())
    }

    /// Changes what is known about a source, and takes note of its period.
    pub(in crate::monitoring) fn update(
        &self,
        source: &dyn SensorSource,
        change: impl FnOnce(&mut MonitoredSource),
    ) {
        let (name, period) = (source.name(), source.period());
        let mut sources = self.lock();

        if !sources.iter().any(|known| known.name() == name) {
            sources.push(MonitoredSource::new(name));
        }

        if let Some(known) = sources.iter_mut().find(|known| known.name() == name) {
            known.set_period(period);
            change(known);
        }
    }

    /// Gives access to the sources, even after another thread panicked.
    fn lock(&self) -> MutexGuard<'_, Vec<MonitoredSource>> {
        self.sources.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
