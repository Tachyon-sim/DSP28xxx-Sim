//! PeripheralBridge — bridges `Peripheral` trait to C function pointers.
//!
//! This module automatically converts any `impl Peripheral` into the
//! `extern "C" fn` callbacks required by `libpilot_sim.so`, so users
//! never need to write `extern "C"` functions manually.

use std::os::raw::c_void;

use crate::ffi::CPeripheralVtable;
use crate::peripheral::Peripheral;

/// Thin-pointer wrapper around a boxed trait object.
///
/// `*mut dyn Peripheral` is a fat pointer (2 words) and cannot be cast to
/// `*mut c_void` (1 word). This struct provides a concrete, Sized type
/// that we can pass through C as a thin pointer.
struct Holder {
    inner: Box<dyn Peripheral>,
}

/// Bridge that holds a `Peripheral` and exposes it as C function pointers.
///
/// The bridge must remain alive for as long as the peripheral is attached
/// to the simulator. `PilotSim::attach_rust_peripheral` handles this
/// automatically.
pub struct PeripheralBridge {
    /// The wrapped peripheral holder (thin pointer, FFI-safe)
    holder: *mut Holder,
    /// The vtable with C function pointers
    vtable: CPeripheralVtable,
}

// SAFETY: The Peripheral trait requires Send, and we use interior mutability
// only through the C callbacks which are synchronized by the engine.
unsafe impl Send for PeripheralBridge {}

impl PeripheralBridge {
    /// Create a new bridge wrapping the given peripheral.
    pub fn new<P: Peripheral + 'static>(peripheral: P) -> Self {
        let holder = Box::new(Holder {
            inner: Box::new(peripheral),
        });
        let raw = Box::into_raw(holder);

        let vtable = CPeripheralVtable {
            read: Some(bridge_read),
            write: Some(bridge_write),
            reset: Some(bridge_reset),
            tick: Some(bridge_tick),
        };

        Self {
            holder: raw,
            vtable,
        }
    }

    /// Get the FFI context pointer and vtable pointer.
    ///
    /// The context pointer is a thin `*mut Holder` cast to `*mut c_void`.
    /// The vtable pointer points to our C function pointer table.
    pub fn as_ffi(&self) -> (*mut c_void, *const CPeripheralVtable) {
        (self.holder as *mut c_void, &self.vtable)
    }
}

impl Drop for PeripheralBridge {
    fn drop(&mut self) {
        if !self.holder.is_null() {
            // SAFETY: We created this with Box::into_raw in new()
            unsafe {
                let _ = Box::from_raw(self.holder);
            }
        }
    }
}

// ==================== C Callback Trampolines ====================

extern "C" fn bridge_read(ctx: *mut c_void, offset: u64, size: usize) -> u64 {
    if ctx.is_null() {
        return 0;
    }
    unsafe {
        let holder = &*(ctx as *const Holder);
        holder.inner.read(offset, size)
    }
}

extern "C" fn bridge_write(ctx: *mut c_void, offset: u64, size: usize, value: u64) {
    if ctx.is_null() {
        return;
    }
    unsafe {
        let holder = &mut *(ctx as *mut Holder);
        holder.inner.write(offset, size, value);
    }
}

extern "C" fn bridge_reset(ctx: *mut c_void) {
    if ctx.is_null() {
        return;
    }
    unsafe {
        let holder = &mut *(ctx as *mut Holder);
        holder.inner.reset();
    }
}

extern "C" fn bridge_tick(ctx: *mut c_void, cycles: u64) {
    if ctx.is_null() {
        return;
    }
    unsafe {
        let holder = &mut *(ctx as *mut Holder);
        holder.inner.tick(cycles);
    }
}
