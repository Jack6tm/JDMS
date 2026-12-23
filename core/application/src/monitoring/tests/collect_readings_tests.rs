use std::{
    hint,
    sync::{
        Arc, Barrier,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    thread,
    time::Duration,
};

use jdms_application::{
    clock::Clock,
    monitoring::{
        port::{RawReading, SensorSource, SnapshotPublisher, SourceError},
        state::{SensorRegistry, Snapshot},
        usecase::{CollectReadings, DiscoverSensors},
    },
};
use jdms_domain::{
    reading::Availability,
    sensor::{Component, Quantity, Sensor},
    time::Moment,
};
use jdms_test_support::{
    builders::{
        graphics_card_temperature, moment, processor_fan, processor_temperature, raw_reading,
        sensor,
    },
    fakes::{FakeClock, FakeSensorSource, FakeSnapshotPublisher},
};

use super::setup::Setup;

fn hp_source(temperature: Availability, fan: Availability) -> FakeSensorSource {
    FakeSensorSource::new(
        "hp-wmi",
        [
            (processor_temperature(), temperature),
            (processor_fan(), fan),
        ],
    )
}

fn working_hp_source() -> FakeSensorSource {
    hp_source(Availability::Measured(48.0), Availability::Measured(900.0))
}

fn lhm_processor_temperature() -> Sensor {
    sensor(
        "lhm/cpu/0/temperature/0",
        Component::Processor,
        Quantity::Temperature,
    )
}

struct SlowSource {
    clock: Arc<FakeClock>,
    delay: Duration,
    source: FakeSensorSource,
}

impl SensorSource for SlowSource {
    fn name(&self) -> &'static str {
        self.source.name()
    }

    fn period(&self) -> Duration {
        self.source.period()
    }

    fn discover(&mut self) -> Result<Vec<Sensor>, SourceError> {
        self.source.discover()
    }

    fn read(&mut self) -> Result<Vec<RawReading>, SourceError> {
        self.clock.advance(self.delay);
        self.source.read()
    }
}

#[derive(Default)]
struct UnevenClock(AtomicU32);

impl Clock for UnevenClock {
    fn now(&self) -> Moment {
        let tick = self.0.fetch_add(1, Ordering::SeqCst);

        if tick.is_multiple_of(3) {
            (0..2_000).for_each(|_| hint::spin_loop());
        }

        moment(tick)
    }
}

#[derive(Default)]
struct PublisherFailingOnce {
    has_failed: AtomicBool,
    publisher: FakeSnapshotPublisher,
}

impl SnapshotPublisher for PublisherFailingOnce {
    fn publish(&self, snapshot: &Snapshot) {
        assert!(
            self.has_failed.swap(true, Ordering::SeqCst),
            "first publication refused"
        );
        self.publisher.publish(snapshot);
    }
}

#[test]
fn should_publish_the_measured_values_when_the_source_answers() {
    let setup = Setup::new(["hp-wmi"]);

    setup
        .discover_and_collect(&mut working_hp_source())
        .expect("a source in working order");

    let published = setup.publisher.snapshots();
    assert_eq!(published, [setup.get_snapshot.execute()]);
    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Measured(48.0))
    );
    assert_eq!(
        setup.availability_of(&processor_fan()),
        Some(Availability::Measured(900.0))
    );
}

#[test]
fn should_replace_the_value_when_the_source_is_read_again() {
    let setup = Setup::new(["hp-wmi"]);
    let mut source = working_hp_source();
    setup
        .discover_and_collect(&mut source)
        .expect("a source in working order");
    source.readings = Ok(vec![
        raw_reading(&processor_temperature(), Availability::Measured(51.0)),
        raw_reading(&processor_fan(), Availability::Measured(1_200.0)),
    ]);

    setup
        .collect_readings
        .execute(&mut source)
        .expect("a source in working order");

    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Measured(51.0))
    );
    assert_eq!(
        setup.availability_of(&processor_fan()),
        Some(Availability::Measured(1_200.0))
    );
}

#[test]
fn should_stay_absent_when_the_sensor_is_not_fitted() {
    let setup = Setup::new(["hp-wmi"]);

    setup
        .discover_and_collect(&mut hp_source(
            Availability::Measured(48.0),
            Availability::Absent,
        ))
        .expect("a source in working order");

    assert_eq!(
        setup.availability_of(&processor_fan()),
        Some(Availability::Absent)
    );
}

#[test]
fn should_check_the_value_against_the_quantity_when_both_sensors_give_zero() {
    let setup = Setup::new(["hp-wmi"]);

    setup
        .discover_and_collect(&mut hp_source(
            Availability::Measured(0.0),
            Availability::Measured(0.0),
        ))
        .expect("a source in working order");

    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Unreadable)
    );
    assert_eq!(
        setup.availability_of(&processor_fan()),
        Some(Availability::Measured(0.0))
    );
}

