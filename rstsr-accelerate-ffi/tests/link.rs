// Static-linking checks: these call the real link names, which dynamic loading
// cannot prove (`$NEWLAPACK` for LP64 and `$NEWLAPACK$ILP64` for ILP64). The
// crate compiles on any platform; this test needs macOS because it links
// against the framework.

#![cfg(all(target_os = "macos", not(feature = "dynamic_loading")))]

#[cfg(feature = "cblas")]
#[test]
fn cblas_dgemm() {
    use rstsr_accelerate_ffi::cblas::{blas_int, cblas_dgemm, CBLAS_ORDER, CBLAS_TRANSPOSE};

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
    assert_eq!(c, vec![23.0, 34.0, 31.0, 46.0]);
}

#[cfg(feature = "blas")]
#[test]
fn blas_ddot() {
    use rstsr_accelerate_ffi::blas::{blas_int, ddot_};

    let a: Vec<f64> = vec![1.0, 2.0, 3.0, 4.0];
    let b: Vec<f64> = vec![5.0, 6.0, 7.0, 8.0];
    let n: blas_int = 4;
    let incx: blas_int = 1;
    let c = unsafe { ddot_(&n, a.as_ptr(), &incx, b.as_ptr(), &incx) };
    assert_eq!(c, 70.0);
}

#[cfg(feature = "lapack")]
#[test]
fn lapack_dgesv() {
    use rstsr_accelerate_ffi::lapack::{dgesv_, lapack_int};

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
    assert_eq!(info, 0);
    assert_eq!(b, vec![1.0, 1.0]);
}

#[cfg(feature = "thread_api")]
#[test]
fn thread_api_roundtrip() {
    use rstsr_accelerate_ffi::thread_api::{BLASGetThreading, BLASSetThreading, BLAS_THREADING};

    let current = unsafe { BLASGetThreading() };
    let single = BLAS_THREADING::BLAS_THREADING_SINGLE_THREADED;
    assert_eq!(unsafe { BLASSetThreading(single) }, 0);
    assert_eq!(unsafe { BLASGetThreading() }, single);
    assert_eq!(unsafe { BLASSetThreading(current) }, 0);
}
