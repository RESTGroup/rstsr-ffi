#![doc = include_str!("../readme.md")]
#![allow(clashing_extern_declarations)]

#[cfg(feature = "blas")]
pub mod blas;
#[cfg(feature = "cblas")]
pub mod cblas;
#[cfg(feature = "lapack")]
pub mod lapack;
#[cfg(feature = "lapacke")]
pub mod lapacke;

#[cfg(all(not(clippy), feature = "quad_precision", feature = "ex_precision"))]
compile_error!("Cannot enable both quad and extended precision features at the same time.");
