//! Compatible implementation for dynamic-loading.
//!
//! This requires custom `dyload_lib` definition in mod.rs, or visible from
//! current layer of module.
//!
//! This file is generated automatically.

use super::*;

pub unsafe fn xerbla_(srname: *mut c_char, info: *mut blas_int) {
    dyload_lib().xerbla_.unwrap()(srname, info)
}

pub unsafe fn isamax_(N: *const blas_int, X: *const f32, INCX: *const blas_int) -> blas_int {
    dyload_lib().isamax_.unwrap()(N, X, INCX)
}

pub unsafe fn idamax_(N: *const blas_int, X: *const f64, INCX: *const blas_int) -> blas_int {
    dyload_lib().idamax_.unwrap()(N, X, INCX)
}

pub unsafe fn icamax_(
    N: *const blas_int,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
) -> blas_int {
    dyload_lib().icamax_.unwrap()(N, X, INCX)
}

pub unsafe fn izamax_(
    N: *const blas_int,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
) -> blas_int {
    dyload_lib().izamax_.unwrap()(N, X, INCX)
}

pub unsafe fn sasum_(N: *const blas_int, X: *const f32, INCX: *const blas_int) -> f32 {
    dyload_lib().sasum_.unwrap()(N, X, INCX)
}

pub unsafe fn dasum_(N: *const blas_int, X: *const f64, INCX: *const blas_int) -> f64 {
    dyload_lib().dasum_.unwrap()(N, X, INCX)
}

pub unsafe fn scasum_(
    N: *const blas_int,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
) -> f32 {
    dyload_lib().scasum_.unwrap()(N, X, INCX)
}

pub unsafe fn dzasum_(
    N: *const blas_int,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
) -> f64 {
    dyload_lib().dzasum_.unwrap()(N, X, INCX)
}

pub unsafe fn saxpy_(
    N: *const blas_int,
    ALPHA: *const f32,
    X: *const f32,
    INCX: *const blas_int,
    Y: *mut f32,
    INCY: *const blas_int,
) {
    dyload_lib().saxpy_.unwrap()(N, ALPHA, X, INCX, Y, INCY)
}

pub unsafe fn daxpy_(
    N: *const blas_int,
    ALPHA: *const f64,
    X: *const f64,
    INCX: *const blas_int,
    Y: *mut f64,
    INCY: *const blas_int,
) {
    dyload_lib().daxpy_.unwrap()(N, ALPHA, X, INCX, Y, INCY)
}

pub unsafe fn caxpy_(
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    Y: *mut __LAPACK_float_complex,
    INCY: *const blas_int,
) {
    dyload_lib().caxpy_.unwrap()(N, ALPHA, X, INCX, Y, INCY)
}

pub unsafe fn zaxpy_(
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    Y: *mut __LAPACK_double_complex,
    INCY: *const blas_int,
) {
    dyload_lib().zaxpy_.unwrap()(N, ALPHA, X, INCX, Y, INCY)
}

