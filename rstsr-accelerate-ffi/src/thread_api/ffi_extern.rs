//! FFI function declarations for non-dynamic-loading.
//!
//! This file is generated automatically.

use super::*;

unsafe extern "C" {
    #[doc = " @abstract Set the threading model to use for BLAS and LAPACK\n\n  @discussion\n  Set the threading model to use for the subsequent calls into BLAS and LAPACK.\n  This setting is per thread, saved in a thread local variable.\n\n  @param threading (input) The desired threading model.\n\n  @return\n        0:  Success <br>\n        -1: Option is not supported on this platform"]
    pub fn BLASSetThreading(threading: BLAS_THREADING) -> c_int;
    #[doc = " @abstract Query what the currently selected threading model is.\n\n  @discussion\n  This routine will return what the currently selected threading model is.\n  This setting is per thread, saved in a thread local variable.\n\n  @return An enum representing the currently selected threading model."]
    pub fn BLASGetThreading() -> BLAS_THREADING;
}
