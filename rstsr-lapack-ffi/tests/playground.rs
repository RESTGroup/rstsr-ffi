//! Playground tests: one call per module through the lazy lookup.
//!
//! These live outside the generated `src` so that regeneration never has to
//! merge with hand-written code. Most require a BLAS/LAPACK shared library at
//! test time (the system one, or `RSTSR_DYLOAD_*`).

#![cfg(feature = "dynamic-loading")]

#[cfg(all(test, feature = "blas"))]
mod blas {
    use rstsr_lapack_ffi::blas::{ddot_, ddotsub_};

    #[test]
    fn playground() {
        let a: Vec<f64> = vec![1.0, 2.0, 3.0, 4.0];
        let b: Vec<f64> = vec![5.0, 6.0, 7.0, 8.0];
        let mut c: f64 = 0.0;
        let n = 4;
        let incx = 1;
        unsafe { ddotsub_(&n, a.as_ptr(), &incx, b.as_ptr(), &incx, &mut c) };
        println!("Loaded BLAS library: {:?}", rstsr_lapack_ffi::blas::loaded_library_paths());
        assert_eq!(c, 70.0);
        let c = unsafe { ddot_(&n, a.as_ptr(), &incx, b.as_ptr(), &incx) };
        assert_eq!(c, 70.0);
    }
}

#[cfg(all(test, feature = "cblas"))]
mod cblas {
    use rstsr_lapack_ffi::cblas::cblas_ddot;

    #[test]
    fn playground() {
        let a: Vec<f64> = vec![1.0, 2.0, 3.0, 4.0];
        let b: Vec<f64> = vec![5.0, 6.0, 7.0, 8.0];
        let n = 4;
        let incx = 1;
        let c = unsafe { cblas_ddot(n, a.as_ptr(), incx, b.as_ptr(), incx) };
        println!("Loaded CBLAS library: {:?}", rstsr_lapack_ffi::cblas::loaded_library_paths());
        assert_eq!(c, 70.0);
        // fallible lookup: a present symbol resolves, an absent one returns
        // None
        assert!(rstsr_lapack_ffi::cblas::try_lookup_ptr("cblas_ddot").is_some());
        assert!(rstsr_lapack_ffi::cblas::try_lookup_ptr("__rstsr_absent_symbol__").is_none());
    }
}

#[cfg(all(test, feature = "lapack"))]
mod lapack {
    use rstsr_lapack_ffi::lapack::dpotrf_;

    #[test]
    fn playground() {
        let mut a: Vec<f64> = vec![2.0, 1.0, 3.0, 4.0];
        let uplo = 'L';
        let n = 2;
        let lda = 2;
        let mut info = 0;
        unsafe {
            dpotrf_(&uplo as *const _ as *const _, &n, a.as_mut_ptr(), &lda, &mut info);
        }
        println!("Loaded LAPACK library: {:?}", rstsr_lapack_ffi::lapack::loaded_library_paths());
        println!("{a:?}");
        assert_eq!(info, 0);
    }
}

#[cfg(all(test, feature = "lapacke"))]
mod lapacke {
    use rstsr_lapack_ffi::lapacke::{LAPACKE_dpotrf, LAPACK_COL_MAJOR};

    #[test]
    fn playground() {
        let mut a: Vec<f64> = vec![2.0, 1.0, 3.0, 4.0];
        let layout = LAPACK_COL_MAJOR;
        let uplo = 'L';
        let n = 2;
        let lda = 2;
        let info = unsafe { LAPACKE_dpotrf(layout, uplo as _, n, a.as_mut_ptr(), lda) };
        println!("Loaded LAPACKE library: {:?}", rstsr_lapack_ffi::lapacke::loaded_library_paths());
        println!("{a:?}");
        assert_eq!(info, 0);
    }
}
