#![allow(
    clippy::expect_used,
    reason = "only tests link this crate, and a broken expectation must stop them"
)]

pub mod builders;
pub mod contract;
pub mod fakes;
