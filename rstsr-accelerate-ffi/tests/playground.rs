//! Playground tests: one call per module through the lazy lookup.
//!
//! These live outside the generated `src` so that regeneration never has to
//! merge with hand-written code. They exercise the `dynamic_loading` probe and
//! the per-symbol lookup against the framework, so they need macOS; the crate's
//! static counterpart is `tests/link.rs`.

#![cfg(all(feature = "dynamic_loading", target_os = "macos"))]

#[cfg(all(test, feature = "blas"))]
mod blas {
    use rstsr_accelerate_ffi::blas::{blas_int, ddot_, loaded_library_paths, try_lookup_ptr};

    #[test]
    fn playground() {
        let a: Vec<f64> = vec![1.0, 2.0, 3.0, 4.0];
        let b: Vec<f64> = vec![5.0, 6.0, 7.0, 8.0];
        let n: blas_int = 4;
        let incx: blas_int = 1;
        let c = unsafe { ddot_(&n, a.as_ptr(), &incx, b.as_ptr(), &incx) };
        let paths = loaded_library_paths();
        println!("Loaded BLAS library: {paths:?}");
        assert!(paths.iter().any(|path| path.contains("Accelerate") || path.contains("vecLib")));
        assert_eq!(c, 70.0);
        assert!(try_lookup_ptr("__rstsr_absent_symbol__").is_none());
    }
}

#[cfg(all(test, feature = "cblas"))]
mod cblas {
    use rstsr_accelerate_ffi::cblas::{
        blas_int, cblas_dgemm, loaded_library_paths, CBLAS_ORDER, CBLAS_TRANSPOSE,
    };

    #[test]
    fn playground() {
        // column-major 2x2 product; the result is checked as a flat array
        let a: Vec<f64> = vec![1.0, 2.0, 3.0, 4.0];
        let b: Vec<f64> = vec![5.0, 6.0, 7.0, 8.0];
        let mut c: Vec<f64> = vec![0.0; 4];
        let n: blas_int = 2;
        let (alpha, beta) = (1.0, 0.0);
        unsafe {
            cblas_dgemm(
                CBLAS_ORDER::CblasColMajor,
                CBLAS_TRANSPOSE::CblasNoTrans,
                CBLAS_TRANSPOSE::CblasNoTrans,
                n,
                n,
                n,
                alpha,
                a.as_ptr(),
                n,
                b.as_ptr(),
                n,
                beta,
                c.as_mut_ptr(),
                n,
            );
        }
        println!("Loaded CBLAS library: {:?}", loaded_library_paths());
        assert_eq!(c, vec![23.0, 34.0, 31.0, 46.0]);
    }
}

#[cfg(all(test, feature = "lapack"))]
mod lapack {
    use rstsr_accelerate_ffi::lapack::{dgesv_, lapack_int, loaded_library_paths};

    #[test]
    fn playground() {
        // column-major A = [[2, 1], [1, 2]], b = [3, 3], solution [1, 1]
        let mut a: Vec<f64> = vec![2.0, 1.0, 1.0, 2.0];
        let mut b: Vec<f64> = vec![3.0, 3.0];
        let n: lapack_int = 2;
        let nrhs: lapack_int = 1;
        let mut ipiv: Vec<lapack_int> = vec![0; 2];
        let mut info: lapack_int = -1;
        unsafe {
            dgesv_(&n, &nrhs, a.as_mut_ptr(), &n, ipiv.as_mut_ptr(), b.as_mut_ptr(), &n, &mut info);
        }
        println!("Loaded LAPACK library: {:?}", loaded_library_paths());
        assert_eq!(info, 0);
        assert_eq!(b, vec![1.0, 1.0]);
    }
}

#[cfg(all(test, feature = "thread_api"))]
mod thread_api {
    use rstsr_accelerate_ffi::thread_api::{
        loaded_library_paths, BLASGetThreading, BLASSetThreading, BLAS_THREADING,
    };

    #[test]
    fn playground() {
        // the model is per thread; restore whatever the test thread started
        // with
        let current = unsafe { BLASGetThreading() };
        println!("Loaded threading library: {:?}", loaded_library_paths());
        println!("Current threading model: {current:?}");
        let single = BLAS_THREADING::BLAS_THREADING_SINGLE_THREADED;
        assert_eq!(unsafe { BLASSetThreading(single) }, 0);
        assert_eq!(unsafe { BLASGetThreading() }, single);
        assert_eq!(unsafe { BLASSetThreading(current) }, 0);
    }
}
