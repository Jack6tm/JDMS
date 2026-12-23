use std::time::Duration;

use jdms_domain::{
    reading::{Availability, Reading},
    sensor::{Component, Quantity, Sensor, SensorId},
    time::Moment,
};

use super::SensorState;
use crate::monitoring::port::RawReading;

/// The sensors of a source, each with its last reading.
#[derive(Debug)]
pub(in crate::monitoring) struct MonitoredSource {
    name: &'static str,
    period: Duration,
    sensors: Vec<MonitoredSensor>,
}

impl MonitoredSource {
    /// Creates a source whose sensors are not known yet.
    pub(super) fn new(name: &'static str) -> Self {
        Self {
            name,
            period: Duration::ZERO,
            sensors: Vec::new(),
        }
    }

    /// Returns the name of the source.
    pub(in crate::monitoring) fn name(&self) -> &'static str {
        self.name
    }

    /// Changes the time between two readings, which decides when they are stale.
    pub(super) fn set_period(&mut self, period: Duration) {
        self.period = period;
    }

    /// Returns the sensors, whether they were read or not.
    pub(in crate::monitoring) fn sensors(&self) -> impl Iterator<Item = &Sensor> {
        self.sensors.iter().map(|monitored| &monitored.sensor)
    }

    /// Returns the state at a given moment of the sensors already read.
    pub(in crate::monitoring) fn states_at(
        &self,
        now: Moment,
    ) -> impl Iterator<Item = SensorState> {
        self.sensors.iter().filter_map(move |monitored| {
            Some(SensorState {
                sensor: monitored.sensor.clone(),
                availability: monitored.availability_at(now, self.period)?,
            })
        })
    }

    /// Tells whether the source has a value for a quantity of a component at a
    /// given moment.
    pub(in crate::monitoring) fn measures(
        &self,
        component: Component,
        quantity: Quantity,
        now: Moment,
    ) -> bool {
        self.sensors
            .iter()
            .filter(|monitored| {
                monitored.sensor.component == component && monitored.sensor.quantity == quantity
            })
            .filter_map(|monitored| monitored.availability_at(now, self.period))
            .any(|availability| availability.value().is_some())
    }

    /// Replaces the sensors, and keeps the last reading of those already known.
    pub(in crate::monitoring) fn replace_sensors(&mut self, sensors: &[Sensor]) {
        self.sensors = sensors
            .iter()
            .map(|sensor| MonitoredSensor {
                sensor: sensor.clone(),
                last_reading: self.last_reading(&sensor.id).cloned(),
            })
            .collect();
    }

    /// Records what the source answered about the sensors it was asked for, and
    /// forgets the readings of the other ones.
    pub(in crate::monitoring) fn record(
        &mut self,
        asked: &[Sensor],
        answer: &[RawReading],
        asked_at: Moment,
    ) {
        for monitored in &mut self.sensors {
            monitored.last_reading = asked
                .contains(&monitored.sensor)
                .then(|| monitored.next_reading(answer, asked_at));
        }
    }

    /// Returns the last reading of a sensor, if it was already read.
    fn last_reading(&self, sensor_id: &SensorId) -> Option<&Reading> {
        self.sensors
            .iter()
            .find(|monitored| monitored.sensor.id == *sensor_id)?
            .last_reading
            .as_ref()
    }
}

/// A sensor with its last reading, if it was already read.
#[derive(Debug)]
struct MonitoredSensor {
    sensor: Sensor,
    last_reading: Option<Reading>,
}

impl MonitoredSensor {
    /// Returns what the last reading is worth at a given moment.
    fn availability_at(&self, now: Moment, period: Duration) -> Option<Availability> {
        self.last_reading
            .as_ref()
            .map(|reading| reading.availability_at(now, period))
    }

    /// Creates the next reading from what the source answered.
    ///
    /// Without an answer, the sensor becomes [`Availability::Unreadable`], unless
    /// it is already known to be [`Availability::Absent`].
    fn next_reading(&self, answer: &[RawReading], asked_at: Moment) -> Reading {
        let answered = answer
            .iter()
            .find(|raw_reading| raw_reading.sensor_id == self.sensor.id)
            .map(|raw_reading| raw_reading.availability);
        let known_absent = self
            .availability_at(asked_at, Duration::ZERO)
            .filter(|availability| *availability == Availability::Absent);

        Reading::new(
            &self.sensor,
            answered
                .or(known_absent)
                .unwrap_or(Availability::Unreadable),
            asked_at,
        )
    }
}
