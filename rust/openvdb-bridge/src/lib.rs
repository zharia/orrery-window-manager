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
    ptr::NonNull,
    sync::Mutex,
};

pub const OPENVDB_ABI_MAJOR: u32 = 1;
pub const MAX_METADATA_RECORD_BYTES: usize = 64 * 1024;
pub const MAX_BATCH_SAMPLE_COUNT: usize = 65_536;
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
type LoadGridFn = unsafe extern "C" fn(
    asset_path: *const std::ffi::c_char,
    grid_name: *const std::ffi::c_char,
    output_handle: *mut *mut std::ffi::c_void,
) -> i32;
type GridMetadataFn = unsafe extern "C" fn(
    handle: *mut std::ffi::c_void,
    output: *mut std::ffi::c_char,
    output_capacity: usize,
    output_required: *mut usize,
) -> i32;
type GridSampleWorldFn = unsafe extern "C" fn(
    handle: *mut std::ffi::c_void,
    world_x: f64,
    world_y: f64,
    world_z: f64,
    output_value: *mut f32,
    output_active: *mut u8,
) -> i32;
type GridSampleWorldBatchFn = unsafe extern "C" fn(
    handle: *mut std::ffi::c_void,
    positions_xyz: *const f64,
    count: usize,
    output_values: *mut f32,
    output_active: *mut u8,
) -> i32;
type GridReleaseFn = unsafe extern "C" fn(handle: *mut std::ffi::c_void);