#[test]
fn should_be_unreadable_when_the_source_leaves_the_sensor_out() {
    let setup = Setup::new(["hp-wmi"]);
    let mut source = working_hp_source();
    source.readings = Ok(vec![raw_reading(
        &processor_fan(),
        Availability::Measured(900.0),
    )]);

    setup
        .discover_and_collect(&mut source)
        .expect("a source in working order");

    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Unreadable)
    );
    assert_eq!(
        setup.availability_of(&processor_fan()),
        Some(Availability::Measured(900.0))
    );
}

#[test]
fn should_ignore_the_reading_when_its_sensor_was_never_found() {
    let setup = Setup::new(["hp-wmi"]);
    let mut source = working_hp_source();
    source.sensors = Ok(vec![processor_temperature()]);

    setup
        .discover_and_collect(&mut source)
        .expect("a source in working order");

    assert_eq!(setup.get_snapshot.execute().sensors.len(), 1);
    assert_eq!(setup.availability_of(&processor_fan()), None);
}

#[test]
fn should_publish_unreadable_sensors_and_return_the_error_when_the_source_fails() {
    let setup = Setup::new(["hp-wmi"]);
    let failure = SourceError("WMI injoignable".to_owned());
    let mut source = working_hp_source();
    setup
        .discover_and_collect(&mut source)
        .expect("a source in working order");
    source.readings = Err(failure.clone());

    let outcome = setup.collect_readings.execute(&mut source);

    assert_eq!(outcome, Err(failure));
    let published = setup.publisher.snapshots();
    assert_eq!(published.last(), Some(&setup.get_snapshot.execute()));
    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Unreadable)
    );
    assert_eq!(
        setup.availability_of(&processor_fan()),
        Some(Availability::Unreadable)
    );
}

#[test]
fn should_stay_absent_when_the_source_fails_afterwards() {
    let setup = Setup::new(["hp-wmi"]);
    let mut source = hp_source(Availability::Measured(48.0), Availability::Absent);
    setup
        .discover_and_collect(&mut source)
        .expect("a source in working order");
    source.readings = Err(SourceError("WMI injoignable".to_owned()));

    setup
        .collect_readings
        .execute(&mut source)
        .expect_err("a source that stopped answering");

    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Unreadable)
    );
    assert_eq!(
        setup.availability_of(&processor_fan()),
        Some(Availability::Absent)
    );
}

#[test]
fn should_follow_the_hardware_when_an_absent_sensor_is_fitted() {
    let setup = Setup::new(["hp-wmi"]);
    let mut source = hp_source(Availability::Measured(48.0), Availability::Absent);
    setup
        .discover_and_collect(&mut source)
        .expect("a source in working order");
    source.readings = Ok(vec![
        raw_reading(&processor_temperature(), Availability::Measured(48.0)),
        raw_reading(&processor_fan(), Availability::Unreadable),
    ]);

    setup
        .collect_readings
        .execute(&mut source)
        .expect("a source in working order");

    assert_eq!(
        setup.availability_of(&processor_fan()),
        Some(Availability::Unreadable)
    );
}

#[test]
fn should_keep_the_other_sources_when_one_of_them_fails() {
    let setup = Setup::new(["hp-wmi", "nvml"]);
    let mut nvidia = FakeSensorSource::new(
        "nvml",
        [(graphics_card_temperature(), Availability::Measured(62.0))],
    );
    setup
        .discover_and_collect(&mut working_hp_source())
        .expect("a source in working order");
    setup
        .discover_and_collect(&mut nvidia)
        .expect("a source in working order");
    nvidia.readings = Err(SourceError("pilote arrêté".to_owned()));

    setup
        .collect_readings
        .execute(&mut nvidia)
        .expect_err("a source that stopped answering");

    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Measured(48.0))
    );
    assert_eq!(
        setup.availability_of(&graphics_card_temperature()),
        Some(Availability::Unreadable)
    );
}

#[test]
fn should_date_the_value_from_the_question_when_the_answer_is_slow() {
    let setup = Setup::new(["hp-wmi"]);
    let mut source = SlowSource {
        clock: Arc::clone(&setup.clock),
        delay: Duration::from_millis(3_001),
        source: working_hp_source(),
    };

    setup
        .discover_and_collect(&mut source)
        .expect("a source in working order");

    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Stale)
    );
}

