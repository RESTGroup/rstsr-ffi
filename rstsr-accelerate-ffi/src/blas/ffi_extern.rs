//! FFI function declarations for non-dynamic-loading.
//!
//! This file is generated automatically.

use super::*;

unsafe extern "C" {
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_xerbla$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_xerbla$NEWLAPACK")]
    pub fn xerbla_(srname: *mut c_char, info: *mut blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_isamax$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_isamax$NEWLAPACK")]
    pub fn isamax_(N: *const blas_int, X: *const f32, INCX: *const blas_int) -> blas_int;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_idamax$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_idamax$NEWLAPACK")]
    pub fn idamax_(N: *const blas_int, X: *const f64, INCX: *const blas_int) -> blas_int;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_icamax$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_icamax$NEWLAPACK")]
    pub fn icamax_(
        N: *const blas_int,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
    ) -> blas_int;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_izamax$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_izamax$NEWLAPACK")]
    pub fn izamax_(
        N: *const blas_int,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
    ) -> blas_int;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_sasum$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_sasum$NEWLAPACK")]
    pub fn sasum_(N: *const blas_int, X: *const f32, INCX: *const blas_int) -> f32;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dasum$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dasum$NEWLAPACK")]
    pub fn dasum_(N: *const blas_int, X: *const f64, INCX: *const blas_int) -> f64;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_scasum$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_scasum$NEWLAPACK")]
    pub fn scasum_(
        N: *const blas_int,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
    ) -> f32;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dzasum$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dzasum$NEWLAPACK")]
    pub fn dzasum_(
        N: *const blas_int,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
    ) -> f64;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_saxpy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_saxpy$NEWLAPACK")]
    pub fn saxpy_(
        N: *const blas_int,
        ALPHA: *const f32,
        X: *const f32,
        INCX: *const blas_int,
        Y: *mut f32,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_daxpy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_daxpy$NEWLAPACK")]
    pub fn daxpy_(
        N: *const blas_int,
        ALPHA: *const f64,
        X: *const f64,
        INCX: *const blas_int,
        Y: *mut f64,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_caxpy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_caxpy$NEWLAPACK")]
    pub fn caxpy_(
        N: *const blas_int,
        ALPHA: *const __LAPACK_float_complex,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
        Y: *mut __LAPACK_float_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zaxpy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zaxpy$NEWLAPACK")]
    pub fn zaxpy_(
        N: *const blas_int,
        ALPHA: *const __LAPACK_double_complex,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
        Y: *mut __LAPACK_double_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_saxpby$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_saxpby$NEWLAPACK")]
    pub fn saxpby_(
        N: *const blas_int,
        ALPHA: *const f32,
        X: *const f32,
        INCX: *const blas_int,
        BETA: *const f32,
        Y: *mut f32,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_daxpby$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_daxpby$NEWLAPACK")]
    pub fn daxpby_(
        N: *const blas_int,
        ALPHA: *const f64,
        X: *const f64,
        INCX: *const blas_int,
        BETA: *const f64,
        Y: *mut f64,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_caxpby$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_caxpby$NEWLAPACK")]
    pub fn caxpby_(
        N: *const blas_int,
        ALPHA: *const __LAPACK_float_complex,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
        BETA: *const __LAPACK_float_complex,
        Y: *mut __LAPACK_float_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zaxpby$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zaxpby$NEWLAPACK")]
    pub fn zaxpby_(
        N: *const blas_int,
        ALPHA: *const __LAPACK_double_complex,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
        BETA: *const __LAPACK_double_complex,
        Y: *mut __LAPACK_double_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_scopy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_scopy$NEWLAPACK")]
    pub fn scopy_(
        N: *const blas_int,
        X: *const f32,
        INCX: *const blas_int,
        Y: *mut f32,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dcopy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dcopy$NEWLAPACK")]
    pub fn dcopy_(
        N: *const blas_int,
        X: *const f64,
        INCX: *const blas_int,
        Y: *mut f64,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ccopy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ccopy$NEWLAPACK")]
    pub fn ccopy_(
        N: *const blas_int,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
        Y: *mut __LAPACK_float_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zcopy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zcopy$NEWLAPACK")]
    pub fn zcopy_(
        N: *const blas_int,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
        Y: *mut __LAPACK_double_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_sdot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_sdot$NEWLAPACK")]
    pub fn sdot_(
        N: *const blas_int,
        X: *const f32,
        INCX: *const blas_int,
        Y: *const f32,
        INCY: *const blas_int,
    ) -> f32;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ddot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ddot$NEWLAPACK")]
    pub fn ddot_(
        N: *const blas_int,
        X: *const f64,
        INCX: *const blas_int,
        Y: *const f64,
        INCY: *const blas_int,
    ) -> f64;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cdotu$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cdotu$NEWLAPACK")]
    pub fn cdotu_(
        ret_val: *mut __LAPACK_float_complex,
        N: *const blas_int,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
        Y: *const __LAPACK_float_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zdotu$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zdotu$NEWLAPACK")]
    pub fn zdotu_(
        ret_val: *mut __LAPACK_double_complex,
        N: *const blas_int,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
        Y: *const __LAPACK_double_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cdotc$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cdotc$NEWLAPACK")]
    pub fn cdotc_(
        ret_val: *mut __LAPACK_float_complex,
        N: *const blas_int,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
        Y: *const __LAPACK_float_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zdotc$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zdotc$NEWLAPACK")]
    pub fn zdotc_(
        ret_val: *mut __LAPACK_double_complex,
        N: *const blas_int,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
        Y: *const __LAPACK_double_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_sdsdot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_sdsdot$NEWLAPACK")]
    pub fn sdsdot_(
        N: *const blas_int,
        ALPHA: *const f32,
        X: *const f32,
        INCX: *const blas_int,
        Y: *const f32,
        INCY: *const blas_int,
    ) -> f32;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dsdot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dsdot$NEWLAPACK")]
    pub fn dsdot_(
        N: *const blas_int,
        X: *const f32,
        INCX: *const blas_int,
        Y: *const f32,
        INCY: *const blas_int,
    ) -> f64;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_snrm2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_snrm2$NEWLAPACK")]
    pub fn snrm2_(N: *const blas_int, X: *const f32, INCX: *const blas_int) -> f32;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dnrm2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dnrm2$NEWLAPACK")]
    pub fn dnrm2_(N: *const blas_int, X: *const f64, INCX: *const blas_int) -> f64;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_scnrm2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_scnrm2$NEWLAPACK")]
    pub fn scnrm2_(
        N: *const blas_int,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
    ) -> f32;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dznrm2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dznrm2$NEWLAPACK")]
    pub fn dznrm2_(
        N: *const blas_int,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
    ) -> f64;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_srot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_srot$NEWLAPACK")]
    pub fn srot_(
        N: *const blas_int,
        X: *mut f32,
        INCX: *const blas_int,
        Y: *mut f32,
        INCY: *const blas_int,
        C: *const f32,
        S: *const f32,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_drot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_drot$NEWLAPACK")]
    pub fn drot_(
        N: *const blas_int,
        X: *mut f64,
        INCX: *const blas_int,
        Y: *mut f64,
        INCY: *const blas_int,
        C: *const f64,
        S: *const f64,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_csrot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_csrot$NEWLAPACK")]
    pub fn csrot_(
        N: *const blas_int,
        X: *mut __LAPACK_float_complex,
        INCX: *const blas_int,
        Y: *mut __LAPACK_float_complex,
        INCY: *const blas_int,
        C: *const f32,
        S: *const f32,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zdrot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zdrot$NEWLAPACK")]
    pub fn zdrot_(
        N: *const blas_int,
        X: *mut __LAPACK_double_complex,
        INCX: *const blas_int,
        Y: *mut __LAPACK_double_complex,
        INCY: *const blas_int,
        C: *const f64,
        S: *const f64,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_srotg$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_srotg$NEWLAPACK")]
    pub fn srotg_(A: *mut f32, B: *mut f32, C: *mut f32, S: *mut f32);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_drotg$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_drotg$NEWLAPACK")]
    pub fn drotg_(A: *mut f64, B: *mut f64, C: *mut f64, S: *mut f64);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_crotg$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_crotg$NEWLAPACK")]
    pub fn crotg_(
        A: *mut __LAPACK_float_complex,
        B: *mut __LAPACK_float_complex,
        C: *mut f32,
        S: *mut __LAPACK_float_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zrotg$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zrotg$NEWLAPACK")]
    pub fn zrotg_(
        A: *mut __LAPACK_double_complex,
        B: *mut __LAPACK_double_complex,
        C: *mut f64,
        S: *mut __LAPACK_double_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_srotm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_srotm$NEWLAPACK")]
    pub fn srotm_(
        N: *const blas_int,
        X: *mut f32,
        INCX: *const blas_int,
        Y: *mut f32,
        INCY: *const blas_int,
        PARAM: *const f32,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_drotm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_drotm$NEWLAPACK")]
    pub fn drotm_(
        N: *const blas_int,
        X: *mut f64,
        INCX: *const blas_int,
        Y: *mut f64,
        INCY: *const blas_int,
        PARAM: *const f64,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_srotmg$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_srotmg$NEWLAPACK")]
    pub fn srotmg_(D1: *mut f32, D2: *mut f32, X1: *mut f32, Y1: *const f32, PARAM: *mut f32);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_drotmg$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_drotmg$NEWLAPACK")]
    pub fn drotmg_(D1: *mut f64, D2: *mut f64, X1: *mut f64, Y1: *const f64, PARAM: *mut f64);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_sscal$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_sscal$NEWLAPACK")]
    pub fn sscal_(N: *const blas_int, ALPHA: *const f32, X: *mut f32, INCX: *const blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dscal$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dscal$NEWLAPACK")]
    pub fn dscal_(N: *const blas_int, ALPHA: *const f64, X: *mut f64, INCX: *const blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cscal$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cscal$NEWLAPACK")]
    pub fn cscal_(
        N: *const blas_int,
        ALPHA: *const __LAPACK_float_complex,
        X: *mut __LAPACK_float_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zscal$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zscal$NEWLAPACK")]
    pub fn zscal_(
        N: *const blas_int,
        ALPHA: *const __LAPACK_double_complex,
        X: *mut __LAPACK_double_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_csscal$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_csscal$NEWLAPACK")]
    pub fn csscal_(
        N: *const blas_int,
        ALPHA: *const f32,
        X: *mut __LAPACK_float_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zdscal$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zdscal$NEWLAPACK")]
    pub fn zdscal_(
        N: *const blas_int,
        ALPHA: *const f64,
        X: *mut __LAPACK_double_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_sswap$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_sswap$NEWLAPACK")]
    pub fn sswap_(
        N: *const blas_int,
        X: *mut f32,
        INCX: *const blas_int,
        Y: *mut f32,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dswap$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dswap$NEWLAPACK")]
    pub fn dswap_(
        N: *const blas_int,
        X: *mut f64,
        INCX: *const blas_int,
        Y: *mut f64,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cswap$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cswap$NEWLAPACK")]
    pub fn cswap_(
        N: *const blas_int,
        X: *mut __LAPACK_float_complex,
        INCX: *const blas_int,
        Y: *mut __LAPACK_float_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zswap$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zswap$NEWLAPACK")]
    pub fn zswap_(
        N: *const blas_int,
        X: *mut __LAPACK_double_complex,
        INCX: *const blas_int,
        Y: *mut __LAPACK_double_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_sgemv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_sgemv$NEWLAPACK")]
    pub fn sgemv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dgemv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dgemv$NEWLAPACK")]
    pub fn dgemv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cgemv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cgemv$NEWLAPACK")]
    pub fn cgemv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zgemv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zgemv$NEWLAPACK")]
    pub fn zgemv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_sgbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_sgbmv$NEWLAPACK")]
    pub fn sgbmv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dgbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dgbmv$NEWLAPACK")]
    pub fn dgbmv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cgbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cgbmv$NEWLAPACK")]
    pub fn cgbmv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zgbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zgbmv$NEWLAPACK")]
    pub fn zgbmv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_sger$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_sger$NEWLAPACK")]
    pub fn sger_(
        M: *const blas_int,
        N: *const blas_int,
        ALPHA: *const f32,
        X: *const f32,
        INCX: *const blas_int,
        Y: *const f32,
        INCY: *const blas_int,
        A: *mut f32,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dger$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dger$NEWLAPACK")]
    pub fn dger_(
        M: *const blas_int,
        N: *const blas_int,
        ALPHA: *const f64,
        X: *const f64,
        INCX: *const blas_int,
        Y: *const f64,
        INCY: *const blas_int,
        A: *mut f64,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cgerc$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cgerc$NEWLAPACK")]
    pub fn cgerc_(
        M: *const blas_int,
        N: *const blas_int,
        ALPHA: *const __LAPACK_float_complex,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
        Y: *const __LAPACK_float_complex,
        INCY: *const blas_int,
        A: *mut __LAPACK_float_complex,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zgerc$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zgerc$NEWLAPACK")]
    pub fn zgerc_(
        M: *const blas_int,
        N: *const blas_int,
        ALPHA: *const __LAPACK_double_complex,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
        Y: *const __LAPACK_double_complex,
        INCY: *const blas_int,
        A: *mut __LAPACK_double_complex,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cgeru$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cgeru$NEWLAPACK")]
    pub fn cgeru_(
        M: *const blas_int,
        N: *const blas_int,
        ALPHA: *const __LAPACK_float_complex,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
        Y: *const __LAPACK_float_complex,
        INCY: *const blas_int,
        A: *mut __LAPACK_float_complex,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zgeru$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zgeru$NEWLAPACK")]
    pub fn zgeru_(
        M: *const blas_int,
        N: *const blas_int,
        ALPHA: *const __LAPACK_double_complex,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
        Y: *const __LAPACK_double_complex,
        INCY: *const blas_int,
        A: *mut __LAPACK_double_complex,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_chbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_chbmv$NEWLAPACK")]
    pub fn chbmv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zhbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zhbmv$NEWLAPACK")]
    pub fn zhbmv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_chemv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_chemv$NEWLAPACK")]
    pub fn chemv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zhemv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zhemv$NEWLAPACK")]
    pub fn zhemv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cher$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cher$NEWLAPACK")]
    pub fn cher_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f32,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
        A: *mut __LAPACK_float_complex,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zher$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zher$NEWLAPACK")]
    pub fn zher_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f64,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
        A: *mut __LAPACK_double_complex,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cher2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cher2$NEWLAPACK")]
    pub fn cher2_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const __LAPACK_float_complex,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
        Y: *const __LAPACK_float_complex,
        INCY: *const blas_int,
        A: *mut __LAPACK_float_complex,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zher2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zher2$NEWLAPACK")]
    pub fn zher2_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const __LAPACK_double_complex,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
        Y: *const __LAPACK_double_complex,
        INCY: *const blas_int,
        A: *mut __LAPACK_double_complex,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_chpmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_chpmv$NEWLAPACK")]
    pub fn chpmv_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const __LAPACK_float_complex,
        AP: *const __LAPACK_float_complex,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
        BETA: *const __LAPACK_float_complex,
        Y: *mut __LAPACK_float_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zhpmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zhpmv$NEWLAPACK")]
    pub fn zhpmv_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const __LAPACK_double_complex,
        AP: *const __LAPACK_double_complex,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
        BETA: *const __LAPACK_double_complex,
        Y: *mut __LAPACK_double_complex,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_chpr$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_chpr$NEWLAPACK")]
    pub fn chpr_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f32,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
        AP: *mut __LAPACK_float_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zhpr$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zhpr$NEWLAPACK")]
    pub fn zhpr_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f64,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
        AP: *mut __LAPACK_double_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_chpr2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_chpr2$NEWLAPACK")]
    pub fn chpr2_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const __LAPACK_float_complex,
        X: *const __LAPACK_float_complex,
        INCX: *const blas_int,
        Y: *const __LAPACK_float_complex,
        INCY: *const blas_int,
        AP: *mut __LAPACK_float_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zhpr2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zhpr2$NEWLAPACK")]
    pub fn zhpr2_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const __LAPACK_double_complex,
        X: *const __LAPACK_double_complex,
        INCX: *const blas_int,
        Y: *const __LAPACK_double_complex,
        INCY: *const blas_int,
        AP: *mut __LAPACK_double_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ssbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ssbmv$NEWLAPACK")]
    pub fn ssbmv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dsbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dsbmv$NEWLAPACK")]
    pub fn dsbmv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_sspmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_sspmv$NEWLAPACK")]
    pub fn sspmv_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f32,
        AP: *const f32,
        X: *const f32,
        INCX: *const blas_int,
        BETA: *const f32,
        Y: *mut f32,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dspmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dspmv$NEWLAPACK")]
    pub fn dspmv_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f64,
        AP: *const f64,
        X: *const f64,
        INCX: *const blas_int,
        BETA: *const f64,
        Y: *mut f64,
        INCY: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_sspr$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_sspr$NEWLAPACK")]
    pub fn sspr_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f32,
        X: *const f32,
        INCX: *const blas_int,
        AP: *mut f32,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dspr$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dspr$NEWLAPACK")]
    pub fn dspr_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f64,
        X: *const f64,
        INCX: *const blas_int,
        AP: *mut f64,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_sspr2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_sspr2$NEWLAPACK")]
    pub fn sspr2_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f32,
        X: *const f32,
        INCX: *const blas_int,
        Y: *const f32,
        INCY: *const blas_int,
        AP: *mut f32,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dspr2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dspr2$NEWLAPACK")]
    pub fn dspr2_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f64,
        X: *const f64,
        INCX: *const blas_int,
        Y: *const f64,
        INCY: *const blas_int,
        AP: *mut f64,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ssymv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ssymv$NEWLAPACK")]
    pub fn ssymv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dsymv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dsymv$NEWLAPACK")]
    pub fn dsymv_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ssyr$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ssyr$NEWLAPACK")]
    pub fn ssyr_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f32,
        X: *const f32,
        INCX: *const blas_int,
        A: *mut f32,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dsyr$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dsyr$NEWLAPACK")]
    pub fn dsyr_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f64,
        X: *const f64,
        INCX: *const blas_int,
        A: *mut f64,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ssyr2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ssyr2$NEWLAPACK")]
    pub fn ssyr2_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f32,
        X: *const f32,
        INCX: *const blas_int,
        Y: *const f32,
        INCY: *const blas_int,
        A: *mut f32,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dsyr2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dsyr2$NEWLAPACK")]
    pub fn dsyr2_(
        UPLO: *const c_char,
        N: *const blas_int,
        ALPHA: *const f64,
        X: *const f64,
        INCX: *const blas_int,
        Y: *const f64,
        INCY: *const blas_int,
        A: *mut f64,
        LDA: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_stbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_stbmv$NEWLAPACK")]
    pub fn stbmv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        K: *const blas_int,
        A: *const f32,
        LDA: *const blas_int,
        X: *mut f32,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dtbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dtbmv$NEWLAPACK")]
    pub fn dtbmv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        K: *const blas_int,
        A: *const f64,
        LDA: *const blas_int,
        X: *mut f64,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ctbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ctbmv$NEWLAPACK")]
    pub fn ctbmv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        K: *const blas_int,
        A: *const __LAPACK_float_complex,
        LDA: *const blas_int,
        X: *mut __LAPACK_float_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ztbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ztbmv$NEWLAPACK")]
    pub fn ztbmv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        K: *const blas_int,
        A: *const __LAPACK_double_complex,
        LDA: *const blas_int,
        X: *mut __LAPACK_double_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_stbsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_stbsv$NEWLAPACK")]
    pub fn stbsv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        K: *const blas_int,
        A: *const f32,
        LDA: *const blas_int,
        X: *mut f32,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dtbsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dtbsv$NEWLAPACK")]
    pub fn dtbsv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        K: *const blas_int,
        A: *const f64,
        LDA: *const blas_int,
        X: *mut f64,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ctbsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ctbsv$NEWLAPACK")]
    pub fn ctbsv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        K: *const blas_int,
        A: *const __LAPACK_float_complex,
        LDA: *const blas_int,
        X: *mut __LAPACK_float_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ztbsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ztbsv$NEWLAPACK")]
    pub fn ztbsv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        K: *const blas_int,
        A: *const __LAPACK_double_complex,
        LDA: *const blas_int,
        X: *mut __LAPACK_double_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_stpmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_stpmv$NEWLAPACK")]
    pub fn stpmv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        AP: *const f32,
        X: *mut f32,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dtpmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dtpmv$NEWLAPACK")]
    pub fn dtpmv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        AP: *const f64,
        X: *mut f64,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ctpmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ctpmv$NEWLAPACK")]
    pub fn ctpmv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        AP: *const __LAPACK_float_complex,
        X: *mut __LAPACK_float_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ztpmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ztpmv$NEWLAPACK")]
    pub fn ztpmv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        AP: *const __LAPACK_double_complex,
        X: *mut __LAPACK_double_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_stpsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_stpsv$NEWLAPACK")]
    pub fn stpsv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        AP: *const f32,
        X: *mut f32,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dtpsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dtpsv$NEWLAPACK")]
    pub fn dtpsv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        AP: *const f64,
        X: *mut f64,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ctpsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ctpsv$NEWLAPACK")]
    pub fn ctpsv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        AP: *const __LAPACK_float_complex,
        X: *mut __LAPACK_float_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ztpsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ztpsv$NEWLAPACK")]
    pub fn ztpsv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        AP: *const __LAPACK_double_complex,
        X: *mut __LAPACK_double_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_strmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_strmv$NEWLAPACK")]
    pub fn strmv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        A: *const f32,
        LDA: *const blas_int,
        X: *mut f32,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dtrmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dtrmv$NEWLAPACK")]
    pub fn dtrmv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        A: *const f64,
        LDA: *const blas_int,
        X: *mut f64,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ctrmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ctrmv$NEWLAPACK")]
    pub fn ctrmv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        A: *const __LAPACK_float_complex,
        LDA: *const blas_int,
        X: *mut __LAPACK_float_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ztrmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ztrmv$NEWLAPACK")]
    pub fn ztrmv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        A: *const __LAPACK_double_complex,
        LDA: *const blas_int,
        X: *mut __LAPACK_double_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_strsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_strsv$NEWLAPACK")]
    pub fn strsv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        A: *const f32,
        LDA: *const blas_int,
        X: *mut f32,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dtrsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dtrsv$NEWLAPACK")]
    pub fn dtrsv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        A: *const f64,
        LDA: *const blas_int,
        X: *mut f64,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ctrsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ctrsv$NEWLAPACK")]
    pub fn ctrsv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        A: *const __LAPACK_float_complex,
        LDA: *const blas_int,
        X: *mut __LAPACK_float_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ztrsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ztrsv$NEWLAPACK")]
    pub fn ztrsv_(
        UPLO: *const c_char,
        TRANS: *const c_char,
        DIAG: *const c_char,
        N: *const blas_int,
        A: *const __LAPACK_double_complex,
        LDA: *const blas_int,
        X: *mut __LAPACK_double_complex,
        INCX: *const blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_sgemm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_sgemm$NEWLAPACK")]
    pub fn sgemm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dgemm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dgemm$NEWLAPACK")]
    pub fn dgemm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cgemm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cgemm$NEWLAPACK")]
    pub fn cgemm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zgemm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zgemm$NEWLAPACK")]
    pub fn zgemm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_chemm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_chemm$NEWLAPACK")]
    pub fn chemm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zhemm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zhemm$NEWLAPACK")]
    pub fn zhemm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cherk$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cherk$NEWLAPACK")]
    pub fn cherk_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zherk$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zherk$NEWLAPACK")]
    pub fn zherk_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cher2k$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cher2k$NEWLAPACK")]
    pub fn cher2k_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zher2k$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zher2k$NEWLAPACK")]
    pub fn zher2k_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ssymm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ssymm$NEWLAPACK")]
    pub fn ssymm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dsymm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dsymm$NEWLAPACK")]
    pub fn dsymm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_csymm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_csymm$NEWLAPACK")]
    pub fn csymm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zsymm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zsymm$NEWLAPACK")]
    pub fn zsymm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ssyrk$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ssyrk$NEWLAPACK")]
    pub fn ssyrk_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dsyrk$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dsyrk$NEWLAPACK")]
    pub fn dsyrk_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_csyrk$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_csyrk$NEWLAPACK")]
    pub fn csyrk_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zsyrk$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zsyrk$NEWLAPACK")]
    pub fn zsyrk_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ssyr2k$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ssyr2k$NEWLAPACK")]
    pub fn ssyr2k_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dsyr2k$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dsyr2k$NEWLAPACK")]
    pub fn dsyr2k_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_csyr2k$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_csyr2k$NEWLAPACK")]
    pub fn csyr2k_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_zsyr2k$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_zsyr2k$NEWLAPACK")]
    pub fn zsyr2k_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_strmm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_strmm$NEWLAPACK")]
    pub fn strmm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dtrmm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dtrmm$NEWLAPACK")]
    pub fn dtrmm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ctrmm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ctrmm$NEWLAPACK")]
    pub fn ctrmm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ztrmm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ztrmm$NEWLAPACK")]
    pub fn ztrmm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_strsm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_strsm$NEWLAPACK")]
    pub fn strsm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_dtrsm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_dtrsm$NEWLAPACK")]
    pub fn dtrsm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ctrsm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ctrsm$NEWLAPACK")]
    pub fn ctrsm_(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_ztrsm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_ztrsm$NEWLAPACK")]
    pub fn ztrsm_(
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
    );
}
