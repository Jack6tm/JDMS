use std::sync::Mutex;

use jdms_application::monitoring::{port::SnapshotPublisher, state::Snapshot};

/// A [`SnapshotPublisher`] that remembers what it was given.
#[derive(Debug, Default)]
pub struct FakeSnapshotPublisher {
    snapshots: Mutex<Vec<Snapshot>>,
}

impl FakeSnapshotPublisher {
    /// Returns the published states, the oldest first.
    pub fn snapshots(&self) -> Vec<Snapshot> {
        self.snapshots
            .lock()
            .expect("a publisher no test broke")
            .clone()
    }
}

impl SnapshotPublisher for FakeSnapshotPublisher {
    fn publish(&self, snapshot: &Snapshot) {
        self.snapshots
            .lock()
            .expect("a publisher no test broke")
            .push(snapshot.clone());
    }
}
