//! Library struct definition for dynamic-loading.
//!
//! This file is generated automatically.

use super::*;

pub struct DyLoadLib {
    pub __libraries: Vec<libloading::Library>,
    pub __libraries_path: Vec<String>,
    pub BLASSetThreading: Option<unsafe extern "C" fn(threading: BLAS_THREADING) -> c_int>,
    pub BLASGetThreading: Option<unsafe extern "C" fn() -> BLAS_THREADING>,
}
