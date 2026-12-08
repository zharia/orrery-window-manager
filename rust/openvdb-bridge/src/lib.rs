//! Optional runtime bridge to the ORRERY OpenVDB native C ABI.
//!
//! This crate has no link-time dependency on OpenVDB. The shared library is
//! loaded explicitly at runtime, so the compositor remains usable when the
//! native volume capability is absent.
#![forbid(unsafe_op_in_unsafe_fn)]

use libloading::Library;
use std::{
    ffi::{CStr, CString, NulError},
    fmt,
    path::Path,
    sync::Mutex,
};

pub const OPENVDB_ABI_MAJOR: u32 = 1;
pub const MAX_METADATA_RECORD_BYTES: usize = 64 * 1024;
const STATUS_OK: i32 = 0;
const STATUS_BUFFER_TOO_SMALL: i32 = 6;

type AbiVersionFn = unsafe extern "C" fn() -> u32;
type InspectGridFn = unsafe extern "C" fn(
    asset_path: *const std::ffi::c_char,
    grid_name: *const std::ffi::c_char,
    output: *mut std::ffi::c_char,
    output_capacity: usize,
    output_required: *mut usize,
) -> i32;

/// Errors returned by the optional native OpenVDB bridge.
#[derive(Debug)]
pub enum OpenVdbError {
    LibraryLoad(String),
    MissingSymbol(&'static str),
    UnsupportedAbi(u32),
    InvalidPath,
    InvalidGridName,
    NativeStatus(i32),
    InvalidNativeOutput,
    OutputLimitExceeded(usize),
    LockPoisoned,
}

impl fmt::Display for OpenVdbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LibraryLoad(message) => {
                write!(f, "could not load OpenVDB native library: {message}")
            }
            Self::MissingSymbol(symbol) => {
                write!(f, "OpenVDB native library is missing symbol {symbol}")
            }
            Self::UnsupportedAbi(version) => {
                write!(f, "unsupported OpenVDB native ABI version 0x{version:08x}")
            }
            Self::InvalidPath => {
                f.write_str("VDB asset path must be valid UTF-8 without NUL bytes")
            }
            Self::InvalidGridName => {
                f.write_str("grid name must be non-empty and contain no NUL bytes")
            }
            Self::NativeStatus(code) => {
                write!(f, "OpenVDB native operation failed with status {code}")
            }
            Self::InvalidNativeOutput => {
                f.write_str("OpenVDB native library returned malformed metadata output")
            }
            Self::OutputLimitExceeded(size) => write!(
                f,
                "OpenVDB metadata record requires {size} bytes, exceeding the configured limit"
            ),
            Self::LockPoisoned => f.write_str("OpenVDB native bridge lock was poisoned"),
        }
    }
}

impl std::error::Error for OpenVdbError {}

/// Dynamically loaded OpenVDB metadata capability.
///
/// The loaded library is retained for the lifetime of its function pointers.
/// Calls are serialized until native-library concurrency guarantees are
/// explicitly established. No native OpenVDB object crosses this interface.
pub struct OpenVdbLibrary {
    _library: Library,
    abi_version: u32,
    inspect_grid: InspectGridFn,
    call_lock: Mutex<()>,
}

impl OpenVdbLibrary {
    /// Load a native library and verify that its ABI major version is supported.
    ///
    /// # Safety boundary
    /// Loading a shared library executes its platform loader initializers.
    /// Callers must only load a trusted, deployment-controlled library path.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, OpenVdbError> {
        let library = unsafe { Library::new(path.as_ref()) }
            .map_err(|error| OpenVdbError::LibraryLoad(error.to_string()))?;
        let abi_version_fn: AbiVersionFn = unsafe {
            *library
                .get::<AbiVersionFn>(b"orrery_openvdb_abi_version\0")
                .map_err(|_| OpenVdbError::MissingSymbol("orrery_openvdb_abi_version"))?
        };
        let inspect_grid: InspectGridFn = unsafe {
            *library
                .get::<InspectGridFn>(b"orrery_openvdb_inspect_grid_v1\0")
                .map_err(|_| OpenVdbError::MissingSymbol("orrery_openvdb_inspect_grid_v1"))?
        };
        let abi_version = unsafe { abi_version_fn() };
        if abi_version >> 16 != OPENVDB_ABI_MAJOR {
            return Err(OpenVdbError::UnsupportedAbi(abi_version));
        }
        Ok(Self {
            _library: library,
            abi_version,
            inspect_grid,
            call_lock: Mutex::new(()),
        })
    }

    pub fn abi_version(&self) -> u32 {
        self.abi_version
    }

    /// Inspect a named grid in a resolver-staged VDB file.
    ///
    /// Returns the native schema-v1 JSON record. The caller must still pass
    /// that record through the TypeScript metadata adapter and scene admission
    /// gate; this method does not establish asset identity or authorize a grid.
    pub fn inspect_grid(
        &self,
        staged_asset_path: &Path,
        grid_name: &str,
    ) -> Result<String, OpenVdbError> {
        let _guard = self
            .call_lock
            .lock()
            .map_err(|_| OpenVdbError::LockPoisoned)?;
        let path = staged_asset_path
            .to_str()
            .ok_or(OpenVdbError::InvalidPath)?;
        let path = CString::new(path).map_err(|_: NulError| OpenVdbError::InvalidPath)?;
        if grid_name.is_empty() {
            return Err(OpenVdbError::InvalidGridName);
        }
        let grid_name = CString::new(grid_name).map_err(|_| OpenVdbError::InvalidGridName)?;

        let mut required = 0usize;
        let status = unsafe {
            (self.inspect_grid)(
                path.as_ptr(),
                grid_name.as_ptr(),
                std::ptr::null_mut(),
                0,
                &mut required,
            )
        };
        if status != STATUS_BUFFER_TOO_SMALL || required == 0 {
            return Err(OpenVdbError::NativeStatus(status));
        }
        if required > MAX_METADATA_RECORD_BYTES {
            return Err(OpenVdbError::OutputLimitExceeded(required));
        }

        let mut output = vec![0u8; required];
        let mut written_required = 0usize;
        let status = unsafe {
            (self.inspect_grid)(
                path.as_ptr(),
                grid_name.as_ptr(),
                output.as_mut_ptr().cast(),
                output.len(),
                &mut written_required,
            )
        };
        if status != STATUS_OK {
            return Err(OpenVdbError::NativeStatus(status));
        }
        if written_required != required || output.get(required.wrapping_sub(1)) != Some(&0) {
            return Err(OpenVdbError::InvalidNativeOutput);
        }
        let record = CStr::from_bytes_with_nul(&output)
            .map_err(|_| OpenVdbError::InvalidNativeOutput)?
            .to_str()
            .map_err(|_| OpenVdbError::InvalidNativeOutput)?;
        Ok(record.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_major_is_read_from_high_word() {
        assert_eq!(0x0001_0000u32 >> 16, OPENVDB_ABI_MAJOR);
        assert_ne!(0x0002_0000u32 >> 16, OPENVDB_ABI_MAJOR);
    }

    #[test]
    fn native_status_codes_remain_distinct() {
        assert_ne!(STATUS_OK, STATUS_BUFFER_TOO_SMALL);
        assert_eq!(STATUS_BUFFER_TOO_SMALL, 6);
    }

    #[test]
    fn metadata_output_limit_is_bounded() {
        assert_eq!(MAX_METADATA_RECORD_BYTES, 64 * 1024);
    }
}
