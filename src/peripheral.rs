//! Peripheral trait — pure Rust interface for custom peripherals.
//!
//! Implement this trait to create custom peripherals that can be attached
//! to the simulator via [`PilotSim::attach_rust_peripheral`].
//!
//! # Example
//!
//! ```rust,ignore
//! use dsp2803xx_sim::Peripheral;
//!
//! struct MyTimer {
//!     counter: u32,
//!     period: u32,
//! }
//!
//! impl Peripheral for MyTimer {
//!     fn name(&self) -> &str { "my_timer" }
//!
//!     fn read(&self, offset: u64, _size: usize) -> u64 {
//!         match offset {
//!             0 => self.counter as u64,
//!             2 => self.period as u64,
//!             _ => 0,
//!         }
//!     }
//!
//!     fn write(&mut self, offset: u64, _size: usize, value: u64) {
//!         match offset {
//!             0 => self.counter = value as u32,
//!             2 => self.period = value as u32,
//!             _ => {}
//!         }
//!     }
//!
//!     fn tick(&mut self, _cycles: u64) {
//!         self.counter = self.counter.wrapping_add(1);
//!         if self.counter >= self.period {
//!             self.counter = 0;
//!         }
//!     }
//! }
//! ```

/// Peripheral trait for custom peripheral implementations.
///
/// Users implement this trait to create peripherals that can be attached
/// to the simulator. The simulator engine will call these methods:
///
/// - [`read`] / [`write`] — when the CPU accesses the peripheral's MMIO region
/// - [`tick`] — periodically during simulation (clock-driven updates)
/// - [`reset`] — when the simulator is reset
pub trait Peripheral: Send {
    /// Peripheral name (for identification/debugging).
    fn name(&self) -> &str;

    /// Read from peripheral register.
    ///
    /// # Arguments
    /// * `offset` - Byte offset from peripheral base address
    /// * `size` - Access size in bytes (1, 2, or 4)
    ///
    /// # Returns
    /// The value read from the register.
    fn read(&self, offset: u64, size: usize) -> u64;

    /// Write to peripheral register.
    ///
    /// # Arguments
    /// * `offset` - Byte offset from peripheral base address
    /// * `size` - Access size in bytes (1, 2, or 4)
    /// * `value` - Value to write
    fn write(&mut self, offset: u64, size: usize, value: u64);

    /// Reset the peripheral to its initial state.
    ///
    /// Called when the simulator is reset.
    fn reset(&mut self) {}

    /// Clock tick callback.
    ///
    /// Called periodically during simulation to update internal state
    /// (timers, counters, etc.)
    ///
    /// # Arguments
    /// * `cycles` - Number of CPU cycles elapsed since last tick
    fn tick(&mut self, _cycles: u64) {}
}
