use jdms_domain::sensor::{Component, Quantity, Sensor};

/// Creates a sensor whose name is its identifier.
///
/// # Examples
///
/// ```
/// use jdms_domain::sensor::{Component, Quantity};
/// use jdms_test_support::builders::sensor;
///
/// let disk = sensor("lhm/disk/0", Component::Storage, Quantity::Temperature);
///
/// assert_eq!(disk.id.as_str(), "lhm/disk/0");
/// ```
///
/// # Panics
///
/// Panics when the text is not a valid [`SensorId`](jdms_domain::sensor::SensorId).
pub fn sensor(id: &str, component: Component, quantity: Quantity) -> Sensor {
    Sensor {
        id: id.parse().expect("a valid sensor id"),
        name: id.to_owned(),
        component,
        quantity,
    }
}

/// Creates the temperature sensor of the processor, as an HP PC reports it.
pub fn processor_temperature() -> Sensor {
    sensor(
        "hp-wmi/cpu0-temperature",
        Component::Processor,
        Quantity::Temperature,
    )
}

/// Creates the speed sensor of the processor fan, as an HP PC reports it.
pub fn processor_fan() -> Sensor {
    sensor("hp-wmi/cpu0-fan", Component::Processor, Quantity::FanSpeed)
}

/// Creates the temperature sensor of an NVIDIA graphics card.
pub fn graphics_card_temperature() -> Sensor {
    sensor(
        "nvml/gpu0/temperature",
        Component::GraphicsCard,
        Quantity::Temperature,
    )
}
