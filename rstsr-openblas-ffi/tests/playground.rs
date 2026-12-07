//! Playground tests: one call per module through the lazy lookup.
//!
//! These require an OpenBLAS shared library at test time (the system one, or
//! `RSTSR_DYLOAD_OPENBLAS`).

#![cfg(feature = "dynamic_loading")]

#[cfg(all(test, feature = "blas"))]
mod blas {
    use rstsr_openblas_ffi::blas::{blas_int, ddot_, try_lookup_ptr};

    #[test]
    fn playground() {
        let a: Vec<f64> = vec![1.0, 2.0, 3.0, 4.0];
        let b: Vec<f64> = vec![5.0, 6.0, 7.0, 8.0];
        let mut n: blas_int = 4;
        let mut incx: blas_int = 1;
        let c = unsafe {
            ddot_(&mut n, a.as_ptr() as *mut f64, &mut incx, b.as_ptr() as *mut f64, &mut incx)
        };
        println!("Loaded BLAS library: {:?}", rstsr_openblas_ffi::blas::loaded_library_paths());
        assert_eq!(c, 70.0);
        // fallible lookup: a present symbol resolves, an absent one returns
        // None
        assert!(try_lookup_ptr("openblas_threads_callback_").is_some());
        assert!(try_lookup_ptr("__rstsr_absent_symbol__").is_none());
    }
}

#[cfg(all(test, feature = "cblas"))]
mod cblas {
    use rstsr_openblas_ffi::cblas::{blas_int, cblas_ddot, openblas_get_config, try_lookup_ptr};

    #[test]
    fn playground() {
        let a: Vec<f64> = vec![1.0, 2.0, 3.0, 4.0];
        let b: Vec<f64> = vec![5.0, 6.0, 7.0, 8.0];
        let n: blas_int = 4;
        let incx: blas_int = 1;
        let c = unsafe { cblas_ddot(n, a.as_ptr(), incx, b.as_ptr(), incx) };
        println!("Loaded CBLAS library: {:?}", rstsr_openblas_ffi::cblas::loaded_library_paths());
        assert_eq!(c, 70.0);
        let config = unsafe { openblas_get_config() };
        assert!(!config.is_null());
        assert!(try_lookup_ptr("cblas_ddot").is_some());
        assert!(try_lookup_ptr("__rstsr_absent_symbol__").is_none());
    }
}

#[cfg(all(test, feature = "lapack"))]
mod lapack {
    use rstsr_openblas_ffi::lapack::{dpotrf_, lapack_int};

    #[test]
    fn playground() {
        let mut a: Vec<f64> = vec![2.0, 1.0, 3.0, 4.0];
        let uplo = 'L' as core::ffi::c_char;
        let n: lapack_int = 2;
        let lda: lapack_int = 2;
        let mut info: lapack_int = 0;
        unsafe {
            dpotrf_(&uplo, &n, a.as_mut_ptr(), &lda, &mut info);
        }
        println!("Loaded LAPACK library: {:?}", rstsr_openblas_ffi::lapack::loaded_library_paths());
        assert_eq!(info, 0);
    }
}

#[cfg(all(test, feature = "lapacke"))]
mod lapacke {
    use rstsr_openblas_ffi::lapacke::{lapack_int, LAPACKE_dpotrf, LAPACK_COL_MAJOR};

    #[test]
    fn playground() {
        let mut a: Vec<f64> = vec![2.0, 1.0, 3.0, 4.0];
        let uplo = 'L' as core::ffi::c_char;
        let n: lapack_int = 2;
        let lda: lapack_int = 2;
        let info = unsafe { LAPACKE_dpotrf(LAPACK_COL_MAJOR, uplo, n, a.as_mut_ptr(), lda) };
        println!(
            "Loaded LAPACKE library: {:?}",
            rstsr_openblas_ffi::lapacke::loaded_library_paths()
        );
        assert_eq!(info, 0);
    }
}
