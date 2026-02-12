//! Peripheral vtable — safe wrapper for C function pointer tables.

use std::fmt;
use std::os::raw::c_void;
use crate::ffi::CPeripheralVtable;

/// Safe builder for a peripheral vtable.
///
/// Wraps the raw `CPeripheralVtable` and provides a builder-style API.
///
/// # Example
///
/// ```rust,ignore
/// extern "C" fn my_read(_ctx: *mut c_void, offset: u64, size: usize) -> u64 { 0 }
/// extern "C" fn my_write(_ctx: *mut c_void, offset: u64, size: usize, value: u64) {}
///
/// let vtable = PeripheralVtable::new(my_read, my_write);
/// ```
pub struct PeripheralVtable {
    pub(crate) inner: CPeripheralVtable,
}

impl PeripheralVtable {
    /// Create a vtable with required read/write callbacks.
    pub fn new(
        read: extern "C" fn(ctx: *mut c_void, offset: u64, size: usize) -> u64,
        write: extern "C" fn(ctx: *mut c_void, offset: u64, size: usize, value: u64),
    ) -> Self {
        Self {
            inner: CPeripheralVtable {
                read: Some(read),
                write: Some(write),
                reset: None,
                tick: None,
            },
        }
    }

    /// Set optional reset callback.
    pub fn with_reset(mut self, reset: extern "C" fn(ctx: *mut c_void)) -> Self {
        self.inner.reset = Some(reset);
        self
    }

    /// Set optional tick callback.
    pub fn with_tick(mut self, tick: extern "C" fn(ctx: *mut c_void, cycles: u64)) -> Self {
        self.inner.tick = Some(tick);
        self
    }

    /// Get a pointer to the underlying C vtable.
    pub fn as_ptr(&self) -> *const CPeripheralVtable {
        &self.inner
    }
}

impl fmt::Debug for PeripheralVtable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PeripheralVtable")
            .field("read", &self.inner.read.is_some())
            .field("write", &self.inner.write.is_some())
            .field("reset", &self.inner.reset.is_some())
            .field("tick", &self.inner.tick.is_some())
            .finish()
    }
}
