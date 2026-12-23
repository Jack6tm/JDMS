const DEAD_SENSOR_TEMPERATURE: f64 = 0.0;
const SATURATED_SENSOR_TEMPERATURE: f64 = 127.0;
const HIGHEST_FAN_SPEED: f64 = 30_000.0;
const HIGHEST_FAN_LEVEL: f64 = 200.0;

/// What a sensor measures, which also sets the unit of its values.
///
/// `Temperature` is in degrees Celsius, `FanSpeed` in revolutions per minute
/// and `FanLevel` in percent of the maximum speed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Quantity {
    Temperature,
    FanSpeed,
    FanLevel,
}

impl Quantity {
    /// Tells whether a sensor in working order can report this value.
    ///
    /// A temperature of 0 °C or 127 °C is refused because faulty sensors report
    /// it. A fan at 0 is accepted because it may simply be stopped, and its
    /// level may exceed 100 %.
    ///
    /// # Examples
    ///
    /// ```
    /// use jdms_domain::sensor::Quantity;
    ///
    /// assert!(Quantity::Temperature.accepts(48.0));
    /// assert!(!Quantity::Temperature.accepts(0.0));
    /// assert!(Quantity::FanSpeed.accepts(0.0));
    /// ```
    pub fn accepts(self, value: f64) -> bool {
        match self {
            Self::Temperature => {
                value > DEAD_SENSOR_TEMPERATURE && value < SATURATED_SENSOR_TEMPERATURE
            }
            Self::FanSpeed => (0.0..=HIGHEST_FAN_SPEED).contains(&value),
            Self::FanLevel => (0.0..=HIGHEST_FAN_LEVEL).contains(&value),
        }
    }
}
