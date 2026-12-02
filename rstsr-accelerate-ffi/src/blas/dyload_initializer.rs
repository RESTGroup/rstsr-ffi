//! Library initializer implementation for dynamic-loading.
//!
//! This file is generated automatically.

// the whole symbol table is built on the stack once, by design; clippy renamed this lint both
// ways across nightlies, so allow both spellings and whichever warning the running one raises
#![allow(unknown_lints)]
#![allow(renamed_and_removed_lints)]
#![allow(clippy::large_unopt_stack_frames)]
#![allow(clippy::large_stack_frames)]

use super::*;
use libloading::{Library, Symbol};

unsafe fn get_symbol<'f, F>(libs: &'f [Library], name: &[u8]) -> Option<Symbol<'f, F>> {
    libs.iter().find_map(|lib| lib.get::<F>(name).ok())
}

impl DyLoadLib {
    pub unsafe fn new(libs: Vec<libloading::Library>, libs_path: Vec<String>) -> DyLoadLib {
        let mut result = DyLoadLib {
            __libraries: vec![],      // dummy here, set this field later
            __libraries_path: vec![], // dummy here, set this field later
            #[cfg(feature = "ilp64")]
            xerbla_: get_symbol(&libs, b"xerbla$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            xerbla_: get_symbol(&libs, b"xerbla$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            isamax_: get_symbol(&libs, b"isamax$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            isamax_: get_symbol(&libs, b"isamax$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            idamax_: get_symbol(&libs, b"idamax$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            idamax_: get_symbol(&libs, b"idamax$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            icamax_: get_symbol(&libs, b"icamax$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            icamax_: get_symbol(&libs, b"icamax$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            izamax_: get_symbol(&libs, b"izamax$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            izamax_: get_symbol(&libs, b"izamax$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sasum_: get_symbol(&libs, b"sasum$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sasum_: get_symbol(&libs, b"sasum$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dasum_: get_symbol(&libs, b"dasum$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dasum_: get_symbol(&libs, b"dasum$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            scasum_: get_symbol(&libs, b"scasum$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            scasum_: get_symbol(&libs, b"scasum$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dzasum_: get_symbol(&libs, b"dzasum$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dzasum_: get_symbol(&libs, b"dzasum$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            saxpy_: get_symbol(&libs, b"saxpy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            saxpy_: get_symbol(&libs, b"saxpy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            daxpy_: get_symbol(&libs, b"daxpy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            daxpy_: get_symbol(&libs, b"daxpy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            caxpy_: get_symbol(&libs, b"caxpy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            caxpy_: get_symbol(&libs, b"caxpy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zaxpy_: get_symbol(&libs, b"zaxpy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zaxpy_: get_symbol(&libs, b"zaxpy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            saxpby_: get_symbol(&libs, b"saxpby$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            saxpby_: get_symbol(&libs, b"saxpby$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            daxpby_: get_symbol(&libs, b"daxpby$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            daxpby_: get_symbol(&libs, b"daxpby$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            caxpby_: get_symbol(&libs, b"caxpby$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            caxpby_: get_symbol(&libs, b"caxpby$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zaxpby_: get_symbol(&libs, b"zaxpby$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zaxpby_: get_symbol(&libs, b"zaxpby$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            scopy_: get_symbol(&libs, b"scopy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            scopy_: get_symbol(&libs, b"scopy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dcopy_: get_symbol(&libs, b"dcopy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dcopy_: get_symbol(&libs, b"dcopy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ccopy_: get_symbol(&libs, b"ccopy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ccopy_: get_symbol(&libs, b"ccopy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zcopy_: get_symbol(&libs, b"zcopy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zcopy_: get_symbol(&libs, b"zcopy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sdot_: get_symbol(&libs, b"sdot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sdot_: get_symbol(&libs, b"sdot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ddot_: get_symbol(&libs, b"ddot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ddot_: get_symbol(&libs, b"ddot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cdotu_: get_symbol(&libs, b"cdotu$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cdotu_: get_symbol(&libs, b"cdotu$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zdotu_: get_symbol(&libs, b"zdotu$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zdotu_: get_symbol(&libs, b"zdotu$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cdotc_: get_symbol(&libs, b"cdotc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cdotc_: get_symbol(&libs, b"cdotc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zdotc_: get_symbol(&libs, b"zdotc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zdotc_: get_symbol(&libs, b"zdotc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sdsdot_: get_symbol(&libs, b"sdsdot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sdsdot_: get_symbol(&libs, b"sdsdot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsdot_: get_symbol(&libs, b"dsdot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsdot_: get_symbol(&libs, b"dsdot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            snrm2_: get_symbol(&libs, b"snrm2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            snrm2_: get_symbol(&libs, b"snrm2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dnrm2_: get_symbol(&libs, b"dnrm2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dnrm2_: get_symbol(&libs, b"dnrm2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            scnrm2_: get_symbol(&libs, b"scnrm2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            scnrm2_: get_symbol(&libs, b"scnrm2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dznrm2_: get_symbol(&libs, b"dznrm2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dznrm2_: get_symbol(&libs, b"dznrm2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            srot_: get_symbol(&libs, b"srot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            srot_: get_symbol(&libs, b"srot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            drot_: get_symbol(&libs, b"drot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            drot_: get_symbol(&libs, b"drot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csrot_: get_symbol(&libs, b"csrot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csrot_: get_symbol(&libs, b"csrot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zdrot_: get_symbol(&libs, b"zdrot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zdrot_: get_symbol(&libs, b"zdrot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            srotg_: get_symbol(&libs, b"srotg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            srotg_: get_symbol(&libs, b"srotg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            drotg_: get_symbol(&libs, b"drotg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            drotg_: get_symbol(&libs, b"drotg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            crotg_: get_symbol(&libs, b"crotg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            crotg_: get_symbol(&libs, b"crotg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zrotg_: get_symbol(&libs, b"zrotg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zrotg_: get_symbol(&libs, b"zrotg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            srotm_: get_symbol(&libs, b"srotm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            srotm_: get_symbol(&libs, b"srotm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            drotm_: get_symbol(&libs, b"drotm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            drotm_: get_symbol(&libs, b"drotm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            srotmg_: get_symbol(&libs, b"srotmg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            srotmg_: get_symbol(&libs, b"srotmg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            drotmg_: get_symbol(&libs, b"drotmg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            drotmg_: get_symbol(&libs, b"drotmg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sscal_: get_symbol(&libs, b"sscal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sscal_: get_symbol(&libs, b"sscal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dscal_: get_symbol(&libs, b"dscal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dscal_: get_symbol(&libs, b"dscal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cscal_: get_symbol(&libs, b"cscal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cscal_: get_symbol(&libs, b"cscal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zscal_: get_symbol(&libs, b"zscal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zscal_: get_symbol(&libs, b"zscal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csscal_: get_symbol(&libs, b"csscal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csscal_: get_symbol(&libs, b"csscal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zdscal_: get_symbol(&libs, b"zdscal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zdscal_: get_symbol(&libs, b"zdscal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sswap_: get_symbol(&libs, b"sswap$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sswap_: get_symbol(&libs, b"sswap$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dswap_: get_symbol(&libs, b"dswap$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dswap_: get_symbol(&libs, b"dswap$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cswap_: get_symbol(&libs, b"cswap$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cswap_: get_symbol(&libs, b"cswap$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zswap_: get_symbol(&libs, b"zswap$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zswap_: get_symbol(&libs, b"zswap$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgemv_: get_symbol(&libs, b"sgemv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgemv_: get_symbol(&libs, b"sgemv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgemv_: get_symbol(&libs, b"dgemv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgemv_: get_symbol(&libs, b"dgemv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgemv_: get_symbol(&libs, b"cgemv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgemv_: get_symbol(&libs, b"cgemv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgemv_: get_symbol(&libs, b"zgemv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgemv_: get_symbol(&libs, b"zgemv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgbmv_: get_symbol(&libs, b"sgbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgbmv_: get_symbol(&libs, b"sgbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgbmv_: get_symbol(&libs, b"dgbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgbmv_: get_symbol(&libs, b"dgbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgbmv_: get_symbol(&libs, b"cgbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgbmv_: get_symbol(&libs, b"cgbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgbmv_: get_symbol(&libs, b"zgbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgbmv_: get_symbol(&libs, b"zgbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sger_: get_symbol(&libs, b"sger$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sger_: get_symbol(&libs, b"sger$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dger_: get_symbol(&libs, b"dger$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dger_: get_symbol(&libs, b"dger$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgerc_: get_symbol(&libs, b"cgerc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgerc_: get_symbol(&libs, b"cgerc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgerc_: get_symbol(&libs, b"zgerc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgerc_: get_symbol(&libs, b"zgerc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeru_: get_symbol(&libs, b"cgeru$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeru_: get_symbol(&libs, b"cgeru$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeru_: get_symbol(&libs, b"zgeru$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeru_: get_symbol(&libs, b"zgeru$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chbmv_: get_symbol(&libs, b"chbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chbmv_: get_symbol(&libs, b"chbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhbmv_: get_symbol(&libs, b"zhbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhbmv_: get_symbol(&libs, b"zhbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chemv_: get_symbol(&libs, b"chemv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chemv_: get_symbol(&libs, b"chemv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhemv_: get_symbol(&libs, b"zhemv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhemv_: get_symbol(&libs, b"zhemv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cher_: get_symbol(&libs, b"cher$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cher_: get_symbol(&libs, b"cher$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zher_: get_symbol(&libs, b"zher$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zher_: get_symbol(&libs, b"zher$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cher2_: get_symbol(&libs, b"cher2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cher2_: get_symbol(&libs, b"cher2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zher2_: get_symbol(&libs, b"zher2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zher2_: get_symbol(&libs, b"zher2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpmv_: get_symbol(&libs, b"chpmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpmv_: get_symbol(&libs, b"chpmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpmv_: get_symbol(&libs, b"zhpmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpmv_: get_symbol(&libs, b"zhpmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpr_: get_symbol(&libs, b"chpr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpr_: get_symbol(&libs, b"chpr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpr_: get_symbol(&libs, b"zhpr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpr_: get_symbol(&libs, b"zhpr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpr2_: get_symbol(&libs, b"chpr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpr2_: get_symbol(&libs, b"chpr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpr2_: get_symbol(&libs, b"zhpr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpr2_: get_symbol(&libs, b"zhpr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssbmv_: get_symbol(&libs, b"ssbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssbmv_: get_symbol(&libs, b"ssbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsbmv_: get_symbol(&libs, b"dsbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsbmv_: get_symbol(&libs, b"dsbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspmv_: get_symbol(&libs, b"sspmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspmv_: get_symbol(&libs, b"sspmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspmv_: get_symbol(&libs, b"dspmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspmv_: get_symbol(&libs, b"dspmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspr_: get_symbol(&libs, b"sspr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspr_: get_symbol(&libs, b"sspr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspr_: get_symbol(&libs, b"dspr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspr_: get_symbol(&libs, b"dspr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspr2_: get_symbol(&libs, b"sspr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspr2_: get_symbol(&libs, b"sspr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspr2_: get_symbol(&libs, b"dspr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspr2_: get_symbol(&libs, b"dspr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssymv_: get_symbol(&libs, b"ssymv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssymv_: get_symbol(&libs, b"ssymv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsymv_: get_symbol(&libs, b"dsymv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsymv_: get_symbol(&libs, b"dsymv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyr_: get_symbol(&libs, b"ssyr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyr_: get_symbol(&libs, b"ssyr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyr_: get_symbol(&libs, b"dsyr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyr_: get_symbol(&libs, b"dsyr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyr2_: get_symbol(&libs, b"ssyr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyr2_: get_symbol(&libs, b"ssyr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyr2_: get_symbol(&libs, b"dsyr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyr2_: get_symbol(&libs, b"dsyr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stbmv_: get_symbol(&libs, b"stbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stbmv_: get_symbol(&libs, b"stbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtbmv_: get_symbol(&libs, b"dtbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtbmv_: get_symbol(&libs, b"dtbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctbmv_: get_symbol(&libs, b"ctbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctbmv_: get_symbol(&libs, b"ctbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztbmv_: get_symbol(&libs, b"ztbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztbmv_: get_symbol(&libs, b"ztbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stbsv_: get_symbol(&libs, b"stbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stbsv_: get_symbol(&libs, b"stbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtbsv_: get_symbol(&libs, b"dtbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtbsv_: get_symbol(&libs, b"dtbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctbsv_: get_symbol(&libs, b"ctbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctbsv_: get_symbol(&libs, b"ctbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztbsv_: get_symbol(&libs, b"ztbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztbsv_: get_symbol(&libs, b"ztbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stpmv_: get_symbol(&libs, b"stpmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stpmv_: get_symbol(&libs, b"stpmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtpmv_: get_symbol(&libs, b"dtpmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtpmv_: get_symbol(&libs, b"dtpmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctpmv_: get_symbol(&libs, b"ctpmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctpmv_: get_symbol(&libs, b"ctpmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztpmv_: get_symbol(&libs, b"ztpmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztpmv_: get_symbol(&libs, b"ztpmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stpsv_: get_symbol(&libs, b"stpsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stpsv_: get_symbol(&libs, b"stpsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtpsv_: get_symbol(&libs, b"dtpsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtpsv_: get_symbol(&libs, b"dtpsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctpsv_: get_symbol(&libs, b"ctpsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctpsv_: get_symbol(&libs, b"ctpsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztpsv_: get_symbol(&libs, b"ztpsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztpsv_: get_symbol(&libs, b"ztpsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strmv_: get_symbol(&libs, b"strmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strmv_: get_symbol(&libs, b"strmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrmv_: get_symbol(&libs, b"dtrmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrmv_: get_symbol(&libs, b"dtrmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrmv_: get_symbol(&libs, b"ctrmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrmv_: get_symbol(&libs, b"ctrmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrmv_: get_symbol(&libs, b"ztrmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrmv_: get_symbol(&libs, b"ztrmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strsv_: get_symbol(&libs, b"strsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strsv_: get_symbol(&libs, b"strsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrsv_: get_symbol(&libs, b"dtrsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrsv_: get_symbol(&libs, b"dtrsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrsv_: get_symbol(&libs, b"ctrsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrsv_: get_symbol(&libs, b"ctrsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrsv_: get_symbol(&libs, b"ztrsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrsv_: get_symbol(&libs, b"ztrsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgemm_: get_symbol(&libs, b"sgemm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgemm_: get_symbol(&libs, b"sgemm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgemm_: get_symbol(&libs, b"dgemm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgemm_: get_symbol(&libs, b"dgemm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgemm_: get_symbol(&libs, b"cgemm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgemm_: get_symbol(&libs, b"cgemm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgemm_: get_symbol(&libs, b"zgemm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgemm_: get_symbol(&libs, b"zgemm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chemm_: get_symbol(&libs, b"chemm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chemm_: get_symbol(&libs, b"chemm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhemm_: get_symbol(&libs, b"zhemm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhemm_: get_symbol(&libs, b"zhemm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cherk_: get_symbol(&libs, b"cherk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cherk_: get_symbol(&libs, b"cherk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zherk_: get_symbol(&libs, b"zherk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zherk_: get_symbol(&libs, b"zherk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cher2k_: get_symbol(&libs, b"cher2k$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cher2k_: get_symbol(&libs, b"cher2k$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zher2k_: get_symbol(&libs, b"zher2k$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zher2k_: get_symbol(&libs, b"zher2k$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssymm_: get_symbol(&libs, b"ssymm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssymm_: get_symbol(&libs, b"ssymm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsymm_: get_symbol(&libs, b"dsymm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsymm_: get_symbol(&libs, b"dsymm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csymm_: get_symbol(&libs, b"csymm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csymm_: get_symbol(&libs, b"csymm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsymm_: get_symbol(&libs, b"zsymm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsymm_: get_symbol(&libs, b"zsymm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyrk_: get_symbol(&libs, b"ssyrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyrk_: get_symbol(&libs, b"ssyrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyrk_: get_symbol(&libs, b"dsyrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyrk_: get_symbol(&libs, b"dsyrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csyrk_: get_symbol(&libs, b"csyrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csyrk_: get_symbol(&libs, b"csyrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsyrk_: get_symbol(&libs, b"zsyrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsyrk_: get_symbol(&libs, b"zsyrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyr2k_: get_symbol(&libs, b"ssyr2k$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyr2k_: get_symbol(&libs, b"ssyr2k$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyr2k_: get_symbol(&libs, b"dsyr2k$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyr2k_: get_symbol(&libs, b"dsyr2k$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csyr2k_: get_symbol(&libs, b"csyr2k$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csyr2k_: get_symbol(&libs, b"csyr2k$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsyr2k_: get_symbol(&libs, b"zsyr2k$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsyr2k_: get_symbol(&libs, b"zsyr2k$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strmm_: get_symbol(&libs, b"strmm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strmm_: get_symbol(&libs, b"strmm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrmm_: get_symbol(&libs, b"dtrmm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrmm_: get_symbol(&libs, b"dtrmm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrmm_: get_symbol(&libs, b"ctrmm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrmm_: get_symbol(&libs, b"ctrmm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrmm_: get_symbol(&libs, b"ztrmm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrmm_: get_symbol(&libs, b"ztrmm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strsm_: get_symbol(&libs, b"strsm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strsm_: get_symbol(&libs, b"strsm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrsm_: get_symbol(&libs, b"dtrsm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrsm_: get_symbol(&libs, b"dtrsm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrsm_: get_symbol(&libs, b"ctrsm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrsm_: get_symbol(&libs, b"ctrsm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrsm_: get_symbol(&libs, b"ztrsm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrsm_: get_symbol(&libs, b"ztrsm$NEWLAPACK\0").map(|sym| *sym),
        };
        result.__libraries = libs;
        result.__libraries_path = libs_path;
        result
    }
}
