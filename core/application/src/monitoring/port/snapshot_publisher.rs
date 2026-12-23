use crate::monitoring::state::Snapshot;

/// Shows the state of the sensors outside the core, for example in the window.
///
/// # Examples
///
/// ```
/// use jdms_application::monitoring::{port::SnapshotPublisher, state::Snapshot};
///
/// struct Console;
///
/// impl SnapshotPublisher for Console {
///     fn publish(&self, snapshot: &Snapshot) {
///         println!("{} sondes", snapshot.sensors.len());
///     }
/// }
/// ```
pub trait SnapshotPublisher: Send + Sync {
    /// Announces the latest state of the sensors.
    ///
    /// The call must return quickly, because the readings wait for it. A state
    /// that cannot be delivered is dropped, since a newer one follows.
    fn publish(&self, snapshot: &Snapshot);
}
