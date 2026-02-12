//! # dsp2803xx-sim
//!
//! Rust SDK bindings for the PilotSim DSP2803x chip simulator.
//!
//! This crate provides a safe Rust interface to `libpilot_sim.so`, a
//! high-performance embedded system simulator supporting TI C2000 DSP,
//! ARM Cortex-M, and RISC-V architectures.
//!
//! ## Quick Start
//!
//! ```rust,ignore
//! use dsp2803xx_sim::prelude::*;
//!
//! fn main() -> Result<(), FfiError> {
//!     let mut sim = PilotSim::new_dsp2803x()?;
//!     let info = sim.load_firmware("firmware.out")?;
//!     sim.boot(&info)?;
//!     sim.step(10000)?;
//!
//!     let gpio = sim.gpio_read(dsp2803x_gpio::GPADAT)?;
//!     println!("GPIO = 0x{:04X}", gpio);
//!     Ok(())
//! }
//! ```
//!
//! ## Custom Peripheral
//!
//! ```rust,ignore
//! use dsp2803xx_sim::prelude::*;
//!
//! struct MyLed { state: bool }
//!
//! impl Peripheral for MyLed {
//!     fn name(&self) -> &str { "led" }
//!     fn read(&self, _offset: u64, _size: usize) -> u64 { self.state as u64 }
//!     fn write(&mut self, _offset: u64, _size: usize, value: u64) {
//!         self.state = value != 0;
//!     }
//! }
//!
//! let mut sim = PilotSim::new_dsp2803x()?;
//! sim.attach_rust_peripheral("led", 0xA000, 0x10, MyLed { state: false })?;
//! ```

// ==================== Modules ====================

pub mod error;
pub mod types;
pub mod peripheral;
pub mod bridge;
pub mod vtable;
pub mod sim;
pub mod builder;

/// DSP32 register ID constants.
pub mod dsp32_regs;
/// DSP2803x GPIO word address constants.
pub mod dsp2803x_gpio;

// ==================== FFI Declarations ====================

/// Raw FFI bindings to `libpilot_sim.so`.
///
/// These are **not** intended for direct use — prefer the safe wrappers
/// in [`sim::PilotSim`] and [`builder::ChipBuilder`].
pub mod ffi {
    use std::os::raw::{c_char, c_void};

    /// Opaque handle to the chip simulator.
    #[repr(C)]
    pub struct PilotSimHandle {
        _private: [u8; 0],
    }

    /// Opaque handle to firmware load info.
    #[repr(C)]
    pub struct LoadInfoHandle {
        _private: [u8; 0],
    }

    /// Opaque handle to ChipBuilder.
    #[repr(C)]
    pub struct BuilderHandle {
        _private: [u8; 0],
    }

    /// C-compatible peripheral vtable.
    #[repr(C)]
    pub struct CPeripheralVtable {
        pub read: Option<extern "C" fn(ctx: *mut c_void, offset: u64, size: usize) -> u64>,
        pub write: Option<extern "C" fn(ctx: *mut c_void, offset: u64, size: usize, value: u64)>,
        pub reset: Option<extern "C" fn(ctx: *mut c_void)>,
        pub tick: Option<extern "C" fn(ctx: *mut c_void, cycles: u64)>,
    }

