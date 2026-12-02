//! Compatible implementation for dynamic-loading.
//!
//! This requires custom `dyload_lib` definition in mod.rs, or visible from
//! current layer of module.
//!
//! This file is generated automatically.

use super::*;

pub unsafe fn BLASSetThreading(threading: BLAS_THREADING) -> c_int {
    dyload_lib().BLASSetThreading.unwrap()(threading)
}

pub unsafe fn BLASGetThreading() -> BLAS_THREADING {
    dyload_lib().BLASGetThreading.unwrap()()
}
