use std::str::FromStr;

use thiserror::Error;

const SEPARATOR: char = '/';

/// The stable identifier of a sensor, such as `hp-wmi/cpu0-temperature`.
///
/// The first segment names the source, the next ones identify the sensor within
/// that source. A segment is made of lowercase ASCII letters, digits and
/// hyphens.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SensorId(String);

impl SensorId {
    /// Creates the identifier of a sensor within a source.
    ///
    /// # Examples
    ///
    /// ```
    /// use jdms_domain::sensor::SensorId;
    ///
    /// let id = SensorId::new("hp-wmi", "cpu0-temperature")?;
    ///
    /// assert_eq!(id.as_str(), "hp-wmi/cpu0-temperature");
    /// # Ok::<(), jdms_domain::sensor::SensorIdError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`SensorIdError::EmptySegment`] when a segment is empty and
    /// [`SensorIdError::ForbiddenCharacter`] when a segment contains anything
    /// but lowercase ASCII letters, digits and hyphens.
    pub fn new(source: &str, key: &str) -> Result<Self, SensorIdError> {
        check_segment(source)?;
        key.split(SEPARATOR).try_for_each(check_segment)?;

        Ok(Self(format!("{source}{SEPARATOR}{key}")))
    }

    /// Returns the identifier as text, which [`str::parse`] reads back.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for SensorId {
    type Err = SensorIdError;

    /// Reads back an identifier written by [`SensorId::as_str`].
    ///
    /// # Errors
    ///
    /// Returns [`SensorIdError::MissingKey`] when the text has a single segment,
    /// and the errors of [`SensorId::new`] otherwise.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (source, key) = text
            .split_once(SEPARATOR)
            .ok_or(SensorIdError::MissingKey)?;

        Self::new(source, key)
    }
}

/// The reason why a text is not a valid [`SensorId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SensorIdError {
    #[error("L'identifiant de sonde ne contient pas de source suivie d'une clé.")]
    MissingKey,
    #[error("L'identifiant de sonde contient une partie vide.")]
    EmptySegment,
    #[error("L'identifiant de sonde contient un caractère interdit : « {0} ».")]
    ForbiddenCharacter(char),
}

/// Checks that a segment is not empty and only contains allowed characters.
///
/// # Errors
///
/// Returns [`SensorIdError::EmptySegment`] or
/// [`SensorIdError::ForbiddenCharacter`] with the first refused character.
fn check_segment(segment: &str) -> Result<(), SensorIdError> {
    if segment.is_empty() {
        return Err(SensorIdError::EmptySegment);
    }

    segment
        .chars()
        .find(|character| !is_allowed(*character))
        .map_or(Ok(()), |character| {
            Err(SensorIdError::ForbiddenCharacter(character))
        })
}

/// Tells whether a character may appear in a segment.
fn is_allowed(character: char) -> bool {
    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
}
