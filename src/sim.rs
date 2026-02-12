//! PilotSim — safe wrapper for the chip simulator.

use std::ffi::CString;
use std::fmt;

use crate::error::{FfiError, FfiResult};
use crate::ffi;
use crate::peripheral::Peripheral;
use crate::types::{LoadInfo, SimState};

// ==================== Internal Helpers ====================

#[inline]
fn check_ret(ret: i32) -> FfiResult<()> {
    if ret == 0 {
        Ok(())
    } else {
        Err(FfiError::Library(get_last_error_string()))
    }
}

#[inline]
fn check_ptr<T>(ptr: *mut T) -> FfiResult<*mut T> {
    if ptr.is_null() {
        Err(FfiError::Library(get_last_error_string()))
    } else {
        Ok(ptr)
    }
}

#[inline]
fn to_cstring(s: &str) -> FfiResult<CString> {
    CString::new(s).map_err(|e| FfiError::NulByte(e.to_string()))
}

fn get_last_error_string() -> String {
    unsafe {
        let ptr = ffi::pilot_sim_get_last_error();
        if ptr.is_null() {
            "Unknown error".to_string()
        } else {
            std::ffi::CStr::from_ptr(ptr)
                .to_string_lossy()
                .into_owned()
        }
    }
}

// ==================== PilotSim ====================

/// PilotSim — safe wrapper for the chip simulator.
///
/// Provides an idiomatic Rust interface to the PilotSim C FFI.
/// The simulator handle is automatically destroyed when dropped.
pub struct PilotSim {
    handle: *mut ffi::PilotSimHandle,
}

// SAFETY: Single-owner, movable.
unsafe impl Send for PilotSim {}

impl fmt::Debug for PilotSim {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PilotSim")
            .field("handle", &self.handle)
            .field("state", &self.state())
            .finish()
    }
}

impl PilotSim {
    // ========== Creation ==========

    /// Create a DSP2803x simulator with default configuration.
    pub fn new_dsp2803x() -> FfiResult<Self> {
        let handle = unsafe { ffi::pilot_sim_create_dsp2803x() };
        check_ptr(handle).map(|h| PilotSim { handle: h })
    }

    /// Create a DSP28035 simulator with default configuration.
    pub fn new_dsp28035() -> FfiResult<Self> {
        let handle = unsafe { ffi::pilot_sim_create_dsp28035() };
        check_ptr(handle).map(|h| PilotSim { handle: h })
    }

    /// Create a simulator from a REPL configuration file.
    pub fn from_repl(repl_path: &str) -> FfiResult<Self> {
        let c_path = to_cstring(repl_path)?;
        let handle = unsafe { ffi::pilot_sim_create_from_repl(c_path.as_ptr()) };
        check_ptr(handle).map(|h| PilotSim { handle: h })
    }

    /// Wrap a raw handle obtained from `ChipBuilder::build()`.
    ///
    /// # Safety
    /// The handle must be a valid, non-null pointer.
    pub(crate) unsafe fn from_raw(handle: *mut ffi::PilotSimHandle) -> Self {
        Self { handle }
    }

    /// Get the raw handle for advanced usage.
    pub fn as_raw(&self) -> *mut ffi::PilotSimHandle {
        self.handle
    }

    // ========== Firmware ==========

    /// Load firmware from a file (ELF / TI COFF).
    pub fn load_firmware(&mut self, path: &str) -> FfiResult<LoadInfo> {
        let c_path = to_cstring(path)?;
        let ptr = unsafe { ffi::pilot_sim_load_firmware(self.handle, c_path.as_ptr()) };
        check_ptr(ptr).map(|h| LoadInfo { handle: h })
    }

