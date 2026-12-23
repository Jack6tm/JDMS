use super::Availability;
use crate::sensor::Quantity;

/// Replaces a measured value by [`Availability::Unreadable`] when
/// [`Quantity::accepts`] refuses it.
pub(super) fn validate(availability: Availability, quantity: Quantity) -> Availability {
    match availability {
        Availability::Measured(value) if !quantity.accepts(value) => Availability::Unreadable,
        _ => availability,
    }
}
