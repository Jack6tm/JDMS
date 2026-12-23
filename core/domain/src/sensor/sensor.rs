use super::{Component, Quantity, SensorId};

/// A sensor found on the PC, with the name its hardware gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sensor {
    pub id: SensorId,
    pub name: String,
    pub component: Component,
    pub quantity: Quantity,
}