    /// Boot the simulator with loaded firmware.
    pub fn boot(&mut self, load_info: &LoadInfo) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_boot(self.handle, load_info.handle) })
    }

    // ========== Execution ==========

    /// Execute `count` instructions.
    pub fn step(&mut self, count: u64) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_step(self.handle, count) })
    }

    /// Start continuous execution (timeout in microseconds, 0 = no timeout).
    pub fn start(&mut self, timeout_us: u64) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_start(self.handle, timeout_us) })
    }

    /// Start execution at a specific byte address.
    pub fn start_at(&mut self, start_addr: u64, timeout_us: u64) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_start_at(self.handle, start_addr, timeout_us) })
    }

    /// Run until a specific byte address is reached.
    pub fn run_until(&mut self, until_addr: u64, timeout_us: u64) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_run_until(self.handle, until_addr, timeout_us) })
    }

    /// Stop execution.
    pub fn stop(&mut self) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_stop(self.handle) })
    }

    /// Reset the simulator.
    pub fn reset(&mut self) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_reset(self.handle) })
    }

    // ========== Memory ==========

    /// Read memory at the specified address.
    pub fn mem_read(&self, addr: u64, buf: &mut [u8]) -> FfiResult<()> {
        check_ret(unsafe {
            ffi::pilot_sim_mem_read(self.handle, addr, buf.as_mut_ptr(), buf.len())
        })
    }

    /// Write memory at the specified address.
    pub fn mem_write(&mut self, addr: u64, data: &[u8]) -> FfiResult<()> {
        check_ret(unsafe {
            ffi::pilot_sim_mem_write(self.handle, addr, data.as_ptr(), data.len())
        })
    }


    /// Read a 16-bit value from memory.
    pub fn mem_read_u16(&self, addr: u64) -> FfiResult<u16> {
        let mut buf = [0u8; 2];
        self.mem_read(addr, &mut buf)?;
        Ok(u16::from_le_bytes(buf))
    }

    /// Write a 16-bit value to memory.
    pub fn mem_write_u16(&mut self, addr: u64, value: u16) -> FfiResult<()> {
        self.mem_write(addr, &value.to_le_bytes())
    }

    /// Read a 32-bit value from memory.
    pub fn mem_read_u32(&self, addr: u64) -> FfiResult<u32> {
        let mut buf = [0u8; 4];
        self.mem_read(addr, &mut buf)?;
        Ok(u32::from_le_bytes(buf))
    }

    /// Write a 32-bit value to memory.
    pub fn mem_write_u32(&mut self, addr: u64, value: u32) -> FfiResult<()> {
        self.mem_write(addr, &value.to_le_bytes())
    }

    // ========== Registers ==========

    /// Read a register value.
    pub fn reg_read(&self, reg: i32) -> FfiResult<u64> {
        let mut value: u64 = 0;
        check_ret(unsafe { ffi::pilot_sim_reg_read(self.handle, reg, &mut value) })?;
        Ok(value)
    }

    /// Write a register value.
    pub fn reg_write(&mut self, reg: i32, value: u64) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_reg_write(self.handle, reg, value) })
    }


    // ========== Peripherals ==========

    /// Attach a Rust peripheral implementing the [`Peripheral`] trait.
    ///
    /// **Not yet available** — requires `pilot_sim_attach_peripheral` which
    /// is not exported by the current `libpilot_sim.so`. Returns an error.
    pub fn attach_rust_peripheral<P: Peripheral + 'static>(
        &mut self,
        _name: &str,
        _base_addr: u64,
        _size: usize,
        _peripheral: P,
    ) -> FfiResult<()> {
        Err(FfiError::Library(
            "attach_rust_peripheral is not yet supported by the current libpilot_sim.so".into(),
        ))
    }

    // ========== GPIO ==========

    /// Read GPIO value at the specified word address.
    pub fn gpio_read(&self, gpio_addr: u64) -> FfiResult<u16> {
        let mut value: u16 = 0;
        check_ret(unsafe { ffi::pilot_sim_gpio_read(self.handle, gpio_addr, &mut value) })?;
        Ok(value)
    }

    /// Write GPIO value at the specified word address.
    pub fn gpio_write(&mut self, gpio_addr: u64, value: u16) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_gpio_write(self.handle, gpio_addr, value) })
    }

    /// Toggle GPIO value at the specified word address.
    pub fn gpio_toggle(&mut self, gpio_addr: u64) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_gpio_toggle(self.handle, gpio_addr) })
    }

    // ========== Query ==========

    /// Get the current simulator state.
    pub fn state(&self) -> SimState {
        let raw = unsafe { ffi::pilot_sim_get_state(self.handle) };
        SimState::from_i32(raw).unwrap_or(SimState::Error)
    }


    /// Get the last error message from the C library.
    pub fn last_error() -> String {
        get_last_error_string()
    }

    /// Get library version.
    pub fn version() -> String {
        unsafe {
            let ptr = ffi::pilot_sim_version();
            std::ffi::CStr::from_ptr(ptr)
                .to_string_lossy()
                .into_owned()
        }
    }

    // ========== Time-Travel Debugging ==========

    /// Enable time-travel debugging.
    ///
    /// Once enabled, you can use [`snapshot`](Self::snapshot), [`back`](Self::back),
    /// [`forward`](Self::forward), [`seek`](Self::seek), [`fork`](Self::fork),
    /// and [`checkpoint`](Self::checkpoint) to navigate execution history.
    pub fn tt_enable(&mut self) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_tt_enable(self.handle) })
    }

    /// Disable time-travel debugging and clear all history.
    pub fn tt_disable(&mut self) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_tt_disable(self.handle) })
    }

    /// Check if time-travel debugging is enabled.
    pub fn tt_is_enabled(&self) -> bool {
        let ret = unsafe { ffi::pilot_sim_tt_is_enabled(self.handle) };
        ret == 1
    }

    /// Create a snapshot of the current state.
    ///
    /// Returns the state ID that can be used with [`seek`](Self::seek)
    /// to return to this state later.
    pub fn snapshot(&mut self) -> FfiResult<u64> {
        let mut state_id: u64 = 0;
        check_ret(unsafe {
            ffi::pilot_sim_snapshot(self.handle, &mut state_id)
        })?;
        Ok(state_id)
    }

    /// Go back N steps in execution history.
    ///
    /// Returns the number of steps actually moved (may be less if at beginning).
    pub fn back(&mut self, steps: usize) -> FfiResult<usize> {
        let mut actual: usize = 0;
        check_ret(unsafe {
            ffi::pilot_sim_back(self.handle, steps, &mut actual)
        })?;
        Ok(actual)
    }

    /// Go forward one step in execution history.
    pub fn forward(&mut self) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_forward(self.handle) })
    }

    /// Seek to a specific state by ID.
    ///
    /// The `state_id` should be obtained from [`snapshot`](Self::snapshot),
    /// [`fork`](Self::fork), or [`checkpoint`](Self::checkpoint).
    pub fn seek(&mut self, state_id: u64) -> FfiResult<()> {
        check_ret(unsafe { ffi::pilot_sim_seek(self.handle, state_id) })
    }

    /// Fork from the current state, creating a new branch point.
    ///
    /// Returns the state ID of the fork point.
    pub fn fork(&mut self) -> FfiResult<u64> {
        let mut state_id: u64 = 0;
        check_ret(unsafe {
            ffi::pilot_sim_fork(self.handle, &mut state_id)
        })?;
        Ok(state_id)
    }

    /// Create a named checkpoint (a snapshot with a label).
    ///
    /// Returns the state ID of the checkpoint.
    pub fn checkpoint(&mut self, label: &str) -> FfiResult<u64> {
        let c_label = to_cstring(label)?;
        let mut state_id: u64 = 0;
        check_ret(unsafe {
            ffi::pilot_sim_checkpoint(self.handle, c_label.as_ptr(), &mut state_id)
        })?;
        Ok(state_id)
    }

    /// Get the number of states in history.
    ///
    /// Returns 0 if time-travel is not enabled or the handle is invalid.
    pub fn history_len(&self) -> usize {
        let ret = unsafe { ffi::pilot_sim_history_len(self.handle) };
        if ret < 0 { 0 } else { ret as usize }
    }

    /// Get the current cursor depth in history.
    ///
    /// Returns 0 if time-travel is not enabled or the handle is invalid.
    pub fn cursor_depth(&self) -> usize {
        let ret = unsafe { ffi::pilot_sim_cursor_depth(self.handle) };
        if ret < 0 { 0 } else { ret as usize }
    }

    /// Export history as a JSON string.
    ///
    /// Returns `None` if time-travel is not enabled or no history exists.
    pub fn export_history(&self) -> Option<String> {
        unsafe {
            let ptr = ffi::pilot_sim_export_history(self.handle);
            if ptr.is_null() {
                return None;
            }
            let s = std::ffi::CStr::from_ptr(ptr)
                .to_string_lossy()
                .into_owned();
            ffi::pilot_sim_free_string(ptr);
            Some(s)
        }
    }

    /// Run garbage collection on the state history.
    ///
    /// Returns the number of states freed.
    pub fn gc(&mut self) -> FfiResult<usize> {
        let mut freed: usize = 0;
        check_ret(unsafe {
            ffi::pilot_sim_tt_gc(self.handle, &mut freed)
        })?;
        Ok(freed)
    }
}

impl Drop for PilotSim {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { ffi::pilot_sim_destroy(self.handle) }
        }
    }
}
