use jdms_application::monitoring::{port::SnapshotPublisher, state::Snapshot};

use crate::{builders::moment, fakes::FakeSnapshotPublisher};

fn empty_snapshot(millis: u32) -> Snapshot {
    Snapshot {
        taken_at: moment(millis),
        sensors: Vec::new(),
    }
}

#[test]
fn should_remember_the_states_in_order_when_published() {
    let publisher = FakeSnapshotPublisher::default();

    publisher.publish(&empty_snapshot(1_000));
    publisher.publish(&empty_snapshot(2_000));

    assert_eq!(
        publisher.snapshots(),
        [empty_snapshot(1_000), empty_snapshot(2_000)]
    );
}
