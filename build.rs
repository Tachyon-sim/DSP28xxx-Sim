//! Build script for dsp2803xx-sim
//!
//! Locates and links `libpilot_sim.so` at compile time.
//!
//! ## Library search order
//!
//! 1. `PILOT_SIM_LIB_PATH` environment variable
//! 2. `lib/` directory within this crate (shipped with the crate)
//! 3. Error with helpful message
//!
//! ## Runtime configuration
//!
//! Users need to ensure `libpilot_sim.so` is discoverable at runtime.
//! Options:
//! - Set `LD_LIBRARY_PATH`
//! - Configure rpath in `.cargo/config.toml`:
//!   ```toml
//!   [target.x86_64-unknown-linux-gnu]
//!   rustflags = ["-C", "link-arg=-Wl,-rpath,/path/to/lib"]
//!   ```

use std::env;
use std::path::PathBuf;

fn main() {
    let lib_path = resolve_lib_path();

    let lib_file = PathBuf::from(&lib_path).join("libpilot_sim.so");
    if !lib_file.exists() {
        println!(
            "cargo:warning=libpilot_sim.so not found at {}",
            lib_file.display()
        );
        println!("cargo:warning=Set PILOT_SIM_LIB_PATH or place the .so in the crate's lib/ directory");
    }

    println!("cargo:rustc-link-search=native={}", lib_path);
    println!("cargo:rustc-link-lib=dylib=pilot_sim");

    println!("cargo:rerun-if-changed={}/libpilot_sim.so", lib_path);
    println!("cargo:rerun-if-env-changed=PILOT_SIM_LIB_PATH");
}

fn resolve_lib_path() -> String {
    // 1. Environment variable
    if let Ok(path) = env::var("PILOT_SIM_LIB_PATH") {
        return canonicalize_or_return(PathBuf::from(path));
    }

    // 2. lib/ directory within crate
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let crate_lib = PathBuf::from(&manifest_dir).join("lib");
    if crate_lib.join("libpilot_sim.so").exists() {
        return canonicalize_or_return(crate_lib);
    }

    // 3. Fallback — return crate lib/ path anyway (will warn above)
    canonicalize_or_return(crate_lib)
}

fn canonicalize_or_return(path: PathBuf) -> String {
    path.canonicalize()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| path.display().to_string())
}
