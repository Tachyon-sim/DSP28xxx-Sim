//! Common types for the DSP2803xx Sim SDK.

use std::fmt;
use crate::ffi;

/// Architecture type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    Dsp32 = 0,
    Arm = 1,
    Arm64 = 2,
    RiscV32 = 3,
    RiscV64 = 4,
}

impl Arch {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Arch::Dsp32),
            1 => Some(Arch::Arm),
            2 => Some(Arch::Arm64),
            3 => Some(Arch::RiscV32),
            4 => Some(Arch::RiscV64),
            _ => None,
        }
    }
}

impl fmt::Display for Arch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Arch::Dsp32 => write!(f, "Dsp32"),
            Arch::Arm => write!(f, "Arm"),
            Arch::Arm64 => write!(f, "Arm64"),
            Arch::RiscV32 => write!(f, "RiscV32"),
            Arch::RiscV64 => write!(f, "RiscV64"),
        }
    }
}

/// Simulator state (mirrors C-side enum).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimState {
    Uninitialized = 0,
    Ready = 1,
    Running = 2,
    Stopped = 3,
    Error = 4,
}

impl SimState {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(SimState::Uninitialized),
            1 => Some(SimState::Ready),
            2 => Some(SimState::Running),
            3 => Some(SimState::Stopped),
            4 => Some(SimState::Error),
            _ => None,
        }
    }
}

/// Load info handle wrapper with automatic cleanup.
pub struct LoadInfo {
    pub(crate) handle: *mut ffi::LoadInfoHandle,
}

impl LoadInfo {
    /// Get the raw handle (for internal use).
    pub fn as_ptr(&self) -> *mut ffi::LoadInfoHandle {
        self.handle
    }

}

impl Drop for LoadInfo {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { ffi::pilot_sim_destroy_load_info(self.handle) }
        }
    }
}

impl fmt::Debug for LoadInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoadInfo")
            .field("handle", &self.handle)
            .finish()
    }
}

// SAFETY: The underlying C object has exclusive-ownership semantics.
unsafe impl Send for LoadInfo {}
