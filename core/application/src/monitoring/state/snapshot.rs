use jdms_domain::{reading::Availability, sensor::Sensor, time::Moment};

/// The state of the sensors at a given moment.
///
/// A sensor that was never read is not part of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub taken_at: Moment,
    pub sensors: Vec<SensorState>,
}

/// A sensor and what its last reading is worth.
#[derive(Debug, Clone, PartialEq)]
pub struct SensorState {
    pub sensor: Sensor,
    pub availability: Availability,
}
