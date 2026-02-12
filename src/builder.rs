//! ChipBuilder — builder for constructing a custom simulator.
//!
//! **Note**: ChipBuilder requires `pilot_sim_builder_*` symbols that are
//! not yet exported by the current `libpilot_sim.so`. All methods return
//! an error. This will be enabled in a future library release.

use std::fmt;

use crate::error::{FfiError, FfiResult};
use crate::types::Arch;

/// Builder for constructing a custom simulator.
///
/// **Not yet available** — the current `libpilot_sim.so` does not export
/// the required `pilot_sim_builder_*` symbols. [`ChipBuilder::new`]
/// returns [`FfiError::Library`]. This will be enabled in a future release.
///
/// # Planned Usage
///
/// ```rust,ignore
/// use dsp2803xx_sim::prelude::*;
///
/// let mut builder = ChipBuilder::new(Arch::Dsp32)?;
/// builder.add_memory(0x0000, 0x10000, Some("SARAM"))?;
/// let mut sim = builder.build()?;
/// ```
pub struct ChipBuilder {
    _private: (),
}

impl ChipBuilder {
    /// Create a new builder for the specified architecture.
    ///
    /// **Currently unavailable** — returns an error.
    pub fn new(_arch: Arch) -> FfiResult<Self> {
        Err(FfiError::Library(
            "ChipBuilder is not yet supported by the current libpilot_sim.so".into(),
        ))
    }

    /// Add a memory region.
    ///
    /// **Currently unavailable** — returns an error.
    pub fn add_memory(
        &mut self,
        _base: u64,
        _size: usize,
        _name: Option<&str>,
    ) -> FfiResult<()> {
        Err(FfiError::Library(
            "ChipBuilder is not yet supported by the current libpilot_sim.so".into(),
        ))
    }

    /// Consume the builder and produce a [`PilotSim`](crate::sim::PilotSim) instance.
    ///
    /// **Currently unavailable** — returns an error.
    pub fn build(self) -> FfiResult<crate::sim::PilotSim> {
        Err(FfiError::Library(
            "ChipBuilder is not yet supported by the current libpilot_sim.so".into(),
        ))
    }
}

impl fmt::Debug for ChipBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChipBuilder").finish()
    }
}
