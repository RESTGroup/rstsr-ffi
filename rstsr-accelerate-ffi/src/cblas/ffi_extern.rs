//! FFI function declarations for non-dynamic-loading.
//!
//! This file is generated automatically.

use super::*;

unsafe extern "C" {
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_errprn$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_errprn$NEWLAPACK")]
    pub fn cblas_errprn(ierr: blas_int, info: blas_int, form: *mut c_char, ...) -> blas_int;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_xerbla$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_xerbla$NEWLAPACK")]
    pub fn cblas_xerbla(p: blas_int, rout: *mut c_char, form: *mut c_char, ...);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_appleblas_sgeadd$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_appleblas_sgeadd$NEWLAPACK")]
    pub fn appleblas_sgeadd(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_appleblas_dgeadd$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_appleblas_dgeadd$NEWLAPACK")]
    pub fn appleblas_dgeadd(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_SetBLASParamErrorProc$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_SetBLASParamErrorProc$NEWLAPACK")]
    pub fn SetBLASParamErrorProc(__ErrorProc: BLASParamErrorProc);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_isamax$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_isamax$NEWLAPACK")]
    pub fn cblas_isamax(N: blas_int, X: *const f32, INCX: blas_int) -> blas_int;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_idamax$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_idamax$NEWLAPACK")]
    pub fn cblas_idamax(N: blas_int, X: *const f64, INCX: blas_int) -> blas_int;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_icamax$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_icamax$NEWLAPACK")]
    pub fn cblas_icamax(N: blas_int, X: *const __LAPACK_float_complex, INCX: blas_int) -> blas_int;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_izamax$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_izamax$NEWLAPACK")]
    pub fn cblas_izamax(N: blas_int, X: *const __LAPACK_double_complex, INCX: blas_int)
        -> blas_int;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_sasum$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_sasum$NEWLAPACK")]
    pub fn cblas_sasum(N: blas_int, X: *const f32, INCX: blas_int) -> f32;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dasum$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dasum$NEWLAPACK")]
    pub fn cblas_dasum(N: blas_int, X: *const f64, INCX: blas_int) -> f64;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_scasum$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_scasum$NEWLAPACK")]
    pub fn cblas_scasum(N: blas_int, X: *const __LAPACK_float_complex, INCX: blas_int) -> f32;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dzasum$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dzasum$NEWLAPACK")]
    pub fn cblas_dzasum(N: blas_int, X: *const __LAPACK_double_complex, INCX: blas_int) -> f64;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_saxpy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_saxpy$NEWLAPACK")]
    pub fn cblas_saxpy(
        N: blas_int,
        ALPHA: f32,
        X: *const f32,
        INCX: blas_int,
        Y: *mut f32,
        INCY: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_daxpy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_daxpy$NEWLAPACK")]
    pub fn cblas_daxpy(
        N: blas_int,
        ALPHA: f64,
        X: *const f64,
        INCX: blas_int,
        Y: *mut f64,
        INCY: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_caxpy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_caxpy$NEWLAPACK")]
    pub fn cblas_caxpy(
        N: blas_int,
        ALPHA: *const __LAPACK_float_complex,
        X: *const __LAPACK_float_complex,
        INCX: blas_int,
        Y: *mut __LAPACK_float_complex,
        INCY: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zaxpy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zaxpy$NEWLAPACK")]
    pub fn cblas_zaxpy(
        N: blas_int,
        ALPHA: *const __LAPACK_double_complex,
        X: *const __LAPACK_double_complex,
        INCX: blas_int,
        Y: *mut __LAPACK_double_complex,
        INCY: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_catlas_saxpby$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_catlas_saxpby$NEWLAPACK")]
    pub fn catlas_saxpby(
        N: blas_int,
        ALPHA: f32,
        X: *const f32,
        INCX: blas_int,
        BETA: f32,
        Y: *mut f32,
        INCY: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_catlas_daxpby$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_catlas_daxpby$NEWLAPACK")]
    pub fn catlas_daxpby(
        N: blas_int,
        ALPHA: f64,
        X: *const f64,
        INCX: blas_int,
        BETA: f64,
        Y: *mut f64,
        INCY: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_catlas_caxpby$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_catlas_caxpby$NEWLAPACK")]
    pub fn catlas_caxpby(
        N: blas_int,
        ALPHA: *const __LAPACK_float_complex,
        X: *const __LAPACK_float_complex,
        INCX: blas_int,
        BETA: *const __LAPACK_float_complex,
        Y: *mut __LAPACK_float_complex,
        INCY: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_catlas_zaxpby$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_catlas_zaxpby$NEWLAPACK")]
    pub fn catlas_zaxpby(
        N: blas_int,
        ALPHA: *const __LAPACK_double_complex,
        X: *const __LAPACK_double_complex,
        INCX: blas_int,
        BETA: *const __LAPACK_double_complex,
        Y: *mut __LAPACK_double_complex,
        INCY: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_scopy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_scopy$NEWLAPACK")]
    pub fn cblas_scopy(N: blas_int, X: *const f32, INCX: blas_int, Y: *mut f32, INCY: blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dcopy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dcopy$NEWLAPACK")]
    pub fn cblas_dcopy(N: blas_int, X: *const f64, INCX: blas_int, Y: *mut f64, INCY: blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ccopy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ccopy$NEWLAPACK")]
    pub fn cblas_ccopy(
        N: blas_int,
        X: *const __LAPACK_float_complex,
        INCX: blas_int,
        Y: *mut __LAPACK_float_complex,
        INCY: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zcopy$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zcopy$NEWLAPACK")]
    pub fn cblas_zcopy(
        N: blas_int,
        X: *const __LAPACK_double_complex,
        INCX: blas_int,
        Y: *mut __LAPACK_double_complex,
        INCY: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_sdot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_sdot$NEWLAPACK")]
    pub fn cblas_sdot(
        N: blas_int,
        X: *const f32,
        INCX: blas_int,
        Y: *const f32,
        INCY: blas_int,
    ) -> f32;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ddot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ddot$NEWLAPACK")]
    pub fn cblas_ddot(
        N: blas_int,
        X: *const f64,
        INCX: blas_int,
        Y: *const f64,
        INCY: blas_int,
    ) -> f64;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cdotu_sub$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cdotu_sub$NEWLAPACK")]
    pub fn cblas_cdotu_sub(
        N: blas_int,
        X: *const __LAPACK_float_complex,
        INCX: blas_int,
        Y: *const __LAPACK_float_complex,
        INCY: blas_int,
        DOTU: *mut __LAPACK_float_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zdotu_sub$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zdotu_sub$NEWLAPACK")]
    pub fn cblas_zdotu_sub(
        N: blas_int,
        X: *const __LAPACK_double_complex,
        INCX: blas_int,
        Y: *const __LAPACK_double_complex,
        INCY: blas_int,
        DOTU: *mut __LAPACK_double_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cdotc_sub$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cdotc_sub$NEWLAPACK")]
    pub fn cblas_cdotc_sub(
        N: blas_int,
        X: *const __LAPACK_float_complex,
        INCX: blas_int,
        Y: *const __LAPACK_float_complex,
        INCY: blas_int,
        DOTC: *mut __LAPACK_float_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zdotc_sub$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zdotc_sub$NEWLAPACK")]
    pub fn cblas_zdotc_sub(
        N: blas_int,
        X: *const __LAPACK_double_complex,
        INCX: blas_int,
        Y: *const __LAPACK_double_complex,
        INCY: blas_int,
        DOTC: *mut __LAPACK_double_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_sdsdot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_sdsdot$NEWLAPACK")]
    pub fn cblas_sdsdot(
        N: blas_int,
        ALPHA: f32,
        X: *const f32,
        INCX: blas_int,
        Y: *const f32,
        INCY: blas_int,
    ) -> f32;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dsdot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dsdot$NEWLAPACK")]
    pub fn cblas_dsdot(
        N: blas_int,
        X: *const f32,
        INCX: blas_int,
        Y: *const f32,
        INCY: blas_int,
    ) -> f64;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_snrm2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_snrm2$NEWLAPACK")]
    pub fn cblas_snrm2(N: blas_int, X: *const f32, INCX: blas_int) -> f32;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dnrm2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dnrm2$NEWLAPACK")]
    pub fn cblas_dnrm2(N: blas_int, X: *const f64, INCX: blas_int) -> f64;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_scnrm2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_scnrm2$NEWLAPACK")]
    pub fn cblas_scnrm2(N: blas_int, X: *const __LAPACK_float_complex, INCX: blas_int) -> f32;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dznrm2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dznrm2$NEWLAPACK")]
    pub fn cblas_dznrm2(N: blas_int, X: *const __LAPACK_double_complex, INCX: blas_int) -> f64;
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_srot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_srot$NEWLAPACK")]
    pub fn cblas_srot(
        N: blas_int,
        X: *mut f32,
        INCX: blas_int,
        Y: *mut f32,
        INCY: blas_int,
        C: f32,
        S: f32,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_drot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_drot$NEWLAPACK")]
    pub fn cblas_drot(
        N: blas_int,
        X: *mut f64,
        INCX: blas_int,
        Y: *mut f64,
        INCY: blas_int,
        C: f64,
        S: f64,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_csrot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_csrot$NEWLAPACK")]
    pub fn cblas_csrot(
        N: blas_int,
        X: *mut __LAPACK_float_complex,
        INCX: blas_int,
        Y: *mut __LAPACK_float_complex,
        INCY: blas_int,
        C: f32,
        S: f32,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zdrot$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zdrot$NEWLAPACK")]
    pub fn cblas_zdrot(
        N: blas_int,
        X: *mut __LAPACK_double_complex,
        INCX: blas_int,
        Y: *mut __LAPACK_double_complex,
        INCY: blas_int,
        C: f64,
        S: f64,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_srotg$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_srotg$NEWLAPACK")]
    pub fn cblas_srotg(A: *mut f32, B: *mut f32, C: *mut f32, S: *mut f32);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_drotg$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_drotg$NEWLAPACK")]
    pub fn cblas_drotg(A: *mut f64, B: *mut f64, C: *mut f64, S: *mut f64);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_crotg$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_crotg$NEWLAPACK")]
    pub fn cblas_crotg(
        A: *mut __LAPACK_float_complex,
        B: *mut __LAPACK_float_complex,
        C: *mut f32,
        S: *mut __LAPACK_float_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zrotg$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zrotg$NEWLAPACK")]
    pub fn cblas_zrotg(
        A: *mut __LAPACK_double_complex,
        B: *mut __LAPACK_double_complex,
        C: *mut f64,
        S: *mut __LAPACK_double_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_srotm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_srotm$NEWLAPACK")]
    pub fn cblas_srotm(
        N: blas_int,
        X: *mut f32,
        INCX: blas_int,
        Y: *mut f32,
        INCY: blas_int,
        P: *const f32,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_drotm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_drotm$NEWLAPACK")]
    pub fn cblas_drotm(
        N: blas_int,
        X: *mut f64,
        INCX: blas_int,
        Y: *mut f64,
        INCY: blas_int,
        P: *const f64,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_srotmg$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_srotmg$NEWLAPACK")]
    pub fn cblas_srotmg(D1: *mut f32, D2: *mut f32, B1: *mut f32, B2: f32, P: *mut f32);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_drotmg$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_drotmg$NEWLAPACK")]
    pub fn cblas_drotmg(D1: *mut f64, D2: *mut f64, B1: *mut f64, B2: f64, P: *mut f64);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_sscal$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_sscal$NEWLAPACK")]
    pub fn cblas_sscal(N: blas_int, ALPHA: f32, X: *mut f32, INCX: blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dscal$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dscal$NEWLAPACK")]
    pub fn cblas_dscal(N: blas_int, ALPHA: f64, X: *mut f64, INCX: blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cscal$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cscal$NEWLAPACK")]
    pub fn cblas_cscal(
        N: blas_int,
        ALPHA: *const __LAPACK_float_complex,
        X: *mut __LAPACK_float_complex,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zscal$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zscal$NEWLAPACK")]
    pub fn cblas_zscal(
        N: blas_int,
        ALPHA: *const __LAPACK_double_complex,
        X: *mut __LAPACK_double_complex,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_csscal$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_csscal$NEWLAPACK")]
    pub fn cblas_csscal(N: blas_int, ALPHA: f32, X: *mut __LAPACK_float_complex, INCX: blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zdscal$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zdscal$NEWLAPACK")]
    pub fn cblas_zdscal(N: blas_int, ALPHA: f64, X: *mut __LAPACK_double_complex, INCX: blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_catlas_sset$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_catlas_sset$NEWLAPACK")]
    pub fn catlas_sset(N: blas_int, ALPHA: f32, X: *mut f32, INCX: blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_catlas_dset$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_catlas_dset$NEWLAPACK")]
    pub fn catlas_dset(N: blas_int, ALPHA: f64, X: *mut f64, INCX: blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_catlas_cset$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_catlas_cset$NEWLAPACK")]
    pub fn catlas_cset(
        N: blas_int,
        ALPHA: *const __LAPACK_float_complex,
        X: *mut __LAPACK_float_complex,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_catlas_zset$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_catlas_zset$NEWLAPACK")]
    pub fn catlas_zset(
        N: blas_int,
        ALPHA: *const __LAPACK_double_complex,
        X: *mut __LAPACK_double_complex,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_sswap$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_sswap$NEWLAPACK")]
    pub fn cblas_sswap(N: blas_int, X: *mut f32, INCX: blas_int, Y: *mut f32, INCY: blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dswap$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dswap$NEWLAPACK")]
    pub fn cblas_dswap(N: blas_int, X: *mut f64, INCX: blas_int, Y: *mut f64, INCY: blas_int);
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cswap$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cswap$NEWLAPACK")]
    pub fn cblas_cswap(
        N: blas_int,
        X: *mut __LAPACK_float_complex,
        INCX: blas_int,
        Y: *mut __LAPACK_float_complex,
        INCY: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zswap$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zswap$NEWLAPACK")]
    pub fn cblas_zswap(
        N: blas_int,
        X: *mut __LAPACK_double_complex,
        INCX: blas_int,
        Y: *mut __LAPACK_double_complex,
        INCY: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_sgemv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_sgemv$NEWLAPACK")]
    pub fn cblas_sgemv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dgemv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dgemv$NEWLAPACK")]
    pub fn cblas_dgemv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cgemv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cgemv$NEWLAPACK")]
    pub fn cblas_cgemv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zgemv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zgemv$NEWLAPACK")]
    pub fn cblas_zgemv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_sgbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_sgbmv$NEWLAPACK")]
    pub fn cblas_sgbmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dgbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dgbmv$NEWLAPACK")]
    pub fn cblas_dgbmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cgbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cgbmv$NEWLAPACK")]
    pub fn cblas_cgbmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zgbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zgbmv$NEWLAPACK")]
    pub fn cblas_zgbmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_sger$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_sger$NEWLAPACK")]
    pub fn cblas_sger(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dger$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dger$NEWLAPACK")]
    pub fn cblas_dger(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cgerc$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cgerc$NEWLAPACK")]
    pub fn cblas_cgerc(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zgerc$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zgerc$NEWLAPACK")]
    pub fn cblas_zgerc(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cgeru$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cgeru$NEWLAPACK")]
    pub fn cblas_cgeru(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zgeru$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zgeru$NEWLAPACK")]
    pub fn cblas_zgeru(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_chbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_chbmv$NEWLAPACK")]
    pub fn cblas_chbmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zhbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zhbmv$NEWLAPACK")]
    pub fn cblas_zhbmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_chemv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_chemv$NEWLAPACK")]
    pub fn cblas_chemv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zhemv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zhemv$NEWLAPACK")]
    pub fn cblas_zhemv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cher$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cher$NEWLAPACK")]
    pub fn cblas_cher(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        N: blas_int,
        ALPHA: f32,
        X: *const __LAPACK_float_complex,
        INCX: blas_int,
        A: *mut __LAPACK_float_complex,
        LDA: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zher$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zher$NEWLAPACK")]
    pub fn cblas_zher(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        N: blas_int,
        ALPHA: f64,
        X: *const __LAPACK_double_complex,
        INCX: blas_int,
        A: *mut __LAPACK_double_complex,
        LDA: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cher2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cher2$NEWLAPACK")]
    pub fn cblas_cher2(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zher2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zher2$NEWLAPACK")]
    pub fn cblas_zher2(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_chpmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_chpmv$NEWLAPACK")]
    pub fn cblas_chpmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zhpmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zhpmv$NEWLAPACK")]
    pub fn cblas_zhpmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_chpr$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_chpr$NEWLAPACK")]
    pub fn cblas_chpr(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        N: blas_int,
        ALPHA: f32,
        X: *const __LAPACK_float_complex,
        INCX: blas_int,
        A: *mut __LAPACK_float_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zhpr$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zhpr$NEWLAPACK")]
    pub fn cblas_zhpr(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        N: blas_int,
        ALPHA: f64,
        X: *const __LAPACK_double_complex,
        INCX: blas_int,
        A: *mut __LAPACK_double_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_chpr2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_chpr2$NEWLAPACK")]
    pub fn cblas_chpr2(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        N: blas_int,
        ALPHA: *const __LAPACK_float_complex,
        X: *const __LAPACK_float_complex,
        INCX: blas_int,
        Y: *const __LAPACK_float_complex,
        INCY: blas_int,
        AP: *mut __LAPACK_float_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zhpr2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zhpr2$NEWLAPACK")]
    pub fn cblas_zhpr2(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        N: blas_int,
        ALPHA: *const __LAPACK_double_complex,
        X: *const __LAPACK_double_complex,
        INCX: blas_int,
        Y: *const __LAPACK_double_complex,
        INCY: blas_int,
        AP: *mut __LAPACK_double_complex,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ssbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ssbmv$NEWLAPACK")]
    pub fn cblas_ssbmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dsbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dsbmv$NEWLAPACK")]
    pub fn cblas_dsbmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_sspmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_sspmv$NEWLAPACK")]
    pub fn cblas_sspmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dspmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dspmv$NEWLAPACK")]
    pub fn cblas_dspmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_sspr$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_sspr$NEWLAPACK")]
    pub fn cblas_sspr(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        N: blas_int,
        ALPHA: f32,
        X: *const f32,
        INCX: blas_int,
        AP: *mut f32,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dspr$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dspr$NEWLAPACK")]
    pub fn cblas_dspr(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        N: blas_int,
        ALPHA: f64,
        X: *const f64,
        INCX: blas_int,
        AP: *mut f64,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_sspr2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_sspr2$NEWLAPACK")]
    pub fn cblas_sspr2(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        N: blas_int,
        ALPHA: f32,
        X: *const f32,
        INCX: blas_int,
        Y: *const f32,
        INCY: blas_int,
        A: *mut f32,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dspr2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dspr2$NEWLAPACK")]
    pub fn cblas_dspr2(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        N: blas_int,
        ALPHA: f64,
        X: *const f64,
        INCX: blas_int,
        Y: *const f64,
        INCY: blas_int,
        A: *mut f64,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ssymv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ssymv$NEWLAPACK")]
    pub fn cblas_ssymv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dsymv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dsymv$NEWLAPACK")]
    pub fn cblas_dsymv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ssyr$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ssyr$NEWLAPACK")]
    pub fn cblas_ssyr(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        N: blas_int,
        ALPHA: f32,
        X: *const f32,
        INCX: blas_int,
        A: *mut f32,
        LDA: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dsyr$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dsyr$NEWLAPACK")]
    pub fn cblas_dsyr(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        N: blas_int,
        ALPHA: f64,
        X: *const f64,
        INCX: blas_int,
        A: *mut f64,
        LDA: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ssyr2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ssyr2$NEWLAPACK")]
    pub fn cblas_ssyr2(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dsyr2$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dsyr2$NEWLAPACK")]
    pub fn cblas_dsyr2(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_stbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_stbmv$NEWLAPACK")]
    pub fn cblas_stbmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dtbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dtbmv$NEWLAPACK")]
    pub fn cblas_dtbmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ctbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ctbmv$NEWLAPACK")]
    pub fn cblas_ctbmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ztbmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ztbmv$NEWLAPACK")]
    pub fn cblas_ztbmv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_stbsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_stbsv$NEWLAPACK")]
    pub fn cblas_stbsv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dtbsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dtbsv$NEWLAPACK")]
    pub fn cblas_dtbsv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ctbsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ctbsv$NEWLAPACK")]
    pub fn cblas_ctbsv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ztbsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ztbsv$NEWLAPACK")]
    pub fn cblas_ztbsv(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_stpmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_stpmv$NEWLAPACK")]
    pub fn cblas_stpmv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        AP: *const f32,
        X: *mut f32,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dtpmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dtpmv$NEWLAPACK")]
    pub fn cblas_dtpmv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        AP: *const f64,
        X: *mut f64,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ctpmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ctpmv$NEWLAPACK")]
    pub fn cblas_ctpmv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        AP: *const __LAPACK_float_complex,
        X: *mut __LAPACK_float_complex,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ztpmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ztpmv$NEWLAPACK")]
    pub fn cblas_ztpmv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        AP: *const __LAPACK_double_complex,
        X: *mut __LAPACK_double_complex,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_stpsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_stpsv$NEWLAPACK")]
    pub fn cblas_stpsv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        AP: *const f32,
        X: *mut f32,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dtpsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dtpsv$NEWLAPACK")]
    pub fn cblas_dtpsv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        AP: *const f64,
        X: *mut f64,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ctpsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ctpsv$NEWLAPACK")]
    pub fn cblas_ctpsv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        AP: *const __LAPACK_float_complex,
        X: *mut __LAPACK_float_complex,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ztpsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ztpsv$NEWLAPACK")]
    pub fn cblas_ztpsv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        AP: *const __LAPACK_double_complex,
        X: *mut __LAPACK_double_complex,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_strmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_strmv$NEWLAPACK")]
    pub fn cblas_strmv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        A: *const f32,
        LDA: blas_int,
        X: *mut f32,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dtrmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dtrmv$NEWLAPACK")]
    pub fn cblas_dtrmv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        A: *const f64,
        LDA: blas_int,
        X: *mut f64,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ctrmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ctrmv$NEWLAPACK")]
    pub fn cblas_ctrmv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        A: *const __LAPACK_float_complex,
        LDA: blas_int,
        X: *mut __LAPACK_float_complex,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ztrmv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ztrmv$NEWLAPACK")]
    pub fn cblas_ztrmv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        A: *const __LAPACK_double_complex,
        LDA: blas_int,
        X: *mut __LAPACK_double_complex,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_strsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_strsv$NEWLAPACK")]
    pub fn cblas_strsv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        A: *const f32,
        LDA: blas_int,
        X: *mut f32,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dtrsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dtrsv$NEWLAPACK")]
    pub fn cblas_dtrsv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        A: *const f64,
        LDA: blas_int,
        X: *mut f64,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ctrsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ctrsv$NEWLAPACK")]
    pub fn cblas_ctrsv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        A: *const __LAPACK_float_complex,
        LDA: blas_int,
        X: *mut __LAPACK_float_complex,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ztrsv$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ztrsv$NEWLAPACK")]
    pub fn cblas_ztrsv(
        ORDER: CBLAS_ORDER,
        UPLO: CBLAS_UPLO,
        TRANSA: CBLAS_TRANSPOSE,
        DIAG: CBLAS_DIAG,
        N: blas_int,
        A: *const __LAPACK_double_complex,
        LDA: blas_int,
        X: *mut __LAPACK_double_complex,
        INCX: blas_int,
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_sgemm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_sgemm$NEWLAPACK")]
    pub fn cblas_sgemm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dgemm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dgemm$NEWLAPACK")]
    pub fn cblas_dgemm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cgemm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cgemm$NEWLAPACK")]
    pub fn cblas_cgemm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zgemm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zgemm$NEWLAPACK")]
    pub fn cblas_zgemm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_chemm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_chemm$NEWLAPACK")]
    pub fn cblas_chemm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zhemm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zhemm$NEWLAPACK")]
    pub fn cblas_zhemm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cherk$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cherk$NEWLAPACK")]
    pub fn cblas_cherk(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zherk$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zherk$NEWLAPACK")]
    pub fn cblas_zherk(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_cher2k$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_cher2k$NEWLAPACK")]
    pub fn cblas_cher2k(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zher2k$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zher2k$NEWLAPACK")]
    pub fn cblas_zher2k(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ssymm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ssymm$NEWLAPACK")]
    pub fn cblas_ssymm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dsymm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dsymm$NEWLAPACK")]
    pub fn cblas_dsymm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_csymm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_csymm$NEWLAPACK")]
    pub fn cblas_csymm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zsymm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zsymm$NEWLAPACK")]
    pub fn cblas_zsymm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ssyrk$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ssyrk$NEWLAPACK")]
    pub fn cblas_ssyrk(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dsyrk$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dsyrk$NEWLAPACK")]
    pub fn cblas_dsyrk(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_csyrk$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_csyrk$NEWLAPACK")]
    pub fn cblas_csyrk(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zsyrk$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zsyrk$NEWLAPACK")]
    pub fn cblas_zsyrk(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ssyr2k$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ssyr2k$NEWLAPACK")]
    pub fn cblas_ssyr2k(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dsyr2k$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dsyr2k$NEWLAPACK")]
    pub fn cblas_dsyr2k(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_csyr2k$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_csyr2k$NEWLAPACK")]
    pub fn cblas_csyr2k(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_zsyr2k$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_zsyr2k$NEWLAPACK")]
    pub fn cblas_zsyr2k(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_strmm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_strmm$NEWLAPACK")]
    pub fn cblas_strmm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dtrmm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dtrmm$NEWLAPACK")]
    pub fn cblas_dtrmm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ctrmm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ctrmm$NEWLAPACK")]
    pub fn cblas_ctrmm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ztrmm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ztrmm$NEWLAPACK")]
    pub fn cblas_ztrmm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_strsm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_strsm$NEWLAPACK")]
    pub fn cblas_strsm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_dtrsm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_dtrsm$NEWLAPACK")]
    pub fn cblas_dtrsm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ctrsm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ctrsm$NEWLAPACK")]
    pub fn cblas_ctrsm(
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
    );
    #[cfg_attr(feature = "ilp64", link_name = "\u{1}_cblas_ztrsm$NEWLAPACK$ILP64")]
    #[cfg_attr(not(feature = "ilp64"), link_name = "\u{1}_cblas_ztrsm$NEWLAPACK")]
    pub fn cblas_ztrsm(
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
    );
}
