use crate::sensor::{SensorId, SensorIdError};

#[test]
fn should_join_source_and_key_when_both_are_valid() {
    let id = SensorId::new("hp-wmi", "cpu0-temperature").unwrap();

    assert_eq!(id.as_str(), "hp-wmi/cpu0-temperature");
}

#[test]
fn should_give_back_the_same_id_when_its_text_is_parsed() {
    let id = SensorId::new("lhm", "intelcpu/0/temperature/1").unwrap();

    assert_eq!(id.as_str().parse(), Ok(id));
}

#[test]
fn should_refuse_the_source_when_it_has_several_segments() {
    assert_eq!(
        SensorId::new("hp/wmi", "cpu0-temperature"),
        Err(SensorIdError::ForbiddenCharacter('/'))
    );
}

#[test]
fn should_refuse_the_id_when_a_segment_is_empty() {
    assert_eq!(SensorId::new("", "cpu"), Err(SensorIdError::EmptySegment));
    assert_eq!(SensorId::new("lhm", ""), Err(SensorIdError::EmptySegment));
    assert_eq!(
        SensorId::new("lhm", "cpu//0"),
        Err(SensorIdError::EmptySegment)
    );
    assert_eq!(
        "lhm/cpu/".parse::<SensorId>(),
        Err(SensorIdError::EmptySegment)
    );
}

#[test]
fn should_name_the_first_refused_character_when_the_key_is_not_normalised() {
    assert_eq!(
        SensorId::new("hp-wmi", "CPU0 Temperature"),
        Err(SensorIdError::ForbiddenCharacter('C'))
    );
    assert_eq!(
        SensorId::new("hp-wmi", "cpu0 temperature"),
        Err(SensorIdError::ForbiddenCharacter(' '))
    );
    assert_eq!(
        SensorId::new("hp-wmi", "mémoire"),
        Err(SensorIdError::ForbiddenCharacter('é'))
    );
}

#[test]
fn should_refuse_the_text_when_it_has_no_key() {
    assert_eq!("hp-wmi".parse::<SensorId>(), Err(SensorIdError::MissingKey));
    assert_eq!("".parse::<SensorId>(), Err(SensorIdError::MissingKey));
}