pub unsafe fn saxpby_(
    N: *const blas_int,
    ALPHA: *const f32,
    X: *const f32,
    INCX: *const blas_int,
    BETA: *const f32,
    Y: *mut f32,
    INCY: *const blas_int,
) {
    dyload_lib().saxpby_.unwrap()(N, ALPHA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn daxpby_(
    N: *const blas_int,
    ALPHA: *const f64,
    X: *const f64,
    INCX: *const blas_int,
    BETA: *const f64,
    Y: *mut f64,
    INCY: *const blas_int,
) {
    dyload_lib().daxpby_.unwrap()(N, ALPHA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn caxpby_(
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    BETA: *const __LAPACK_float_complex,
    Y: *mut __LAPACK_float_complex,
    INCY: *const blas_int,
) {
    dyload_lib().caxpby_.unwrap()(N, ALPHA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn zaxpby_(
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    BETA: *const __LAPACK_double_complex,
    Y: *mut __LAPACK_double_complex,
    INCY: *const blas_int,
) {
    dyload_lib().zaxpby_.unwrap()(N, ALPHA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn scopy_(
    N: *const blas_int,
    X: *const f32,
    INCX: *const blas_int,
    Y: *mut f32,
    INCY: *const blas_int,
) {
    dyload_lib().scopy_.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn dcopy_(
    N: *const blas_int,
    X: *const f64,
    INCX: *const blas_int,
    Y: *mut f64,
    INCY: *const blas_int,
) {
    dyload_lib().dcopy_.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn ccopy_(
    N: *const blas_int,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    Y: *mut __LAPACK_float_complex,
    INCY: *const blas_int,
) {
    dyload_lib().ccopy_.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn zcopy_(
    N: *const blas_int,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    Y: *mut __LAPACK_double_complex,
    INCY: *const blas_int,
) {
    dyload_lib().zcopy_.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn sdot_(
    N: *const blas_int,
    X: *const f32,
    INCX: *const blas_int,
    Y: *const f32,
    INCY: *const blas_int,
) -> f32 {
    dyload_lib().sdot_.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn ddot_(
    N: *const blas_int,
    X: *const f64,
    INCX: *const blas_int,
    Y: *const f64,
    INCY: *const blas_int,
) -> f64 {
    dyload_lib().ddot_.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cdotu_(
    ret_val: *mut __LAPACK_float_complex,
    N: *const blas_int,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    Y: *const __LAPACK_float_complex,
    INCY: *const blas_int,
) {
    dyload_lib().cdotu_.unwrap()(ret_val, N, X, INCX, Y, INCY)
}

pub unsafe fn zdotu_(
    ret_val: *mut __LAPACK_double_complex,
    N: *const blas_int,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    Y: *const __LAPACK_double_complex,
    INCY: *const blas_int,
) {
    dyload_lib().zdotu_.unwrap()(ret_val, N, X, INCX, Y, INCY)
}

pub unsafe fn cdotc_(
    ret_val: *mut __LAPACK_float_complex,
    N: *const blas_int,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    Y: *const __LAPACK_float_complex,
    INCY: *const blas_int,
) {
    dyload_lib().cdotc_.unwrap()(ret_val, N, X, INCX, Y, INCY)
}

pub unsafe fn zdotc_(
    ret_val: *mut __LAPACK_double_complex,
    N: *const blas_int,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    Y: *const __LAPACK_double_complex,
    INCY: *const blas_int,
) {
    dyload_lib().zdotc_.unwrap()(ret_val, N, X, INCX, Y, INCY)
}

pub unsafe fn sdsdot_(
    N: *const blas_int,
    ALPHA: *const f32,
    X: *const f32,
    INCX: *const blas_int,
    Y: *const f32,
    INCY: *const blas_int,
) -> f32 {
    dyload_lib().sdsdot_.unwrap()(N, ALPHA, X, INCX, Y, INCY)
}

pub unsafe fn dsdot_(
    N: *const blas_int,
    X: *const f32,
    INCX: *const blas_int,
    Y: *const f32,
    INCY: *const blas_int,
) -> f64 {
    dyload_lib().dsdot_.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn snrm2_(N: *const blas_int, X: *const f32, INCX: *const blas_int) -> f32 {
    dyload_lib().snrm2_.unwrap()(N, X, INCX)
}

pub unsafe fn dnrm2_(N: *const blas_int, X: *const f64, INCX: *const blas_int) -> f64 {
    dyload_lib().dnrm2_.unwrap()(N, X, INCX)
}

pub unsafe fn scnrm2_(
    N: *const blas_int,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
) -> f32 {
    dyload_lib().scnrm2_.unwrap()(N, X, INCX)
}

pub unsafe fn dznrm2_(
    N: *const blas_int,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
) -> f64 {
    dyload_lib().dznrm2_.unwrap()(N, X, INCX)
}

pub unsafe fn srot_(
    N: *const blas_int,
    X: *mut f32,
    INCX: *const blas_int,
    Y: *mut f32,
    INCY: *const blas_int,
    C: *const f32,
    S: *const f32,
) {
    dyload_lib().srot_.unwrap()(N, X, INCX, Y, INCY, C, S)
}

pub unsafe fn drot_(
    N: *const blas_int,
    X: *mut f64,
    INCX: *const blas_int,
    Y: *mut f64,
    INCY: *const blas_int,
    C: *const f64,
    S: *const f64,
) {
    dyload_lib().drot_.unwrap()(N, X, INCX, Y, INCY, C, S)
}

pub unsafe fn csrot_(
    N: *const blas_int,
    X: *mut __LAPACK_float_complex,
    INCX: *const blas_int,
    Y: *mut __LAPACK_float_complex,
    INCY: *const blas_int,
    C: *const f32,
    S: *const f32,
) {
    dyload_lib().csrot_.unwrap()(N, X, INCX, Y, INCY, C, S)
}

pub unsafe fn zdrot_(
    N: *const blas_int,
    X: *mut __LAPACK_double_complex,
    INCX: *const blas_int,
    Y: *mut __LAPACK_double_complex,
    INCY: *const blas_int,
    C: *const f64,
    S: *const f64,
) {
    dyload_lib().zdrot_.unwrap()(N, X, INCX, Y, INCY, C, S)
}

pub unsafe fn srotg_(A: *mut f32, B: *mut f32, C: *mut f32, S: *mut f32) {
    dyload_lib().srotg_.unwrap()(A, B, C, S)
}

pub unsafe fn drotg_(A: *mut f64, B: *mut f64, C: *mut f64, S: *mut f64) {
    dyload_lib().drotg_.unwrap()(A, B, C, S)
}

pub unsafe fn crotg_(
    A: *mut __LAPACK_float_complex,
    B: *mut __LAPACK_float_complex,
    C: *mut f32,
    S: *mut __LAPACK_float_complex,
) {
    dyload_lib().crotg_.unwrap()(A, B, C, S)
}

pub unsafe fn zrotg_(
    A: *mut __LAPACK_double_complex,
    B: *mut __LAPACK_double_complex,
    C: *mut f64,
    S: *mut __LAPACK_double_complex,
) {
    dyload_lib().zrotg_.unwrap()(A, B, C, S)
}

pub unsafe fn srotm_(
    N: *const blas_int,
    X: *mut f32,
    INCX: *const blas_int,
    Y: *mut f32,
    INCY: *const blas_int,
    PARAM: *const f32,
) {
    dyload_lib().srotm_.unwrap()(N, X, INCX, Y, INCY, PARAM)
}

pub unsafe fn drotm_(
    N: *const blas_int,
    X: *mut f64,
    INCX: *const blas_int,
    Y: *mut f64,
    INCY: *const blas_int,
    PARAM: *const f64,
) {
    dyload_lib().drotm_.unwrap()(N, X, INCX, Y, INCY, PARAM)
}

pub unsafe fn srotmg_(D1: *mut f32, D2: *mut f32, X1: *mut f32, Y1: *const f32, PARAM: *mut f32) {
    dyload_lib().srotmg_.unwrap()(D1, D2, X1, Y1, PARAM)
}

pub unsafe fn drotmg_(D1: *mut f64, D2: *mut f64, X1: *mut f64, Y1: *const f64, PARAM: *mut f64) {
    dyload_lib().drotmg_.unwrap()(D1, D2, X1, Y1, PARAM)
}

pub unsafe fn sscal_(N: *const blas_int, ALPHA: *const f32, X: *mut f32, INCX: *const blas_int) {
    dyload_lib().sscal_.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn dscal_(N: *const blas_int, ALPHA: *const f64, X: *mut f64, INCX: *const blas_int) {
    dyload_lib().dscal_.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn cscal_(
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *mut __LAPACK_float_complex,
    INCX: *const blas_int,
) {
    dyload_lib().cscal_.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn zscal_(
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *mut __LAPACK_double_complex,
    INCX: *const blas_int,
) {
    dyload_lib().zscal_.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn csscal_(
    N: *const blas_int,
    ALPHA: *const f32,
    X: *mut __LAPACK_float_complex,
    INCX: *const blas_int,
) {
    dyload_lib().csscal_.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn zdscal_(
    N: *const blas_int,
    ALPHA: *const f64,
    X: *mut __LAPACK_double_complex,
    INCX: *const blas_int,
) {
    dyload_lib().zdscal_.unwrap()(N, ALPHA, X, INCX)
}

pub unsafe fn sswap_(
    N: *const blas_int,
    X: *mut f32,
    INCX: *const blas_int,
    Y: *mut f32,
    INCY: *const blas_int,
) {
    dyload_lib().sswap_.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn dswap_(
    N: *const blas_int,
    X: *mut f64,
    INCX: *const blas_int,
    Y: *mut f64,
    INCY: *const blas_int,
) {
    dyload_lib().dswap_.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn cswap_(
    N: *const blas_int,
    X: *mut __LAPACK_float_complex,
    INCX: *const blas_int,
    Y: *mut __LAPACK_float_complex,
    INCY: *const blas_int,
) {
    dyload_lib().cswap_.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn zswap_(
    N: *const blas_int,
    X: *mut __LAPACK_double_complex,
    INCX: *const blas_int,
    Y: *mut __LAPACK_double_complex,
    INCY: *const blas_int,
) {
    dyload_lib().zswap_.unwrap()(N, X, INCX, Y, INCY)
}

pub unsafe fn sgemv_(
    TRANS: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const f32,
    A: *const f32,
    LDA: *const blas_int,
    X: *const f32,
    INCX: *const blas_int,
    BETA: *const f32,
    Y: *mut f32,
    INCY: *const blas_int,
) {
    dyload_lib().sgemv_.unwrap()(TRANS, M, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn dgemv_(
    TRANS: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const f64,
    A: *const f64,
    LDA: *const blas_int,
    X: *const f64,
    INCX: *const blas_int,
    BETA: *const f64,
    Y: *mut f64,
    INCY: *const blas_int,
) {
    dyload_lib().dgemv_.unwrap()(TRANS, M, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cgemv_(
    TRANS: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    BETA: *const __LAPACK_float_complex,
    Y: *mut __LAPACK_float_complex,
    INCY: *const blas_int,
) {
    dyload_lib().cgemv_.unwrap()(TRANS, M, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn zgemv_(
    TRANS: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    BETA: *const __LAPACK_double_complex,
    Y: *mut __LAPACK_double_complex,
    INCY: *const blas_int,
) {
    dyload_lib().zgemv_.unwrap()(TRANS, M, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn sgbmv_(
    TRANS: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    KL: *const blas_int,
    KU: *const blas_int,
    ALPHA: *const f32,
    A: *const f32,
    LDA: *const blas_int,
    X: *const f32,
    INCX: *const blas_int,
    BETA: *const f32,
    Y: *mut f32,
    INCY: *const blas_int,
) {
    dyload_lib().sgbmv_.unwrap()(TRANS, M, N, KL, KU, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn dgbmv_(
    TRANS: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    KL: *const blas_int,
    KU: *const blas_int,
    ALPHA: *const f64,
    A: *const f64,
    LDA: *const blas_int,
    X: *const f64,
    INCX: *const blas_int,
    BETA: *const f64,
    Y: *mut f64,
    INCY: *const blas_int,
) {
    dyload_lib().dgbmv_.unwrap()(TRANS, M, N, KL, KU, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cgbmv_(
    TRANS: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    KL: *const blas_int,
    KU: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    BETA: *const __LAPACK_float_complex,
    Y: *mut __LAPACK_float_complex,
    INCY: *const blas_int,
) {
    dyload_lib().cgbmv_.unwrap()(TRANS, M, N, KL, KU, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn zgbmv_(
    TRANS: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    KL: *const blas_int,
    KU: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    BETA: *const __LAPACK_double_complex,
    Y: *mut __LAPACK_double_complex,
    INCY: *const blas_int,
) {
    dyload_lib().zgbmv_.unwrap()(TRANS, M, N, KL, KU, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn sger_(
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const f32,
    X: *const f32,
    INCX: *const blas_int,
    Y: *const f32,
    INCY: *const blas_int,
    A: *mut f32,
    LDA: *const blas_int,
) {
    dyload_lib().sger_.unwrap()(M, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn dger_(
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const f64,
    X: *const f64,
    INCX: *const blas_int,
    Y: *const f64,
    INCY: *const blas_int,
    A: *mut f64,
    LDA: *const blas_int,
) {
    dyload_lib().dger_.unwrap()(M, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn cgerc_(
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    Y: *const __LAPACK_float_complex,
    INCY: *const blas_int,
    A: *mut __LAPACK_float_complex,
    LDA: *const blas_int,
) {
    dyload_lib().cgerc_.unwrap()(M, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn zgerc_(
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    Y: *const __LAPACK_double_complex,
    INCY: *const blas_int,
    A: *mut __LAPACK_double_complex,
    LDA: *const blas_int,
) {
    dyload_lib().zgerc_.unwrap()(M, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn cgeru_(
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    Y: *const __LAPACK_float_complex,
    INCY: *const blas_int,
    A: *mut __LAPACK_float_complex,
    LDA: *const blas_int,
) {
    dyload_lib().cgeru_.unwrap()(M, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn zgeru_(
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    Y: *const __LAPACK_double_complex,
    INCY: *const blas_int,
    A: *mut __LAPACK_double_complex,
    LDA: *const blas_int,
) {
    dyload_lib().zgeru_.unwrap()(M, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn chbmv_(
    UPLO: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    BETA: *const __LAPACK_float_complex,
    Y: *mut __LAPACK_float_complex,
    INCY: *const blas_int,
) {
    dyload_lib().chbmv_.unwrap()(UPLO, N, K, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn zhbmv_(
    UPLO: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    BETA: *const __LAPACK_double_complex,
    Y: *mut __LAPACK_double_complex,
    INCY: *const blas_int,
) {
    dyload_lib().zhbmv_.unwrap()(UPLO, N, K, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn chemv_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    BETA: *const __LAPACK_float_complex,
    Y: *mut __LAPACK_float_complex,
    INCY: *const blas_int,
) {
    dyload_lib().chemv_.unwrap()(UPLO, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn zhemv_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    BETA: *const __LAPACK_double_complex,
    Y: *mut __LAPACK_double_complex,
    INCY: *const blas_int,
) {
    dyload_lib().zhemv_.unwrap()(UPLO, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn cher_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f32,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    A: *mut __LAPACK_float_complex,
    LDA: *const blas_int,
) {
    dyload_lib().cher_.unwrap()(UPLO, N, ALPHA, X, INCX, A, LDA)
}

pub unsafe fn zher_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f64,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    A: *mut __LAPACK_double_complex,
    LDA: *const blas_int,
) {
    dyload_lib().zher_.unwrap()(UPLO, N, ALPHA, X, INCX, A, LDA)
}

pub unsafe fn cher2_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    Y: *const __LAPACK_float_complex,
    INCY: *const blas_int,
    A: *mut __LAPACK_float_complex,
    LDA: *const blas_int,
) {
    dyload_lib().cher2_.unwrap()(UPLO, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn zher2_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    Y: *const __LAPACK_double_complex,
    INCY: *const blas_int,
    A: *mut __LAPACK_double_complex,
    LDA: *const blas_int,
) {
    dyload_lib().zher2_.unwrap()(UPLO, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn chpmv_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    AP: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    BETA: *const __LAPACK_float_complex,
    Y: *mut __LAPACK_float_complex,
    INCY: *const blas_int,
) {
    dyload_lib().chpmv_.unwrap()(UPLO, N, ALPHA, AP, X, INCX, BETA, Y, INCY)
}

pub unsafe fn zhpmv_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    AP: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    BETA: *const __LAPACK_double_complex,
    Y: *mut __LAPACK_double_complex,
    INCY: *const blas_int,
) {
    dyload_lib().zhpmv_.unwrap()(UPLO, N, ALPHA, AP, X, INCX, BETA, Y, INCY)
}

pub unsafe fn chpr_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f32,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    AP: *mut __LAPACK_float_complex,
) {
    dyload_lib().chpr_.unwrap()(UPLO, N, ALPHA, X, INCX, AP)
}

pub unsafe fn zhpr_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f64,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    AP: *mut __LAPACK_double_complex,
) {
    dyload_lib().zhpr_.unwrap()(UPLO, N, ALPHA, X, INCX, AP)
}

pub unsafe fn chpr2_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    X: *const __LAPACK_float_complex,
    INCX: *const blas_int,
    Y: *const __LAPACK_float_complex,
    INCY: *const blas_int,
    AP: *mut __LAPACK_float_complex,
) {
    dyload_lib().chpr2_.unwrap()(UPLO, N, ALPHA, X, INCX, Y, INCY, AP)
}

pub unsafe fn zhpr2_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    X: *const __LAPACK_double_complex,
    INCX: *const blas_int,
    Y: *const __LAPACK_double_complex,
    INCY: *const blas_int,
    AP: *mut __LAPACK_double_complex,
) {
    dyload_lib().zhpr2_.unwrap()(UPLO, N, ALPHA, X, INCX, Y, INCY, AP)
}

pub unsafe fn ssbmv_(
    UPLO: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const f32,
    A: *const f32,
    LDA: *const blas_int,
    X: *const f32,
    INCX: *const blas_int,
    BETA: *const f32,
    Y: *mut f32,
    INCY: *const blas_int,
) {
    dyload_lib().ssbmv_.unwrap()(UPLO, N, K, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn dsbmv_(
    UPLO: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const f64,
    A: *const f64,
    LDA: *const blas_int,
    X: *const f64,
    INCX: *const blas_int,
    BETA: *const f64,
    Y: *mut f64,
    INCY: *const blas_int,
) {
    dyload_lib().dsbmv_.unwrap()(UPLO, N, K, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn sspmv_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f32,
    AP: *const f32,
    X: *const f32,
    INCX: *const blas_int,
    BETA: *const f32,
    Y: *mut f32,
    INCY: *const blas_int,
) {
    dyload_lib().sspmv_.unwrap()(UPLO, N, ALPHA, AP, X, INCX, BETA, Y, INCY)
}

pub unsafe fn dspmv_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f64,
    AP: *const f64,
    X: *const f64,
    INCX: *const blas_int,
    BETA: *const f64,
    Y: *mut f64,
    INCY: *const blas_int,
) {
    dyload_lib().dspmv_.unwrap()(UPLO, N, ALPHA, AP, X, INCX, BETA, Y, INCY)
}

pub unsafe fn sspr_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f32,
    X: *const f32,
    INCX: *const blas_int,
    AP: *mut f32,
) {
    dyload_lib().sspr_.unwrap()(UPLO, N, ALPHA, X, INCX, AP)
}

pub unsafe fn dspr_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f64,
    X: *const f64,
    INCX: *const blas_int,
    AP: *mut f64,
) {
    dyload_lib().dspr_.unwrap()(UPLO, N, ALPHA, X, INCX, AP)
}

pub unsafe fn sspr2_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f32,
    X: *const f32,
    INCX: *const blas_int,
    Y: *const f32,
    INCY: *const blas_int,
    AP: *mut f32,
) {
    dyload_lib().sspr2_.unwrap()(UPLO, N, ALPHA, X, INCX, Y, INCY, AP)
}

pub unsafe fn dspr2_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f64,
    X: *const f64,
    INCX: *const blas_int,
    Y: *const f64,
    INCY: *const blas_int,
    AP: *mut f64,
) {
    dyload_lib().dspr2_.unwrap()(UPLO, N, ALPHA, X, INCX, Y, INCY, AP)
}

pub unsafe fn ssymv_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f32,
    A: *const f32,
    LDA: *const blas_int,
    X: *const f32,
    INCX: *const blas_int,
    BETA: *const f32,
    Y: *mut f32,
    INCY: *const blas_int,
) {
    dyload_lib().ssymv_.unwrap()(UPLO, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn dsymv_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f64,
    A: *const f64,
    LDA: *const blas_int,
    X: *const f64,
    INCX: *const blas_int,
    BETA: *const f64,
    Y: *mut f64,
    INCY: *const blas_int,
) {
    dyload_lib().dsymv_.unwrap()(UPLO, N, ALPHA, A, LDA, X, INCX, BETA, Y, INCY)
}

pub unsafe fn ssyr_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f32,
    X: *const f32,
    INCX: *const blas_int,
    A: *mut f32,
    LDA: *const blas_int,
) {
    dyload_lib().ssyr_.unwrap()(UPLO, N, ALPHA, X, INCX, A, LDA)
}

pub unsafe fn dsyr_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f64,
    X: *const f64,
    INCX: *const blas_int,
    A: *mut f64,
    LDA: *const blas_int,
) {
    dyload_lib().dsyr_.unwrap()(UPLO, N, ALPHA, X, INCX, A, LDA)
}

pub unsafe fn ssyr2_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f32,
    X: *const f32,
    INCX: *const blas_int,
    Y: *const f32,
    INCY: *const blas_int,
    A: *mut f32,
    LDA: *const blas_int,
) {
    dyload_lib().ssyr2_.unwrap()(UPLO, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn dsyr2_(
    UPLO: *const c_char,
    N: *const blas_int,
    ALPHA: *const f64,
    X: *const f64,
    INCX: *const blas_int,
    Y: *const f64,
    INCY: *const blas_int,
    A: *mut f64,
    LDA: *const blas_int,
) {
    dyload_lib().dsyr2_.unwrap()(UPLO, N, ALPHA, X, INCX, Y, INCY, A, LDA)
}

pub unsafe fn stbmv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    A: *const f32,
    LDA: *const blas_int,
    X: *mut f32,
    INCX: *const blas_int,
) {
    dyload_lib().stbmv_.unwrap()(UPLO, TRANS, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn dtbmv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    A: *const f64,
    LDA: *const blas_int,
    X: *mut f64,
    INCX: *const blas_int,
) {
    dyload_lib().dtbmv_.unwrap()(UPLO, TRANS, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn ctbmv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    X: *mut __LAPACK_float_complex,
    INCX: *const blas_int,
) {
    dyload_lib().ctbmv_.unwrap()(UPLO, TRANS, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn ztbmv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    X: *mut __LAPACK_double_complex,
    INCX: *const blas_int,
) {
    dyload_lib().ztbmv_.unwrap()(UPLO, TRANS, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn stbsv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    A: *const f32,
    LDA: *const blas_int,
    X: *mut f32,
    INCX: *const blas_int,
) {
    dyload_lib().stbsv_.unwrap()(UPLO, TRANS, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn dtbsv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    A: *const f64,
    LDA: *const blas_int,
    X: *mut f64,
    INCX: *const blas_int,
) {
    dyload_lib().dtbsv_.unwrap()(UPLO, TRANS, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn ctbsv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    X: *mut __LAPACK_float_complex,
    INCX: *const blas_int,
) {
    dyload_lib().ctbsv_.unwrap()(UPLO, TRANS, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn ztbsv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    X: *mut __LAPACK_double_complex,
    INCX: *const blas_int,
) {
    dyload_lib().ztbsv_.unwrap()(UPLO, TRANS, DIAG, N, K, A, LDA, X, INCX)
}

pub unsafe fn stpmv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    AP: *const f32,
    X: *mut f32,
    INCX: *const blas_int,
) {
    dyload_lib().stpmv_.unwrap()(UPLO, TRANS, DIAG, N, AP, X, INCX)
}

pub unsafe fn dtpmv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    AP: *const f64,
    X: *mut f64,
    INCX: *const blas_int,
) {
    dyload_lib().dtpmv_.unwrap()(UPLO, TRANS, DIAG, N, AP, X, INCX)
}

pub unsafe fn ctpmv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    AP: *const __LAPACK_float_complex,
    X: *mut __LAPACK_float_complex,
    INCX: *const blas_int,
) {
    dyload_lib().ctpmv_.unwrap()(UPLO, TRANS, DIAG, N, AP, X, INCX)
}

pub unsafe fn ztpmv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    AP: *const __LAPACK_double_complex,
    X: *mut __LAPACK_double_complex,
    INCX: *const blas_int,
) {
    dyload_lib().ztpmv_.unwrap()(UPLO, TRANS, DIAG, N, AP, X, INCX)
}

pub unsafe fn stpsv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    AP: *const f32,
    X: *mut f32,
    INCX: *const blas_int,
) {
    dyload_lib().stpsv_.unwrap()(UPLO, TRANS, DIAG, N, AP, X, INCX)
}

pub unsafe fn dtpsv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    AP: *const f64,
    X: *mut f64,
    INCX: *const blas_int,
) {
    dyload_lib().dtpsv_.unwrap()(UPLO, TRANS, DIAG, N, AP, X, INCX)
}

pub unsafe fn ctpsv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    AP: *const __LAPACK_float_complex,
    X: *mut __LAPACK_float_complex,
    INCX: *const blas_int,
) {
    dyload_lib().ctpsv_.unwrap()(UPLO, TRANS, DIAG, N, AP, X, INCX)
}

pub unsafe fn ztpsv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    AP: *const __LAPACK_double_complex,
    X: *mut __LAPACK_double_complex,
    INCX: *const blas_int,
) {
    dyload_lib().ztpsv_.unwrap()(UPLO, TRANS, DIAG, N, AP, X, INCX)
}

pub unsafe fn strmv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    A: *const f32,
    LDA: *const blas_int,
    X: *mut f32,
    INCX: *const blas_int,
) {
    dyload_lib().strmv_.unwrap()(UPLO, TRANS, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn dtrmv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    A: *const f64,
    LDA: *const blas_int,
    X: *mut f64,
    INCX: *const blas_int,
) {
    dyload_lib().dtrmv_.unwrap()(UPLO, TRANS, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn ctrmv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    X: *mut __LAPACK_float_complex,
    INCX: *const blas_int,
) {
    dyload_lib().ctrmv_.unwrap()(UPLO, TRANS, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn ztrmv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    X: *mut __LAPACK_double_complex,
    INCX: *const blas_int,
) {
    dyload_lib().ztrmv_.unwrap()(UPLO, TRANS, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn strsv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    A: *const f32,
    LDA: *const blas_int,
    X: *mut f32,
    INCX: *const blas_int,
) {
    dyload_lib().strsv_.unwrap()(UPLO, TRANS, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn dtrsv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    A: *const f64,
    LDA: *const blas_int,
    X: *mut f64,
    INCX: *const blas_int,
) {
    dyload_lib().dtrsv_.unwrap()(UPLO, TRANS, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn ctrsv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    X: *mut __LAPACK_float_complex,
    INCX: *const blas_int,
) {
    dyload_lib().ctrsv_.unwrap()(UPLO, TRANS, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn ztrsv_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    DIAG: *const c_char,
    N: *const blas_int,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    X: *mut __LAPACK_double_complex,
    INCX: *const blas_int,
) {
    dyload_lib().ztrsv_.unwrap()(UPLO, TRANS, DIAG, N, A, LDA, X, INCX)
}

pub unsafe fn sgemm_(
    TRANSA: *const c_char,
    TRANSB: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const f32,
    A: *const f32,
    LDA: *const blas_int,
    B: *const f32,
    LDB: *const blas_int,
    BETA: *const f32,
    C: *mut f32,
    LDC: *const blas_int,
) {
    dyload_lib().sgemm_.unwrap()(TRANSA, TRANSB, M, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn dgemm_(
    TRANSA: *const c_char,
    TRANSB: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const f64,
    A: *const f64,
    LDA: *const blas_int,
    B: *const f64,
    LDB: *const blas_int,
    BETA: *const f64,
    C: *mut f64,
    LDC: *const blas_int,
) {
    dyload_lib().dgemm_.unwrap()(TRANSA, TRANSB, M, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn cgemm_(
    TRANSA: *const c_char,
    TRANSB: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    B: *const __LAPACK_float_complex,
    LDB: *const blas_int,
    BETA: *const __LAPACK_float_complex,
    C: *mut __LAPACK_float_complex,
    LDC: *const blas_int,
) {
    dyload_lib().cgemm_.unwrap()(TRANSA, TRANSB, M, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn zgemm_(
    TRANSA: *const c_char,
    TRANSB: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    B: *const __LAPACK_double_complex,
    LDB: *const blas_int,
    BETA: *const __LAPACK_double_complex,
    C: *mut __LAPACK_double_complex,
    LDC: *const blas_int,
) {
    dyload_lib().zgemm_.unwrap()(TRANSA, TRANSB, M, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn chemm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    B: *const __LAPACK_float_complex,
    LDB: *const blas_int,
    BETA: *const __LAPACK_float_complex,
    C: *mut __LAPACK_float_complex,
    LDC: *const blas_int,
) {
    dyload_lib().chemm_.unwrap()(SIDE, UPLO, M, N, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn zhemm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    B: *const __LAPACK_double_complex,
    LDB: *const blas_int,
    BETA: *const __LAPACK_double_complex,
    C: *mut __LAPACK_double_complex,
    LDC: *const blas_int,
) {
    dyload_lib().zhemm_.unwrap()(SIDE, UPLO, M, N, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn cherk_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const f32,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    BETA: *const f32,
    C: *mut __LAPACK_float_complex,
    LDC: *const blas_int,
) {
    dyload_lib().cherk_.unwrap()(UPLO, TRANS, N, K, ALPHA, A, LDA, BETA, C, LDC)
}

pub unsafe fn zherk_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const f64,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    BETA: *const f64,
    C: *mut __LAPACK_double_complex,
    LDC: *const blas_int,
) {
    dyload_lib().zherk_.unwrap()(UPLO, TRANS, N, K, ALPHA, A, LDA, BETA, C, LDC)
}

pub unsafe fn cher2k_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    B: *const __LAPACK_float_complex,
    LDB: *const blas_int,
    BETA: *const f32,
    C: *mut __LAPACK_float_complex,
    LDC: *const blas_int,
) {
    dyload_lib().cher2k_.unwrap()(UPLO, TRANS, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn zher2k_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    B: *const __LAPACK_double_complex,
    LDB: *const blas_int,
    BETA: *const f64,
    C: *mut __LAPACK_double_complex,
    LDC: *const blas_int,
) {
    dyload_lib().zher2k_.unwrap()(UPLO, TRANS, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn ssymm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const f32,
    A: *const f32,
    LDA: *const blas_int,
    B: *const f32,
    LDB: *const blas_int,
    BETA: *const f32,
    C: *mut f32,
    LDC: *const blas_int,
) {
    dyload_lib().ssymm_.unwrap()(SIDE, UPLO, M, N, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn dsymm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const f64,
    A: *const f64,
    LDA: *const blas_int,
    B: *const f64,
    LDB: *const blas_int,
    BETA: *const f64,
    C: *mut f64,
    LDC: *const blas_int,
) {
    dyload_lib().dsymm_.unwrap()(SIDE, UPLO, M, N, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn csymm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    B: *const __LAPACK_float_complex,
    LDB: *const blas_int,
    BETA: *const __LAPACK_float_complex,
    C: *mut __LAPACK_float_complex,
    LDC: *const blas_int,
) {
    dyload_lib().csymm_.unwrap()(SIDE, UPLO, M, N, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn zsymm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    B: *const __LAPACK_double_complex,
    LDB: *const blas_int,
    BETA: *const __LAPACK_double_complex,
    C: *mut __LAPACK_double_complex,
    LDC: *const blas_int,
) {
    dyload_lib().zsymm_.unwrap()(SIDE, UPLO, M, N, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn ssyrk_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const f32,
    A: *const f32,
    LDA: *const blas_int,
    BETA: *const f32,
    C: *mut f32,
    LDC: *const blas_int,
) {
    dyload_lib().ssyrk_.unwrap()(UPLO, TRANS, N, K, ALPHA, A, LDA, BETA, C, LDC)
}

pub unsafe fn dsyrk_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const f64,
    A: *const f64,
    LDA: *const blas_int,
    BETA: *const f64,
    C: *mut f64,
    LDC: *const blas_int,
) {
    dyload_lib().dsyrk_.unwrap()(UPLO, TRANS, N, K, ALPHA, A, LDA, BETA, C, LDC)
}

pub unsafe fn csyrk_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    BETA: *const __LAPACK_float_complex,
    C: *mut __LAPACK_float_complex,
    LDC: *const blas_int,
) {
    dyload_lib().csyrk_.unwrap()(UPLO, TRANS, N, K, ALPHA, A, LDA, BETA, C, LDC)
}

pub unsafe fn zsyrk_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    BETA: *const __LAPACK_double_complex,
    C: *mut __LAPACK_double_complex,
    LDC: *const blas_int,
) {
    dyload_lib().zsyrk_.unwrap()(UPLO, TRANS, N, K, ALPHA, A, LDA, BETA, C, LDC)
}

pub unsafe fn ssyr2k_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const f32,
    A: *const f32,
    LDA: *const blas_int,
    B: *const f32,
    LDB: *const blas_int,
    BETA: *const f32,
    C: *mut f32,
    LDC: *const blas_int,
) {
    dyload_lib().ssyr2k_.unwrap()(UPLO, TRANS, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn dsyr2k_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const f64,
    A: *const f64,
    LDA: *const blas_int,
    B: *const f64,
    LDB: *const blas_int,
    BETA: *const f64,
    C: *mut f64,
    LDC: *const blas_int,
) {
    dyload_lib().dsyr2k_.unwrap()(UPLO, TRANS, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn csyr2k_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    B: *const __LAPACK_float_complex,
    LDB: *const blas_int,
    BETA: *const __LAPACK_float_complex,
    C: *mut __LAPACK_float_complex,
    LDC: *const blas_int,
) {
    dyload_lib().csyr2k_.unwrap()(UPLO, TRANS, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn zsyr2k_(
    UPLO: *const c_char,
    TRANS: *const c_char,
    N: *const blas_int,
    K: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    B: *const __LAPACK_double_complex,
    LDB: *const blas_int,
    BETA: *const __LAPACK_double_complex,
    C: *mut __LAPACK_double_complex,
    LDC: *const blas_int,
) {
    dyload_lib().zsyr2k_.unwrap()(UPLO, TRANS, N, K, ALPHA, A, LDA, B, LDB, BETA, C, LDC)
}

pub unsafe fn strmm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    TRANSA: *const c_char,
    DIAG: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const f32,
    A: *const f32,
    LDA: *const blas_int,
    B: *mut f32,
    LDB: *const blas_int,
) {
    dyload_lib().strmm_.unwrap()(SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn dtrmm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    TRANSA: *const c_char,
    DIAG: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const f64,
    A: *const f64,
    LDA: *const blas_int,
    B: *mut f64,
    LDB: *const blas_int,
) {
    dyload_lib().dtrmm_.unwrap()(SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn ctrmm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    TRANSA: *const c_char,
    DIAG: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    B: *mut __LAPACK_float_complex,
    LDB: *const blas_int,
) {
    dyload_lib().ctrmm_.unwrap()(SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn ztrmm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    TRANSA: *const c_char,
    DIAG: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    B: *mut __LAPACK_double_complex,
    LDB: *const blas_int,
) {
    dyload_lib().ztrmm_.unwrap()(SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn strsm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    TRANSA: *const c_char,
    DIAG: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const f32,
    A: *const f32,
    LDA: *const blas_int,
    B: *mut f32,
    LDB: *const blas_int,
) {
    dyload_lib().strsm_.unwrap()(SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn dtrsm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    TRANSA: *const c_char,
    DIAG: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const f64,
    A: *const f64,
    LDA: *const blas_int,
    B: *mut f64,
    LDB: *const blas_int,
) {
    dyload_lib().dtrsm_.unwrap()(SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn ctrsm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    TRANSA: *const c_char,
    DIAG: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_float_complex,
    A: *const __LAPACK_float_complex,
    LDA: *const blas_int,
    B: *mut __LAPACK_float_complex,
    LDB: *const blas_int,
) {
    dyload_lib().ctrsm_.unwrap()(SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}

pub unsafe fn ztrsm_(
    SIDE: *const c_char,
    UPLO: *const c_char,
    TRANSA: *const c_char,
    DIAG: *const c_char,
    M: *const blas_int,
    N: *const blas_int,
    ALPHA: *const __LAPACK_double_complex,
    A: *const __LAPACK_double_complex,
    LDA: *const blas_int,
    B: *mut __LAPACK_double_complex,
    LDB: *const blas_int,
) {
    dyload_lib().ztrsm_.unwrap()(SIDE, UPLO, TRANSA, DIAG, M, N, ALPHA, A, LDA, B, LDB)
}
