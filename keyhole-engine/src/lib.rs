//! Keyhole's scoring engine: pure functions from competition inputs to results,
//! with no I/O, clock, network or randomness.

pub mod day_scoring;
mod flat;
pub mod flight_analysis;
pub mod geodesy;
pub mod overall_results;
mod ranking;
pub mod task;

/// The version of the engine's algorithms, published with every result.
///
/// It versions only the algorithms, independent of the crate's semantic
/// version and of the configuration that callers pass, and changes whenever the
/// engine scores the same inputs and configuration differently.
pub const ENGINE_VERSION: u32 = 1;
