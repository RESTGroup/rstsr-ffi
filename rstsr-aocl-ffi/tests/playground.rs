//! Playground tests: one call per module through the lazy lookup.
//!
//! These live outside the generated `src` so that regeneration never has to
//! merge with hand-written code. They require an AOCL shared library at test
//! time (the system one, or `RSTSR_DYLOAD_AOCL_BLIS` /
//! `RSTSR_DYLOAD_AOCL_FLAME`).

#![cfg(feature = "dynamic_loading")]

#[cfg(all(test, feature = "blis"))]
mod blis {
    use rstsr_aocl_ffi::blis::ddot_;

    #[test]
    fn playground() {
        let a: Vec<f64> = vec![1.0, 2.0, 3.0, 4.0];
        let b: Vec<f64> = vec![5.0, 6.0, 7.0, 8.0];
        let n = 4;
        let incx = 1;
        let c = unsafe { ddot_(&n, a.as_ptr(), &incx, b.as_ptr(), &incx) };
        println!("Loaded BLIS library: {:?}", rstsr_aocl_ffi::blis::loaded_library_paths());
        assert_eq!(c, 70.0);
    }
}

#[cfg(all(test, feature = "lapack"))]
mod lapack {
    use rstsr_aocl_ffi::lapack::dpotrf_;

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
        println!("Loaded LAPACK library: {:?}", rstsr_aocl_ffi::lapack::loaded_library_paths());
        println!("{a:?}");
        assert_eq!(info, 0);
    }
}

#[cfg(all(test, feature = "lapacke"))]
mod lapacke {
    use rstsr_aocl_ffi::lapacke::{LAPACKE_dpotrf, LAPACK_COL_MAJOR};

    #[test]
    fn playground() {
        let mut a: Vec<f64> = vec![2.0, 1.0, 3.0, 4.0];
        let layout = LAPACK_COL_MAJOR;
        let uplo = 'L';
        let n = 2;
        let lda = 2;
        let info = unsafe { LAPACKE_dpotrf(layout, uplo as _, n, a.as_mut_ptr(), lda) };
        println!("Loaded LAPACKE library: {:?}", rstsr_aocl_ffi::lapacke::loaded_library_paths());
        println!("{a:?}");
        assert_eq!(info, 0);
    }
}