/// Errors returned by the optional native OpenVDB bridge.
#[derive(Debug)]
pub enum OpenVdbError {
    LibraryLoad(String),
    MissingSymbol(&'static str),
    UnsupportedAbi(u32),
    InvalidPath,
    InvalidGridName,
    InvalidCoordinates,
    InvalidBatchSize(usize),
    BatchSamplingUnavailable,
    InvalidNativeHandle,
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
            Self::InvalidCoordinates => {
                f.write_str("world-space sample coordinates must be finite")
            }
            Self::InvalidBatchSize(size) => {
                write!(
                    f,
                    "batch sample count {size} is outside the supported range"
                )
            }
            Self::BatchSamplingUnavailable => {
                f.write_str("loaded OpenVDB ABI does not provide batch sampling")
            }
            Self::InvalidNativeHandle => f.write_str("native grid load returned a null handle"),
            Self::NativeStatus(code) => {
                write!(f, "OpenVDB native operation failed with status {code}")
            }
            Self::InvalidNativeOutput => {
                f.write_str("OpenVDB native library returned malformed metadata or sample output")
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

/// Dynamically loaded OpenVDB metadata and sampling capability.
///
/// The loaded library is retained for the lifetime of its function pointers.
/// Calls are serialized until native-library concurrency guarantees are
/// explicitly established. No OpenVDB C++ object or pointer escapes the ABI.
pub struct OpenVdbLibrary {
    _library: Library,
    abi_version: u32,
    inspect_grid_fn: InspectGridFn,
    load_grid_fn: LoadGridFn,
    grid_metadata_fn: GridMetadataFn,
    grid_sample_world_fn: GridSampleWorldFn,
    grid_sample_world_batch_fn: Option<GridSampleWorldBatchFn>,
    grid_release_fn: GridReleaseFn,
    call_lock: Mutex<()>,
}

impl OpenVdbLibrary {
    /// Load a native library and verify that its ABI major version is supported.
    ///
    /// Loading a shared library executes its platform loader initializers.
    /// Only trusted, deployment-controlled library paths may be supplied.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, OpenVdbError> {
        let library = unsafe { Library::new(path.as_ref()) }
            .map_err(|error| OpenVdbError::LibraryLoad(error.to_string()))?;
        let abi_version_fn: AbiVersionFn = unsafe {
            *library
                .get::<AbiVersionFn>(b"orrery_openvdb_abi_version\0")
                .map_err(|_| OpenVdbError::MissingSymbol("orrery_openvdb_abi_version"))?
        };
        let inspect_grid_fn: InspectGridFn = unsafe {
            *library
                .get::<InspectGridFn>(b"orrery_openvdb_inspect_grid_v1\0")
                .map_err(|_| OpenVdbError::MissingSymbol("orrery_openvdb_inspect_grid_v1"))?
        };
        let load_grid_fn: LoadGridFn = unsafe {
            *library
                .get::<LoadGridFn>(b"orrery_openvdb_grid_load_v1\0")
                .map_err(|_| OpenVdbError::MissingSymbol("orrery_openvdb_grid_load_v1"))?
        };
        let grid_metadata_fn: GridMetadataFn = unsafe {
            *library
                .get::<GridMetadataFn>(b"orrery_openvdb_grid_metadata_v1\0")
                .map_err(|_| OpenVdbError::MissingSymbol("orrery_openvdb_grid_metadata_v1"))?
        };
        let grid_sample_world_fn: GridSampleWorldFn = unsafe {
            *library
                .get::<GridSampleWorldFn>(b"orrery_openvdb_grid_sample_world_v1\0")
                .map_err(|_| OpenVdbError::MissingSymbol("orrery_openvdb_grid_sample_world_v1"))?
        };
        let grid_sample_world_batch_fn: Option<GridSampleWorldBatchFn> = unsafe {
            library
                .get::<GridSampleWorldBatchFn>(b"orrery_openvdb_grid_sample_world_batch_v1\0")
                .ok()
                .map(|symbol| *symbol)
        };
        let grid_release_fn: GridReleaseFn = unsafe {
            *library
                .get::<GridReleaseFn>(b"orrery_openvdb_grid_release_v1\0")
                .map_err(|_| OpenVdbError::MissingSymbol("orrery_openvdb_grid_release_v1"))?
        };
        let abi_version = unsafe { abi_version_fn() };
        if abi_version >> 16 != OPENVDB_ABI_MAJOR {
            return Err(OpenVdbError::UnsupportedAbi(abi_version));
        }
        Ok(Self {
            _library: library,
            abi_version,
            inspect_grid_fn,
            load_grid_fn,
            grid_metadata_fn,
            grid_sample_world_fn,
            grid_sample_world_batch_fn,
            grid_release_fn,
            call_lock: Mutex::new(()),
        })
    }

    pub fn abi_version(&self) -> u32 {
        self.abi_version
    }

    /// Inspect metadata without retaining a native grid handle.
    pub fn inspect_grid(
        &self,
        staged_asset_path: &Path,
        grid_name: &str,
    ) -> Result<String, OpenVdbError> {
        let _guard = self
            .call_lock
            .lock()
            .map_err(|_| OpenVdbError::LockPoisoned)?;
        let path = c_path(staged_asset_path)?;
        let grid_name = c_grid_name(grid_name)?;
        let mut required = 0usize;
        let status = unsafe {
            (self.inspect_grid_fn)(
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
            (self.inspect_grid_fn)(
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
        decode_metadata(output, required, written_required)
    }

    /// Load a supported FloatGrid and retain its native allocation through RAII.
    pub fn load_grid<'lib>(
        &'lib self,
        staged_asset_path: &Path,
        grid_name: &str,
    ) -> Result<OpenVdbGrid<'lib>, OpenVdbError> {
        let _guard = self
            .call_lock
            .lock()
            .map_err(|_| OpenVdbError::LockPoisoned)?;
        let path = c_path(staged_asset_path)?;
        let grid_name = c_grid_name(grid_name)?;
        let mut raw_handle = std::ptr::null_mut();
        let status =
            unsafe { (self.load_grid_fn)(path.as_ptr(), grid_name.as_ptr(), &mut raw_handle) };
        if status != STATUS_OK {
            return Err(OpenVdbError::NativeStatus(status));
        }
        let handle = NonNull::new(raw_handle).ok_or(OpenVdbError::InvalidNativeHandle)?;
        let metadata = match self.read_grid_metadata_unlocked(handle.as_ptr()) {
            Ok(value) => value,
            Err(error) => {
                unsafe { (self.grid_release_fn)(handle.as_ptr()) };
                return Err(error);
            }
        };
        Ok(OpenVdbGrid {
            handle,
            library: self,
            metadata,
        })
    }

    fn read_grid_metadata_unlocked(
        &self,
        handle: *mut std::ffi::c_void,
    ) -> Result<String, OpenVdbError> {
        let mut required = 0usize;
        let status =
            unsafe { (self.grid_metadata_fn)(handle, std::ptr::null_mut(), 0, &mut required) };
        if status != STATUS_BUFFER_TOO_SMALL || required == 0 {
            return Err(OpenVdbError::NativeStatus(status));
        }
        if required > MAX_METADATA_RECORD_BYTES {
            return Err(OpenVdbError::OutputLimitExceeded(required));
        }
        let mut output = vec![0u8; required];
        let mut written_required = 0usize;
        let status = unsafe {
            (self.grid_metadata_fn)(
                handle,
                output.as_mut_ptr().cast(),
                output.len(),
                &mut written_required,
            )
        };
        if status != STATUS_OK {
            return Err(OpenVdbError::NativeStatus(status));
        }
        decode_metadata(output, required, written_required)
    }
}

fn c_path(path: &Path) -> Result<CString, OpenVdbError> {
    let path = path.to_str().ok_or(OpenVdbError::InvalidPath)?;
    CString::new(path).map_err(|_: NulError| OpenVdbError::InvalidPath)
}

fn c_grid_name(name: &str) -> Result<CString, OpenVdbError> {
    if name.is_empty() {
        return Err(OpenVdbError::InvalidGridName);
    }
    CString::new(name).map_err(|_| OpenVdbError::InvalidGridName)
}

fn decode_metadata(
    output: Vec<u8>,
    required: usize,
    written_required: usize,
) -> Result<String, OpenVdbError> {
    if written_required != required || output.last() != Some(&0) {
        return Err(OpenVdbError::InvalidNativeOutput);
    }
    CStr::from_bytes_with_nul(&output)
        .map_err(|_| OpenVdbError::InvalidNativeOutput)?
        .to_str()
        .map(str::to_owned)
        .map_err(|_| OpenVdbError::InvalidNativeOutput)
}

/// A decoded native grid whose lifetime is bounded by the loaded library.
pub struct OpenVdbGrid<'lib> {
    handle: NonNull<std::ffi::c_void>,
    library: &'lib OpenVdbLibrary,
    metadata: String,
}

impl OpenVdbGrid<'_> {
    pub fn metadata_json(&self) -> &str {
        &self.metadata
    }

    /// Sample up to 65,536 world-space positions in one native call.
    /// The native registry lock is held for the complete batch.
    pub fn sample_world_batch(
        &self,
        positions_meters: &[[f64; 3]],
    ) -> Result<Vec<GridSample>, OpenVdbError> {
        if positions_meters.is_empty() || positions_meters.len() > MAX_BATCH_SAMPLE_COUNT {
            return Err(OpenVdbError::InvalidBatchSize(positions_meters.len()));
        }
        if !positions_meters
            .iter()
            .flatten()
            .all(|value| value.is_finite())
        {
            return Err(OpenVdbError::InvalidCoordinates);
        }
        let flattened: Vec<f64> = positions_meters
            .iter()
            .flat_map(|p| p.iter().copied())
            .collect();
        let mut values = vec![0.0f32; positions_meters.len()];
        let mut active = vec![0u8; positions_meters.len()];
        let _guard = self
            .library
            .call_lock
            .lock()
            .map_err(|_| OpenVdbError::LockPoisoned)?;
        let batch_fn = self
            .library
            .grid_sample_world_batch_fn
            .ok_or(OpenVdbError::BatchSamplingUnavailable)?;
        let status = unsafe {
            batch_fn(
                self.handle.as_ptr(),
                flattened.as_ptr(),
                positions_meters.len(),
                values.as_mut_ptr(),
                active.as_mut_ptr(),
            )
        };
        if status != STATUS_OK {
            return Err(OpenVdbError::NativeStatus(status));
        }
        if active.iter().any(|flag| *flag > 1) || !values.iter().all(|value| value.is_finite()) {
            return Err(OpenVdbError::InvalidNativeOutput);
        }
        Ok(values
            .into_iter()
            .zip(active)
            .map(|(value, flag)| GridSample {
                value,
                active: flag == 1,
            })
            .collect())
    }

    /// Sample a scalar value in ORRERY world-space metres.
    pub fn sample_world(&self, position_meters: [f64; 3]) -> Result<GridSample, OpenVdbError> {
        if !position_meters.iter().all(|value| value.is_finite()) {
            return Err(OpenVdbError::InvalidCoordinates);
        }
        let _guard = self
            .library
            .call_lock
            .lock()
            .map_err(|_| OpenVdbError::LockPoisoned)?;
        let mut value = 0.0f32;
        let mut active = 0u8;
        let status = unsafe {
            (self.library.grid_sample_world_fn)(
                self.handle.as_ptr(),
                position_meters[0],
                position_meters[1],
                position_meters[2],
                &mut value,
                &mut active,
            )
        };
        if status != STATUS_OK {
            return Err(OpenVdbError::NativeStatus(status));
        }
        if active > 1 || !value.is_finite() {
            return Err(OpenVdbError::InvalidNativeOutput);
        }
        Ok(GridSample {
            value,
            active: active == 1,
        })
    }
}

impl Drop for OpenVdbGrid<'_> {
    fn drop(&mut self) {
        let _guard = self
            .library
            .call_lock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe { (self.library.grid_release_fn)(self.handle.as_ptr()) };
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridSample {
    pub value: f32,
    pub active: bool,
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
        assert_eq!(MAX_BATCH_SAMPLE_COUNT, 65_536);
    }

    #[test]
    fn metadata_requires_exact_nul_terminated_buffer() {
        let valid = b"{\"ok\":true}\0".to_vec();
        assert_eq!(
            decode_metadata(valid.clone(), valid.len(), valid.len()).unwrap(),
            "{\"ok\":true}"
        );
        assert!(matches!(
            decode_metadata(b"{\"ok\":true}".to_vec(), 11, 11),
            Err(OpenVdbError::InvalidNativeOutput)
        ));
    }
}
