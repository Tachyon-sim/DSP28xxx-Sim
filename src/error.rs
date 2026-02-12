//! Error types for the DSP2803xx Sim SDK.

use std::fmt;

/// FFI error type returned by all fallible operations.
#[derive(Debug, Clone)]
pub enum FfiError {
    /// The C library reported an error (message from `pilot_sim_get_last_error`).
    Library(String),
    /// A string argument contained an interior NUL byte.
    NulByte(String),
}

impl fmt::Display for FfiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FfiError::Library(msg) => write!(f, "{}", msg),
            FfiError::NulByte(msg) => write!(f, "NUL byte in string: {}", msg),
        }
    }
}

impl std::error::Error for FfiError {}

/// Result alias for FFI operations.
pub type FfiResult<T> = Result<T, FfiError>;