    #[link(name = "pilot_sim")]
    extern "C" {
        // Creation / Destruction
        pub fn pilot_sim_create_dsp2803x() -> *mut PilotSimHandle;
        pub fn pilot_sim_create_dsp28035() -> *mut PilotSimHandle;
        pub fn pilot_sim_create_from_repl(repl_path: *const c_char) -> *mut PilotSimHandle;
        pub fn pilot_sim_destroy(handle: *mut PilotSimHandle);

        // Firmware loading
        pub fn pilot_sim_load_firmware(
            handle: *mut PilotSimHandle,
            firmware_path: *const c_char,
        ) -> *mut LoadInfoHandle;
        pub fn pilot_sim_destroy_load_info(handle: *mut LoadInfoHandle);

        // Boot
        pub fn pilot_sim_boot(
            handle: *mut PilotSimHandle,
            load_info: *mut LoadInfoHandle,
        ) -> i32;

        // Execution control
        pub fn pilot_sim_step(handle: *mut PilotSimHandle, count: u64) -> i32;
        pub fn pilot_sim_start(handle: *mut PilotSimHandle, timeout_us: u64) -> i32;
        pub fn pilot_sim_start_at(
            handle: *mut PilotSimHandle,
            start_addr: u64,
            timeout_us: u64,
        ) -> i32;
        pub fn pilot_sim_run_until(
            handle: *mut PilotSimHandle,
            until_addr: u64,
            timeout_us: u64,
        ) -> i32;
        pub fn pilot_sim_stop(handle: *mut PilotSimHandle) -> i32;
        pub fn pilot_sim_reset(handle: *mut PilotSimHandle) -> i32;

        // Memory operations
        pub fn pilot_sim_mem_read(
            handle: *mut PilotSimHandle,
            addr: u64,
            buf: *mut u8,
            len: usize,
        ) -> i32;
        pub fn pilot_sim_mem_write(
            handle: *mut PilotSimHandle,
            addr: u64,
            data: *const u8,
            len: usize,
        ) -> i32;
        // Register operations
        pub fn pilot_sim_reg_read(
            handle: *mut PilotSimHandle,
            reg: i32,
            value: *mut u64,
        ) -> i32;
        pub fn pilot_sim_reg_write(
            handle: *mut PilotSimHandle,
            reg: i32,
            value: u64,
        ) -> i32;

        // GPIO operations
        pub fn pilot_sim_gpio_read(
            handle: *mut PilotSimHandle,
            gpio_addr: u64,
            value: *mut u16,
        ) -> i32;
        pub fn pilot_sim_gpio_write(
            handle: *mut PilotSimHandle,
            gpio_addr: u64,
            value: u16,
        ) -> i32;
        pub fn pilot_sim_gpio_toggle(handle: *mut PilotSimHandle, gpio_addr: u64) -> i32;

        // Query
        pub fn pilot_sim_get_state(handle: *mut PilotSimHandle) -> i32;
        pub fn pilot_sim_get_last_error() -> *const c_char;
        pub fn pilot_sim_version() -> *const c_char;

        // Time-Travel Debugging
        pub fn pilot_sim_tt_enable(handle: *mut PilotSimHandle) -> i32;
        pub fn pilot_sim_tt_disable(handle: *mut PilotSimHandle) -> i32;
        pub fn pilot_sim_tt_is_enabled(handle: *mut PilotSimHandle) -> i32;
        pub fn pilot_sim_snapshot(
            handle: *mut PilotSimHandle,
            out_state_id: *mut u64,
        ) -> i32;
        pub fn pilot_sim_back(
            handle: *mut PilotSimHandle,
            steps: usize,
            out_actual: *mut usize,
        ) -> i32;
        pub fn pilot_sim_forward(handle: *mut PilotSimHandle) -> i32;
        pub fn pilot_sim_seek(handle: *mut PilotSimHandle, state_id: u64) -> i32;
        pub fn pilot_sim_fork(
            handle: *mut PilotSimHandle,
            out_state_id: *mut u64,
        ) -> i32;
        pub fn pilot_sim_checkpoint(
            handle: *mut PilotSimHandle,
            label: *const c_char,
            out_state_id: *mut u64,
        ) -> i32;
        pub fn pilot_sim_history_len(handle: *mut PilotSimHandle) -> i64;
        pub fn pilot_sim_cursor_depth(handle: *mut PilotSimHandle) -> i64;
        pub fn pilot_sim_export_history(handle: *mut PilotSimHandle) -> *mut c_char;
        pub fn pilot_sim_free_string(ptr: *mut c_char);
        pub fn pilot_sim_tt_gc(
            handle: *mut PilotSimHandle,
            out_freed: *mut usize,
        ) -> i32;
    }
}

// ==================== Prelude ====================

/// Convenient re-exports for common usage.
pub mod prelude {
    pub use crate::builder::ChipBuilder;
    pub use crate::dsp2803x_gpio;
    pub use crate::dsp32_regs;
    pub use crate::error::{FfiError, FfiResult};
    pub use crate::peripheral::Peripheral;
    pub use crate::sim::PilotSim;
    pub use crate::types::{Arch, LoadInfo, SimState};
    pub use crate::vtable::PeripheralVtable;
}

// ==================== Top-level Re-exports ====================

pub use error::{FfiError, FfiResult};
pub use peripheral::Peripheral;
pub use sim::PilotSim;
pub use builder::ChipBuilder;
pub use types::{Arch, LoadInfo, SimState};
pub use vtable::PeripheralVtable;
