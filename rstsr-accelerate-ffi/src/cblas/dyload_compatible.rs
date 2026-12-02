//! Compatible implementation for dynamic-loading.
//!
//! This requires custom `dyload_lib` definition in mod.rs, or visible from
//! current layer of module.
//!
//! This file is generated automatically.

use super::*;

pub unsafe fn cblas_errprn(ierr: blas_int, info: blas_int, form: *mut c_char) -> blas_int {
    dyload_lib().cblas_errprn.unwrap()(ierr, info, form)
}

pub unsafe fn cblas_xerbla(p: blas_int, rout: *mut c_char, form: *mut c_char) {
    dyload_lib().cblas_xerbla.unwrap()(p, rout, form)
}

pub unsafe fn appleblas_sgeadd(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    TRANSB: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    ALPHA: f32,
    A: *const f32,
    LDA: blas_int,
    BETA: f32,
    B: *const f32,
    LDB: blas_int,
    C: *mut f32,
    LDC: blas_int,
) {
    dyload_lib().appleblas_sgeadd.unwrap()(
        ORDER, TRANSA, TRANSB, M, N, ALPHA, A, LDA, BETA, B, LDB, C, LDC,
    )
}

pub unsafe fn appleblas_dgeadd(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    TRANSB: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    ALPHA: f64,
    A: *const f64,
    LDA: blas_int,
    BETA: f64,
    B: *const f64,
    LDB: blas_int,
    C: *mut f64,
    LDC: blas_int,
) {
    dyload_lib().appleblas_dgeadd.unwrap()(
        ORDER, TRANSA, TRANSB, M, N, ALPHA, A, LDA, BETA, B, LDB, C, LDC,
    )
}

pub unsafe fn SetBLASParamErrorProc(__ErrorProc: BLASParamErrorProc) {
    dyload_lib().SetBLASParamErrorProc.unwrap()(__ErrorProc)
}

pub unsafe fn cblas_isamax(N: blas_int, X: *const f32, INCX: blas_int) -> blas_int {
    dyload_lib().cblas_isamax.unwrap()(N, X, INCX)
}

pub unsafe fn cblas_idamax(N: blas_int, X: *const f64, INCX: blas_int) -> blas_int {
    dyload_lib().cblas_idamax.unwrap()(N, X, INCX)
}

pub unsafe fn cblas_icamax(
    N: blas_int,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
) -> blas_int {
    dyload_lib().cblas_icamax.unwrap()(N, X, INCX)
}

pub unsafe fn cblas_izamax(
    N: blas_int,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
) -> blas_int {
    dyload_lib().cblas_izamax.unwrap()(N, X, INCX)
}

pub unsafe fn cblas_sasum(N: blas_int, X: *const f32, INCX: blas_int) -> f32 {
    dyload_lib().cblas_sasum.unwrap()(N, X, INCX)
}

pub unsafe fn cblas_dasum(N: blas_int, X: *const f64, INCX: blas_int) -> f64 {
    dyload_lib().cblas_dasum.unwrap()(N, X, INCX)
}

pub unsafe fn cblas_scasum(N: blas_int, X: *const __LAPACK_float_complex, INCX: blas_int) -> f32 {
    dyload_lib().cblas_scasum.unwrap()(N, X, INCX)
}

pub unsafe fn cblas_dzasum(N: blas_int, X: *const __LAPACK_double_complex, INCX: blas_int) -> f64 {
    dyload_lib().cblas_dzasum.unwrap()(N, X, INCX)
}

pub unsafe fn cblas_saxpy(
    N: blas_int,
    ALPHA: f32,
    X: *const f32,
    INCX: blas_int,
    Y: *mut f32,
    INCY: blas_int,
) {
    dyload_lib().cblas_saxpy.unwrap()(N, ALPHA, X, INCX, Y, INCY)
}

pub unsafe fn cblas_daxpy(
    N: blas_int,
    ALPHA: f64,
    X: *const f64,
    INCX: blas_int,
    Y: *mut f64,
    INCY: blas_int,
) {
    dyload_lib().cblas_daxpy.unwrap()(N, ALPHA, X, INCX, Y, INCY)
}

pub unsafe fn cblas_caxpy(
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    Y: *mut __LAPACK_float_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_caxpy.unwrap()(N, ALPHA, X, INCX, Y, INCY)
}

pub unsafe fn cblas_zaxpy(
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    Y: *mut __LAPACK_double_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_zaxpy.unwrap()(N, ALPHA, X, INCX, Y, INCY)
}