#[test]
fn should_follow_the_new_period_when_the_source_changes_it() {
    let setup = Setup::new(["hp-wmi"]);
    let mut source = working_hp_source();
    setup
        .discover_and_collect(&mut source)
        .expect("a source in working order");
    source.period = Duration::from_secs(10);
    setup
        .collect_readings
        .execute(&mut source)
        .expect("a source in working order");

    setup.clock.advance(Duration::from_secs(30));

    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Measured(48.0))
    );
}

#[test]
fn should_leave_the_source_alone_when_a_preferred_one_reads_everything() {
    let setup = Setup::new(["hp-wmi", "lhm"]);
    let mut lhm = FakeSensorSource::new(
        "lhm",
        [(lhm_processor_temperature(), Availability::Measured(47.0))],
    );
    setup
        .discover_and_collect(&mut lhm)
        .expect("a source in working order");
    setup
        .discover_and_collect(&mut working_hp_source())
        .expect("a source in working order");

    setup
        .collect_readings
        .execute(&mut lhm)
        .expect("a source in working order");

    assert_eq!(lhm.read_count, 1);
    assert_eq!(setup.availability_of(&lhm_processor_temperature()), None);
    assert_eq!(
        setup.availability_of(&processor_temperature()),
        Some(Availability::Measured(48.0))
    );
}

#[test]
fn should_forget_the_old_value_when_the_source_was_left_out_meanwhile() {
    let setup = Setup::new(["hp-wmi", "lhm"]);
    let mut hp = working_hp_source();
    let mut lhm = FakeSensorSource::new(
        "lhm",
        [(lhm_processor_temperature(), Availability::Measured(47.0))],
    );
    setup
        .discover_and_collect(&mut lhm)
        .expect("a source in working order");
    setup
        .discover_and_collect(&mut hp)
        .expect("a source in working order");
    setup
        .collect_readings
        .execute(&mut lhm)
        .expect("a source in working order");
    hp.sensors = Ok(Vec::new());

    setup
        .discover_sensors
        .execute(&mut hp)
        .expect("a source in working order");

    assert!(setup.get_snapshot.execute().sensors.is_empty());
}

#[test]
fn should_publish_an_empty_state_when_there_is_nothing_to_read() {
    let setup = Setup::new(["hp-wmi"]);
    let mut source = FakeSensorSource::new("hp-wmi", []);

    setup
        .discover_and_collect(&mut source)
        .expect("missing hardware is not an error");

    assert_eq!(source.read_count, 0);
    assert_eq!(setup.publisher.snapshots(), [setup.get_snapshot.execute()]);
}

#[test]
fn should_keep_publishing_when_the_publisher_panicked_in_another_thread() {
    let publisher = Arc::new(PublisherFailingOnce::default());
    let collect_readings = CollectReadings::new(
        Arc::new(FakeClock::stopped_at(moment(0))),
        Arc::new(SensorRegistry::new(["hp-wmi", "nvml"])),
        publisher.clone(),
    );
    let first_outcome = thread::scope(|scope| {
        scope
            .spawn(|| collect_readings.execute(&mut FakeSensorSource::new("hp-wmi", [])))
            .join()
    });

    let second_outcome = collect_readings.execute(&mut FakeSensorSource::new("nvml", []));

    assert!(first_outcome.is_err());
    assert_eq!(second_outcome, Ok(()));
    assert_eq!(publisher.publisher.snapshots().len(), 1);
}

#[test]
fn should_publish_the_latest_state_last_when_two_threads_collect_at_once() {
    const READINGS: usize = 500;
    let start = Barrier::new(2);
    let publisher = Arc::new(FakeSnapshotPublisher::default());
    let registry = Arc::new(SensorRegistry::new(["hp-wmi", "nvml"]));
    let discover_sensors = DiscoverSensors::new(Arc::clone(&registry));
    let collect_readings = CollectReadings::new(
        Arc::new(UnevenClock::default()),
        registry,
        publisher.clone(),
    );

    thread::scope(|scope| {
        for (name, sensor) in [
            ("hp-wmi", processor_temperature()),
            ("nvml", graphics_card_temperature()),
        ] {
            let (start, discover_sensors, collect_readings) =
                (&start, &discover_sensors, &collect_readings);

            scope.spawn(move || {
                start.wait();
                let mut source =
                    FakeSensorSource::new(name, [(sensor, Availability::Measured(48.0))]);
                discover_sensors
                    .execute(&mut source)
                    .expect("a source in working order");

                for _ in 0..READINGS {
                    collect_readings
                        .execute(&mut source)
                        .expect("a source in working order");
                }
            });
        }
    });

    let published = publisher.snapshots();
    assert_eq!(published.len(), 2 * READINGS);
    assert!(published.is_sorted_by_key(|snapshot| snapshot.taken_at.monotonic));
    assert!(
        published
            .last()
            .is_some_and(|snapshot| snapshot.sensors.len() == 2)
    );
}
