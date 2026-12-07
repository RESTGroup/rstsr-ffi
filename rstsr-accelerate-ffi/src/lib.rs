#![doc = include_str!("../readme.md")]

// The framework is linked only where it exists; the declarations themselves are
// portable.
#[cfg_attr(target_os = "macos", link(name = "Accelerate", kind = "framework"))]
unsafe extern "C" {}

#[cfg(feature = "blas")]
pub mod blas;
#[cfg(feature = "cblas")]
pub mod cblas;
#[cfg(feature = "lapack")]
pub mod lapack;
#[cfg(feature = "thread_api")]
pub mod thread_api;