pub unsafe fn catlas_saxpby(
    N: blas_int,
    ALPHA: f32,
    X: *const f32,
    INCX: blas_int,
    BETA: f32,
    Y: *mut f32,
    INCY: blas_int,
) {
    dyload_lib().catlas_saxpby.unwrap()(N, ALPHA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn catlas_daxpby(
    N: blas_int,
    ALPHA: f64,
    X: *const f64,
    INCX: blas_int,
    BETA: f64,
    Y: *mut f64,
    INCY: blas_int,
) {
    dyload_lib().catlas_daxpby.unwrap()(N, ALPHA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn catlas_caxpby(
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    BETA: *const __LAPACK_float_complex,
    Y: *mut __LAPACK_float_complex,
    INCY: blas_int,
) {
    dyload_lib().catlas_caxpby.unwrap()(N, ALPHA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn catlas_zaxpby(
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    BETA: *const __LAPACK_double_complex,
    Y: *mut __LAPACK_double_complex,
    INCY: blas_int,
) {
    dyload_lib().catlas_zaxpby.unwrap()(N, ALPHA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_scopy(N: blas_int, X: *const f32, INCX: blas_int, Y: *mut f32, INCY: blas_int) {
    dyload_lib().cblas_scopy.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cblas_dcopy(N: blas_int, X: *const f64, INCX: blas_int, Y: *mut f64, INCY: blas_int) {
    dyload_lib().cblas_dcopy.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cblas_ccopy(
    N: blas_int,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    Y: *mut __LAPACK_float_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_ccopy.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cblas_zcopy(
    N: blas_int,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    Y: *mut __LAPACK_double_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_zcopy.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cblas_sdot(
    N: blas_int,
    X: *const f32,
    INCX: blas_int,
    Y: *const f32,
    INCY: blas_int,
) -> f32 {
    dyload_lib().cblas_sdot.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cblas_ddot(
    N: blas_int,
    X: *const f64,
    INCX: blas_int,
    Y: *const f64,
    INCY: blas_int,
) -> f64 {
    dyload_lib().cblas_ddot.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cblas_cdotu_sub(
    N: blas_int,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    Y: *const __LAPACK_float_complex,
    INCY: blas_int,
    DOTU: *mut __LAPACK_float_complex,
) {
    dyload_lib().cblas_cdotu_sub.unwrap()(N, X, INCX, Y, INCY, DOTU)
}

pub unsafe fn cblas_zdotu_sub(
    N: blas_int,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    Y: *const __LAPACK_double_complex,
    INCY: blas_int,
    DOTU: *mut __LAPACK_double_complex,
) {
    dyload_lib().cblas_zdotu_sub.unwrap()(N, X, INCX, Y, INCY, DOTU)
}

pub unsafe fn cblas_cdotc_sub(
    N: blas_int,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    Y: *const __LAPACK_float_complex,
    INCY: blas_int,
    DOTC: *mut __LAPACK_float_complex,
) {
    dyload_lib().cblas_cdotc_sub.unwrap()(N, X, INCX, Y, INCY, DOTC)
}

pub unsafe fn cblas_zdotc_sub(
    N: blas_int,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    Y: *const __LAPACK_double_complex,
    INCY: blas_int,
    DOTC: *mut __LAPACK_double_complex,
) {
    dyload_lib().cblas_zdotc_sub.unwrap()(N, X, INCX, Y, INCY, DOTC)
}

pub unsafe fn cblas_sdsdot(
    N: blas_int,
    ALPHA: f32,
    X: *const f32,
    INCX: blas_int,
    Y: *const f32,
    INCY: blas_int,
) -> f32 {
    dyload_lib().cblas_sdsdot.unwrap()(N, ALPHA, X, INCX, Y, INCY)
}

pub unsafe fn cblas_dsdot(
    N: blas_int,
    X: *const f32,
    INCX: blas_int,
    Y: *const f32,
    INCY: blas_int,
) -> f64 {
    dyload_lib().cblas_dsdot.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cblas_snrm2(N: blas_int, X: *const f32, INCX: blas_int) -> f32 {
    dyload_lib().cblas_snrm2.unwrap()(N, X, INCX)
}

pub unsafe fn cblas_dnrm2(N: blas_int, X: *const f64, INCX: blas_int) -> f64 {
    dyload_lib().cblas_dnrm2.unwrap()(N, X, INCX)
}

pub unsafe fn cblas_scnrm2(N: blas_int, X: *const __LAPACK_float_complex, INCX: blas_int) -> f32 {
    dyload_lib().cblas_scnrm2.unwrap()(N, X, INCX)
}

pub unsafe fn cblas_dznrm2(N: blas_int, X: *const __LAPACK_double_complex, INCX: blas_int) -> f64 {
    dyload_lib().cblas_dznrm2.unwrap()(N, X, INCX)
}

pub unsafe fn cblas_srot(
    N: blas_int,
    X: *mut f32,
    INCX: blas_int,
    Y: *mut f32,
    INCY: blas_int,
    C: f32,
    S: f32,
) {
    dyload_lib().cblas_srot.unwrap()(N, X, INCX, Y, INCY, C, S)
}

pub unsafe fn cblas_drot(
    N: blas_int,
    X: *mut f64,
    INCX: blas_int,
    Y: *mut f64,
    INCY: blas_int,
    C: f64,
    S: f64,
) {
    dyload_lib().cblas_drot.unwrap()(N, X, INCX, Y, INCY, C, S)
}

pub unsafe fn cblas_csrot(
    N: blas_int,
    X: *mut __LAPACK_float_complex,
    INCX: blas_int,
    Y: *mut __LAPACK_float_complex,
    INCY: blas_int,
    C: f32,
    S: f32,
) {
    dyload_lib().cblas_csrot.unwrap()(N, X, INCX, Y, INCY, C, S)
}

pub unsafe fn cblas_zdrot(
    N: blas_int,
    X: *mut __LAPACK_double_complex,
    INCX: blas_int,
    Y: *mut __LAPACK_double_complex,
    INCY: blas_int,
    C: f64,
    S: f64,
) {
    dyload_lib().cblas_zdrot.unwrap()(N, X, INCX, Y, INCY, C, S)
}

pub unsafe fn cblas_srotg(A: *mut f32, B: *mut f32, C: *mut f32, S: *mut f32) {
    dyload_lib().cblas_srotg.unwrap()(A, B, C, S)
}

pub unsafe fn cblas_drotg(A: *mut f64, B: *mut f64, C: *mut f64, S: *mut f64) {
    dyload_lib().cblas_drotg.unwrap()(A, B, C, S)
}

pub unsafe fn cblas_crotg(
    A: *mut __LAPACK_float_complex,
    B: *mut __LAPACK_float_complex,
    C: *mut f32,
    S: *mut __LAPACK_float_complex,
) {
    dyload_lib().cblas_crotg.unwrap()(A, B, C, S)
}

pub unsafe fn cblas_zrotg(
    A: *mut __LAPACK_double_complex,
    B: *mut __LAPACK_double_complex,
    C: *mut f64,
    S: *mut __LAPACK_double_complex,
) {
    dyload_lib().cblas_zrotg.unwrap()(A, B, C, S)
}

pub unsafe fn cblas_srotm(
    N: blas_int,
    X: *mut f32,
    INCX: blas_int,
    Y: *mut f32,
    INCY: blas_int,
    P: *const f32,
) {
    dyload_lib().cblas_srotm.unwrap()(N, X, INCX, Y, INCY, P)
}

pub unsafe fn cblas_drotm(
    N: blas_int,
    X: *mut f64,
    INCX: blas_int,
    Y: *mut f64,
    INCY: blas_int,
    P: *const f64,
) {
    dyload_lib().cblas_drotm.unwrap()(N, X, INCX, Y, INCY, P)
}

pub unsafe fn cblas_srotmg(D1: *mut f32, D2: *mut f32, B1: *mut f32, B2: f32, P: *mut f32) {
    dyload_lib().cblas_srotmg.unwrap()(D1, D2, B1, B2, P)
}

pub unsafe fn cblas_drotmg(D1: *mut f64, D2: *mut f64, B1: *mut f64, B2: f64, P: *mut f64) {
    dyload_lib().cblas_drotmg.unwrap()(D1, D2, B1, B2, P)
}

pub unsafe fn cblas_sscal(N: blas_int, ALPHA: f32, X: *mut f32, INCX: blas_int) {
    dyload_lib().cblas_sscal.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn cblas_dscal(N: blas_int, ALPHA: f64, X: *mut f64, INCX: blas_int) {
    dyload_lib().cblas_dscal.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn cblas_cscal(
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *mut __LAPACK_float_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_cscal.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn cblas_zscal(
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *mut __LAPACK_double_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_zscal.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn cblas_csscal(
    N: blas_int,
    ALPHA: f32,
    X: *mut __LAPACK_float_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_csscal.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn cblas_zdscal(
    N: blas_int,
    ALPHA: f64,
    X: *mut __LAPACK_double_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_zdscal.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn catlas_sset(N: blas_int, ALPHA: f32, X: *mut f32, INCX: blas_int) {
    dyload_lib().catlas_sset.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn catlas_dset(N: blas_int, ALPHA: f64, X: *mut f64, INCX: blas_int) {
    dyload_lib().catlas_dset.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn catlas_cset(
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *mut __LAPACK_float_complex,
    INCX: blas_int,
) {
    dyload_lib().catlas_cset.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn catlas_zset(
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *mut __LAPACK_double_complex,
    INCX: blas_int,
) {
    dyload_lib().catlas_zset.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn cblas_sswap(N: blas_int, X: *mut f32, INCX: blas_int, Y: *mut f32, INCY: blas_int) {
    dyload_lib().cblas_sswap.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cblas_dswap(N: blas_int, X: *mut f64, INCX: blas_int, Y: *mut f64, INCY: blas_int) {
    dyload_lib().cblas_dswap.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cblas_cswap(
    N: blas_int,
    X: *mut __LAPACK_float_complex,
    INCX: blas_int,
    Y: *mut __LAPACK_float_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_cswap.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cblas_zswap(
    N: blas_int,
    X: *mut __LAPACK_double_complex,
    INCX: blas_int,
    Y: *mut __LAPACK_double_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_zswap.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cblas_sgemv(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    ALPHA: f32,
    A: *const f32,
    LDA: blas_int,
    X: *const f32,
    INCX: blas_int,
    BETA: f32,
    Y: *mut f32,
    INCY: blas_int,
) {
    dyload_lib().cblas_sgemv.unwrap()(ORDER, TRANSA, M, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_dgemv(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    ALPHA: f64,
    A: *const f64,
    LDA: blas_int,
    X: *const f64,
    INCX: blas_int,
    BETA: f64,
    Y: *mut f64,
    INCY: blas_int,
) {
    dyload_lib().cblas_dgemv.unwrap()(ORDER, TRANSA, M, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_cgemv(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    BETA: *const __LAPACK_float_complex,
    Y: *mut __LAPACK_float_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_cgemv.unwrap()(ORDER, TRANSA, M, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_zgemv(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    BETA: *const __LAPACK_double_complex,
    Y: *mut __LAPACK_double_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_zgemv.unwrap()(ORDER, TRANSA, M, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_sgbmv(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    KL: blas_int,
    KU: blas_int,
    ALPHA: f32,
    A: *const f32,
    LDA: blas_int,
    X: *const f32,
    INCX: blas_int,
    BETA: f32,
    Y: *mut f32,
    INCY: blas_int,
) {
    dyload_lib().cblas_sgbmv.unwrap()(
        ORDER, TRANSA, M, N, KL, KU, ALPHA, A, LDA, X, INCX, BETA, Y, INCY,
    )
}

pub unsafe fn cblas_dgbmv(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    KL: blas_int,
    KU: blas_int,
    ALPHA: f64,
    A: *const f64,
    LDA: blas_int,
    X: *const f64,
    INCX: blas_int,
    BETA: f64,
    Y: *mut f64,
    INCY: blas_int,
) {
    dyload_lib().cblas_dgbmv.unwrap()(
        ORDER, TRANSA, M, N, KL, KU, ALPHA, A, LDA, X, INCX, BETA, Y, INCY,
    )
}

pub unsafe fn cblas_cgbmv(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    KL: blas_int,
    KU: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    BETA: *const __LAPACK_float_complex,
    Y: *mut __LAPACK_float_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_cgbmv.unwrap()(
        ORDER, TRANSA, M, N, KL, KU, ALPHA, A, LDA, X, INCX, BETA, Y, INCY,
    )
}

pub unsafe fn cblas_zgbmv(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    KL: blas_int,
    KU: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    BETA: *const __LAPACK_double_complex,
    Y: *mut __LAPACK_double_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_zgbmv.unwrap()(
        ORDER, TRANSA, M, N, KL, KU, ALPHA, A, LDA, X, INCX, BETA, Y, INCY,
    )
}

pub unsafe fn cblas_sger(
    ORDER: CBLAS_ORDER,
    M: blas_int,
    N: blas_int,
    ALPHA: f32,
    X: *const f32,
    INCX: blas_int,
    Y: *const f32,
    INCY: blas_int,
    A: *mut f32,
    LDA: blas_int,
) {
    dyload_lib().cblas_sger.unwrap()(ORDER, M, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn cblas_dger(
    ORDER: CBLAS_ORDER,
    M: blas_int,
    N: blas_int,
    ALPHA: f64,
    X: *const f64,
    INCX: blas_int,
    Y: *const f64,
    INCY: blas_int,
    A: *mut f64,
    LDA: blas_int,
) {
    dyload_lib().cblas_dger.unwrap()(ORDER, M, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn cblas_cgerc(
    ORDER: CBLAS_ORDER,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    Y: *const __LAPACK_float_complex,
    INCY: blas_int,
    A: *mut __LAPACK_float_complex,
    LDA: blas_int,
) {
    dyload_lib().cblas_cgerc.unwrap()(ORDER, M, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn cblas_zgerc(
    ORDER: CBLAS_ORDER,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    Y: *const __LAPACK_double_complex,
    INCY: blas_int,
    A: *mut __LAPACK_double_complex,
    LDA: blas_int,
) {
    dyload_lib().cblas_zgerc.unwrap()(ORDER, M, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn cblas_cgeru(
    ORDER: CBLAS_ORDER,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    Y: *const __LAPACK_float_complex,
    INCY: blas_int,
    A: *mut __LAPACK_float_complex,
    LDA: blas_int,
) {
    dyload_lib().cblas_cgeru.unwrap()(ORDER, M, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn cblas_zgeru(
    ORDER: CBLAS_ORDER,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    Y: *const __LAPACK_double_complex,
    INCY: blas_int,
    A: *mut __LAPACK_double_complex,
    LDA: blas_int,
) {
    dyload_lib().cblas_zgeru.unwrap()(ORDER, M, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn cblas_chbmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    K: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    BETA: *const __LAPACK_float_complex,
    Y: *mut __LAPACK_float_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_chbmv.unwrap()(ORDER, UPLO, N, K, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_zhbmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    K: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    BETA: *const __LAPACK_double_complex,
    Y: *mut __LAPACK_double_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_zhbmv.unwrap()(ORDER, UPLO, N, K, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_chemv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    BETA: *const __LAPACK_float_complex,
    Y: *mut __LAPACK_float_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_chemv.unwrap()(ORDER, UPLO, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_zhemv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    BETA: *const __LAPACK_double_complex,
    Y: *mut __LAPACK_double_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_zhemv.unwrap()(ORDER, UPLO, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_cher(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f32,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    A: *mut __LAPACK_float_complex,
    LDA: blas_int,
) {
    dyload_lib().cblas_cher.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, A, LDA)
}

pub unsafe fn cblas_zher(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f64,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    A: *mut __LAPACK_double_complex,
    LDA: blas_int,
) {
    dyload_lib().cblas_zher.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, A, LDA)
}

pub unsafe fn cblas_cher2(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    Y: *const __LAPACK_float_complex,
    INCY: blas_int,
    A: *mut __LAPACK_float_complex,
    LDA: blas_int,
) {
    dyload_lib().cblas_cher2.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn cblas_zher2(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    Y: *const __LAPACK_double_complex,
    INCY: blas_int,
    A: *mut __LAPACK_double_complex,
    LDA: blas_int,
) {
    dyload_lib().cblas_zher2.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn cblas_chpmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    AP: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    BETA: *const __LAPACK_float_complex,
    Y: *mut __LAPACK_float_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_chpmv.unwrap()(ORDER, UPLO, N, ALPHA, AP, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_zhpmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    AP: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    BETA: *const __LAPACK_double_complex,
    Y: *mut __LAPACK_double_complex,
    INCY: blas_int,
) {
    dyload_lib().cblas_zhpmv.unwrap()(ORDER, UPLO, N, ALPHA, AP, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_chpr(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f32,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    A: *mut __LAPACK_float_complex,
) {
    dyload_lib().cblas_chpr.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, A)
}

pub unsafe fn cblas_zhpr(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f64,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    A: *mut __LAPACK_double_complex,
) {
    dyload_lib().cblas_zhpr.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, A)
}

pub unsafe fn cblas_chpr2(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: blas_int,
    Y: *const __LAPACK_float_complex,
    INCY: blas_int,
    AP: *mut __LAPACK_float_complex,
) {
    dyload_lib().cblas_chpr2.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, Y, INCY, AP)
}

pub unsafe fn cblas_zhpr2(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: blas_int,
    Y: *const __LAPACK_double_complex,
    INCY: blas_int,
    AP: *mut __LAPACK_double_complex,
) {
    dyload_lib().cblas_zhpr2.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, Y, INCY, AP)
}

pub unsafe fn cblas_ssbmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    K: blas_int,
    ALPHA: f32,
    A: *const f32,
    LDA: blas_int,
    X: *const f32,
    INCX: blas_int,
    BETA: f32,
    Y: *mut f32,
    INCY: blas_int,
) {
    dyload_lib().cblas_ssbmv.unwrap()(ORDER, UPLO, N, K, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_dsbmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    K: blas_int,
    ALPHA: f64,
    A: *const f64,
    LDA: blas_int,
    X: *const f64,
    INCX: blas_int,
    BETA: f64,
    Y: *mut f64,
    INCY: blas_int,
) {
    dyload_lib().cblas_dsbmv.unwrap()(ORDER, UPLO, N, K, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_sspmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f32,
    AP: *const f32,
    X: *const f32,
    INCX: blas_int,
    BETA: f32,
    Y: *mut f32,
    INCY: blas_int,
) {
    dyload_lib().cblas_sspmv.unwrap()(ORDER, UPLO, N, ALPHA, AP, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_dspmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f64,
    AP: *const f64,
    X: *const f64,
    INCX: blas_int,
    BETA: f64,
    Y: *mut f64,
    INCY: blas_int,
) {
    dyload_lib().cblas_dspmv.unwrap()(ORDER, UPLO, N, ALPHA, AP, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_sspr(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f32,
    X: *const f32,
    INCX: blas_int,
    AP: *mut f32,
) {
    dyload_lib().cblas_sspr.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, AP)
}

pub unsafe fn cblas_dspr(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f64,
    X: *const f64,
    INCX: blas_int,
    AP: *mut f64,
) {
    dyload_lib().cblas_dspr.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, AP)
}

pub unsafe fn cblas_sspr2(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f32,
    X: *const f32,
    INCX: blas_int,
    Y: *const f32,
    INCY: blas_int,
    A: *mut f32,
) {
    dyload_lib().cblas_sspr2.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, Y, INCY, A)
}

pub unsafe fn cblas_dspr2(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f64,
    X: *const f64,
    INCX: blas_int,
    Y: *const f64,
    INCY: blas_int,
    A: *mut f64,
) {
    dyload_lib().cblas_dspr2.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, Y, INCY, A)
}

pub unsafe fn cblas_ssymv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f32,
    A: *const f32,
    LDA: blas_int,
    X: *const f32,
    INCX: blas_int,
    BETA: f32,
    Y: *mut f32,
    INCY: blas_int,
) {
    dyload_lib().cblas_ssymv.unwrap()(ORDER, UPLO, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_dsymv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f64,
    A: *const f64,
    LDA: blas_int,
    X: *const f64,
    INCX: blas_int,
    BETA: f64,
    Y: *mut f64,
    INCY: blas_int,
) {
    dyload_lib().cblas_dsymv.unwrap()(ORDER, UPLO, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cblas_ssyr(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f32,
    X: *const f32,
    INCX: blas_int,
    A: *mut f32,
    LDA: blas_int,
) {
    dyload_lib().cblas_ssyr.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, A, LDA)
}

pub unsafe fn cblas_dsyr(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f64,
    X: *const f64,
    INCX: blas_int,
    A: *mut f64,
    LDA: blas_int,
) {
    dyload_lib().cblas_dsyr.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, A, LDA)
}

pub unsafe fn cblas_ssyr2(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f32,
    X: *const f32,
    INCX: blas_int,
    Y: *const f32,
    INCY: blas_int,
    A: *mut f32,
    LDA: blas_int,
) {
    dyload_lib().cblas_ssyr2.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn cblas_dsyr2(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    N: blas_int,
    ALPHA: f64,
    X: *const f64,
    INCX: blas_int,
    Y: *const f64,
    INCY: blas_int,
    A: *mut f64,
    LDA: blas_int,
) {
    dyload_lib().cblas_dsyr2.unwrap()(ORDER, UPLO, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn cblas_stbmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    K: blas_int,
    A: *const f32,
    LDA: blas_int,
    X: *mut f32,
    INCX: blas_int,
) {
    dyload_lib().cblas_stbmv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn cblas_dtbmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    K: blas_int,
    A: *const f64,
    LDA: blas_int,
    X: *mut f64,
    INCX: blas_int,
) {
    dyload_lib().cblas_dtbmv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn cblas_ctbmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    K: blas_int,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    X: *mut __LAPACK_float_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_ctbmv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn cblas_ztbmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    K: blas_int,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    X: *mut __LAPACK_double_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_ztbmv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn cblas_stbsv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    K: blas_int,
    A: *const f32,
    LDA: blas_int,
    X: *mut f32,
    INCX: blas_int,
) {
    dyload_lib().cblas_stbsv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn cblas_dtbsv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    K: blas_int,
    A: *const f64,
    LDA: blas_int,
    X: *mut f64,
    INCX: blas_int,
) {
    dyload_lib().cblas_dtbsv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn cblas_ctbsv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    K: blas_int,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    X: *mut __LAPACK_float_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_ctbsv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn cblas_ztbsv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    K: blas_int,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    X: *mut __LAPACK_double_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_ztbsv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn cblas_stpmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    AP: *const f32,
    X: *mut f32,
    INCX: blas_int,
) {
    dyload_lib().cblas_stpmv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, AP, X, INCX)
}

pub unsafe fn cblas_dtpmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    AP: *const f64,
    X: *mut f64,
    INCX: blas_int,
) {
    dyload_lib().cblas_dtpmv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, AP, X, INCX)
}

pub unsafe fn cblas_ctpmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    AP: *const __LAPACK_float_complex,
    X: *mut __LAPACK_float_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_ctpmv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, AP, X, INCX)
}

pub unsafe fn cblas_ztpmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    AP: *const __LAPACK_double_complex,
    X: *mut __LAPACK_double_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_ztpmv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, AP, X, INCX)
}

pub unsafe fn cblas_stpsv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    AP: *const f32,
    X: *mut f32,
    INCX: blas_int,
) {
    dyload_lib().cblas_stpsv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, AP, X, INCX)
}

pub unsafe fn cblas_dtpsv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    AP: *const f64,
    X: *mut f64,
    INCX: blas_int,
) {
    dyload_lib().cblas_dtpsv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, AP, X, INCX)
}

pub unsafe fn cblas_ctpsv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    AP: *const __LAPACK_float_complex,
    X: *mut __LAPACK_float_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_ctpsv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, AP, X, INCX)
}

pub unsafe fn cblas_ztpsv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    AP: *const __LAPACK_double_complex,
    X: *mut __LAPACK_double_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_ztpsv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, AP, X, INCX)
}

pub unsafe fn cblas_strmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    A: *const f32,
    LDA: blas_int,
    X: *mut f32,
    INCX: blas_int,
) {
    dyload_lib().cblas_strmv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn cblas_dtrmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    A: *const f64,
    LDA: blas_int,
    X: *mut f64,
    INCX: blas_int,
) {
    dyload_lib().cblas_dtrmv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn cblas_ctrmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    X: *mut __LAPACK_float_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_ctrmv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn cblas_ztrmv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    X: *mut __LAPACK_double_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_ztrmv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn cblas_strsv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    A: *const f32,
    LDA: blas_int,
    X: *mut f32,
    INCX: blas_int,
) {
    dyload_lib().cblas_strsv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn cblas_dtrsv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    A: *const f64,
    LDA: blas_int,
    X: *mut f64,
    INCX: blas_int,
) {
    dyload_lib().cblas_dtrsv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn cblas_ctrsv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    X: *mut __LAPACK_float_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_ctrsv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn cblas_ztrsv(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    N: blas_int,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    X: *mut __LAPACK_double_complex,
    INCX: blas_int,
) {
    dyload_lib().cblas_ztrsv.unwrap()(ORDER, UPLO, TRANSA, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn cblas_sgemm(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    TRANSB: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    K: blas_int,
    ALPHA: f32,
    A: *const f32,
    LDA: blas_int,
    B: *const f32,
    LDB: blas_int,
    BETA: f32,
    C: *mut f32,
    LDC: blas_int,
) {
    dyload_lib().cblas_sgemm.unwrap()(
        ORDER, TRANSA, TRANSB, M, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC,
    )
}

pub unsafe fn cblas_dgemm(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    TRANSB: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    K: blas_int,
    ALPHA: f64,
    A: *const f64,
    LDA: blas_int,
    B: *const f64,
    LDB: blas_int,
    BETA: f64,
    C: *mut f64,
    LDC: blas_int,
) {
    dyload_lib().cblas_dgemm.unwrap()(
        ORDER, TRANSA, TRANSB, M, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC,
    )
}

pub unsafe fn cblas_cgemm(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    TRANSB: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    K: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    B: *const __LAPACK_float_complex,
    LDB: blas_int,
    BETA: *const __LAPACK_float_complex,
    C: *mut __LAPACK_float_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_cgemm.unwrap()(
        ORDER, TRANSA, TRANSB, M, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC,
    )
}

pub unsafe fn cblas_zgemm(
    ORDER: CBLAS_ORDER,
    TRANSA: CBLAS_TRANSPOSE,
    TRANSB: CBLAS_TRANSPOSE,
    M: blas_int,
    N: blas_int,
    K: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    B: *const __LAPACK_double_complex,
    LDB: blas_int,
    BETA: *const __LAPACK_double_complex,
    C: *mut __LAPACK_double_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_zgemm.unwrap()(
        ORDER, TRANSA, TRANSB, M, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC,
    )
}

pub unsafe fn cblas_chemm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    B: *const __LAPACK_float_complex,
    LDB: blas_int,
    BETA: *const __LAPACK_float_complex,
    C: *mut __LAPACK_float_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_chemm.unwrap()(ORDER, SIDE, UPLO, M, N, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn cblas_zhemm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    B: *const __LAPACK_double_complex,
    LDB: blas_int,
    BETA: *const __LAPACK_double_complex,
    C: *mut __LAPACK_double_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_zhemm.unwrap()(ORDER, SIDE, UPLO, M, N, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn cblas_cherk(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANS: CBLAS_TRANSPOSE,
    N: blas_int,
    K: blas_int,
    ALPHA: f32,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    BETA: f32,
    C: *mut __LAPACK_float_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_cherk.unwrap()(ORDER, UPLO, TRANS, N, K, ALPHA, A, LDA, BETA, C, LDC)
}

pub unsafe fn cblas_zherk(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANS: CBLAS_TRANSPOSE,
    N: blas_int,
    K: blas_int,
    ALPHA: f64,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    BETA: f64,
    C: *mut __LAPACK_double_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_zherk.unwrap()(ORDER, UPLO, TRANS, N, K, ALPHA, A, LDA, BETA, C, LDC)
}

pub unsafe fn cblas_cher2k(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANS: CBLAS_TRANSPOSE,
    N: blas_int,
    K: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    B: *const __LAPACK_float_complex,
    LDB: blas_int,
    BETA: f32,
    C: *mut __LAPACK_float_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_cher2k.unwrap()(
        ORDER, UPLO, TRANS, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC,
    )
}

pub unsafe fn cblas_zher2k(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANS: CBLAS_TRANSPOSE,
    N: blas_int,
    K: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    B: *const __LAPACK_double_complex,
    LDB: blas_int,
    BETA: f64,
    C: *mut __LAPACK_double_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_zher2k.unwrap()(
        ORDER, UPLO, TRANS, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC,
    )
}

pub unsafe fn cblas_ssymm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    M: blas_int,
    N: blas_int,
    ALPHA: f32,
    A: *const f32,
    LDA: blas_int,
    B: *const f32,
    LDB: blas_int,
    BETA: f32,
    C: *mut f32,
    LDC: blas_int,
) {
    dyload_lib().cblas_ssymm.unwrap()(ORDER, SIDE, UPLO, M, N, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn cblas_dsymm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    M: blas_int,
    N: blas_int,
    ALPHA: f64,
    A: *const f64,
    LDA: blas_int,
    B: *const f64,
    LDB: blas_int,
    BETA: f64,
    C: *mut f64,
    LDC: blas_int,
) {
    dyload_lib().cblas_dsymm.unwrap()(ORDER, SIDE, UPLO, M, N, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn cblas_csymm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    B: *const __LAPACK_float_complex,
    LDB: blas_int,
    BETA: *const __LAPACK_float_complex,
    C: *mut __LAPACK_float_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_csymm.unwrap()(ORDER, SIDE, UPLO, M, N, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn cblas_zsymm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    B: *const __LAPACK_double_complex,
    LDB: blas_int,
    BETA: *const __LAPACK_double_complex,
    C: *mut __LAPACK_double_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_zsymm.unwrap()(ORDER, SIDE, UPLO, M, N, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn cblas_ssyrk(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANS: CBLAS_TRANSPOSE,
    N: blas_int,
    K: blas_int,
    ALPHA: f32,
    A: *const f32,
    LDA: blas_int,
    BETA: f32,
    C: *mut f32,
    LDC: blas_int,
) {
    dyload_lib().cblas_ssyrk.unwrap()(ORDER, UPLO, TRANS, N, K, ALPHA, A, LDA, BETA, C, LDC)
}

pub unsafe fn cblas_dsyrk(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANS: CBLAS_TRANSPOSE,
    N: blas_int,
    K: blas_int,
    ALPHA: f64,
    A: *const f64,
    LDA: blas_int,
    BETA: f64,
    C: *mut f64,
    LDC: blas_int,
) {
    dyload_lib().cblas_dsyrk.unwrap()(ORDER, UPLO, TRANS, N, K, ALPHA, A, LDA, BETA, C, LDC)
}

pub unsafe fn cblas_csyrk(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANS: CBLAS_TRANSPOSE,
    N: blas_int,
    K: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    BETA: *const __LAPACK_float_complex,
    C: *mut __LAPACK_float_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_csyrk.unwrap()(ORDER, UPLO, TRANS, N, K, ALPHA, A, LDA, BETA, C, LDC)
}

pub unsafe fn cblas_zsyrk(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANS: CBLAS_TRANSPOSE,
    N: blas_int,
    K: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    BETA: *const __LAPACK_double_complex,
    C: *mut __LAPACK_double_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_zsyrk.unwrap()(ORDER, UPLO, TRANS, N, K, ALPHA, A, LDA, BETA, C, LDC)
}

pub unsafe fn cblas_ssyr2k(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANS: CBLAS_TRANSPOSE,
    N: blas_int,
    K: blas_int,
    ALPHA: f32,
    A: *const f32,
    LDA: blas_int,
    B: *const f32,
    LDB: blas_int,
    BETA: f32,
    C: *mut f32,
    LDC: blas_int,
) {
    dyload_lib().cblas_ssyr2k.unwrap()(
        ORDER, UPLO, TRANS, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC,
    )
}

pub unsafe fn cblas_dsyr2k(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANS: CBLAS_TRANSPOSE,
    N: blas_int,
    K: blas_int,
    ALPHA: f64,
    A: *const f64,
    LDA: blas_int,
    B: *const f64,
    LDB: blas_int,
    BETA: f64,
    C: *mut f64,
    LDC: blas_int,
) {
    dyload_lib().cblas_dsyr2k.unwrap()(
        ORDER, UPLO, TRANS, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC,
    )
}

pub unsafe fn cblas_csyr2k(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANS: CBLAS_TRANSPOSE,
    N: blas_int,
    K: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    B: *const __LAPACK_float_complex,
    LDB: blas_int,
    BETA: *const __LAPACK_float_complex,
    C: *mut __LAPACK_float_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_csyr2k.unwrap()(
        ORDER, UPLO, TRANS, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC,
    )
}

pub unsafe fn cblas_zsyr2k(
    ORDER: CBLAS_ORDER,
    UPLO: CBLAS_UPLO,
    TRANS: CBLAS_TRANSPOSE,
    N: blas_int,
    K: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    B: *const __LAPACK_double_complex,
    LDB: blas_int,
    BETA: *const __LAPACK_double_complex,
    C: *mut __LAPACK_double_complex,
    LDC: blas_int,
) {
    dyload_lib().cblas_zsyr2k.unwrap()(
        ORDER, UPLO, TRANS, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC,
    )
}

pub unsafe fn cblas_strmm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    M: blas_int,
    N: blas_int,
    ALPHA: f32,
    A: *const f32,
    LDA: blas_int,
    B: *mut f32,
    LDB: blas_int,
) {
    dyload_lib().cblas_strmm.unwrap()(ORDER, SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn cblas_dtrmm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    M: blas_int,
    N: blas_int,
    ALPHA: f64,
    A: *const f64,
    LDA: blas_int,
    B: *mut f64,
    LDB: blas_int,
) {
    dyload_lib().cblas_dtrmm.unwrap()(ORDER, SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn cblas_ctrmm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    B: *mut __LAPACK_float_complex,
    LDB: blas_int,
) {
    dyload_lib().cblas_ctrmm.unwrap()(ORDER, SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn cblas_ztrmm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    B: *mut __LAPACK_double_complex,
    LDB: blas_int,
) {
    dyload_lib().cblas_ztrmm.unwrap()(ORDER, SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn cblas_strsm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    M: blas_int,
    N: blas_int,
    ALPHA: f32,
    A: *const f32,
    LDA: blas_int,
    B: *mut f32,
    LDB: blas_int,
) {
    dyload_lib().cblas_strsm.unwrap()(ORDER, SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn cblas_dtrsm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    M: blas_int,
    N: blas_int,
    ALPHA: f64,
    A: *const f64,
    LDA: blas_int,
    B: *mut f64,
    LDB: blas_int,
) {
    dyload_lib().cblas_dtrsm.unwrap()(ORDER, SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn cblas_ctrsm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: blas_int,
    B: *mut __LAPACK_float_complex,
    LDB: blas_int,
) {
    dyload_lib().cblas_ctrsm.unwrap()(ORDER, SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn cblas_ztrsm(
    ORDER: CBLAS_ORDER,
    SIDE: CBLAS_SIDE,
    UPLO: CBLAS_UPLO,
    TRANSA: CBLAS_TRANSPOSE,
    DIAG: CBLAS_DIAG,
    M: blas_int,
    N: blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: blas_int,
    B: *mut __LAPACK_double_complex,
    LDB: blas_int,
) {
    dyload_lib().cblas_ztrsm.unwrap()(ORDER, SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}
