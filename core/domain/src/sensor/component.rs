/// The part of the PC a sensor watches.
///
/// `Other` covers the sensors whose name does not match any known part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Component {
    Processor,
    GraphicsCard,
    Memory,
    Storage,
    Chassis,
    Other,
}
