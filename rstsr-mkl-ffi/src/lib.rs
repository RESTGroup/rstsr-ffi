#![doc = include_str!("../readme.md")]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

pub mod mkl_types;
pub mod service;

#[cfg(feature = "blas")]
pub mod blas;
#[cfg(feature = "cblas")]
pub mod cblas;
#[cfg(feature = "lapack")]
pub mod lapack;
#[cfg(feature = "lapacke")]
pub mod lapacke;
