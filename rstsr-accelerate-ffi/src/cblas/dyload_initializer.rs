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
            cblas_errprn: get_symbol(&libs, b"cblas_errprn$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_errprn: get_symbol(&libs, b"cblas_errprn$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_xerbla: get_symbol(&libs, b"cblas_xerbla$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_xerbla: get_symbol(&libs, b"cblas_xerbla$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            appleblas_sgeadd: get_symbol(&libs, b"appleblas_sgeadd$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            appleblas_sgeadd: get_symbol(&libs, b"appleblas_sgeadd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            appleblas_dgeadd: get_symbol(&libs, b"appleblas_dgeadd$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            appleblas_dgeadd: get_symbol(&libs, b"appleblas_dgeadd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            SetBLASParamErrorProc: get_symbol(&libs, b"SetBLASParamErrorProc$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            SetBLASParamErrorProc: get_symbol(&libs, b"SetBLASParamErrorProc$NEWLAPACK\0")
                .map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_isamax: get_symbol(&libs, b"cblas_isamax$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_isamax: get_symbol(&libs, b"cblas_isamax$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_idamax: get_symbol(&libs, b"cblas_idamax$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_idamax: get_symbol(&libs, b"cblas_idamax$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_icamax: get_symbol(&libs, b"cblas_icamax$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_icamax: get_symbol(&libs, b"cblas_icamax$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_izamax: get_symbol(&libs, b"cblas_izamax$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_izamax: get_symbol(&libs, b"cblas_izamax$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_sasum: get_symbol(&libs, b"cblas_sasum$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_sasum: get_symbol(&libs, b"cblas_sasum$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dasum: get_symbol(&libs, b"cblas_dasum$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dasum: get_symbol(&libs, b"cblas_dasum$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_scasum: get_symbol(&libs, b"cblas_scasum$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_scasum: get_symbol(&libs, b"cblas_scasum$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dzasum: get_symbol(&libs, b"cblas_dzasum$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dzasum: get_symbol(&libs, b"cblas_dzasum$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_saxpy: get_symbol(&libs, b"cblas_saxpy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_saxpy: get_symbol(&libs, b"cblas_saxpy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_daxpy: get_symbol(&libs, b"cblas_daxpy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_daxpy: get_symbol(&libs, b"cblas_daxpy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_caxpy: get_symbol(&libs, b"cblas_caxpy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_caxpy: get_symbol(&libs, b"cblas_caxpy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zaxpy: get_symbol(&libs, b"cblas_zaxpy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zaxpy: get_symbol(&libs, b"cblas_zaxpy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            catlas_saxpby: get_symbol(&libs, b"catlas_saxpby$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            catlas_saxpby: get_symbol(&libs, b"catlas_saxpby$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            catlas_daxpby: get_symbol(&libs, b"catlas_daxpby$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            catlas_daxpby: get_symbol(&libs, b"catlas_daxpby$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            catlas_caxpby: get_symbol(&libs, b"catlas_caxpby$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            catlas_caxpby: get_symbol(&libs, b"catlas_caxpby$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            catlas_zaxpby: get_symbol(&libs, b"catlas_zaxpby$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            catlas_zaxpby: get_symbol(&libs, b"catlas_zaxpby$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_scopy: get_symbol(&libs, b"cblas_scopy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_scopy: get_symbol(&libs, b"cblas_scopy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dcopy: get_symbol(&libs, b"cblas_dcopy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dcopy: get_symbol(&libs, b"cblas_dcopy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ccopy: get_symbol(&libs, b"cblas_ccopy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ccopy: get_symbol(&libs, b"cblas_ccopy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zcopy: get_symbol(&libs, b"cblas_zcopy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zcopy: get_symbol(&libs, b"cblas_zcopy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_sdot: get_symbol(&libs, b"cblas_sdot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_sdot: get_symbol(&libs, b"cblas_sdot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ddot: get_symbol(&libs, b"cblas_ddot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ddot: get_symbol(&libs, b"cblas_ddot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cdotu_sub: get_symbol(&libs, b"cblas_cdotu_sub$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cdotu_sub: get_symbol(&libs, b"cblas_cdotu_sub$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zdotu_sub: get_symbol(&libs, b"cblas_zdotu_sub$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zdotu_sub: get_symbol(&libs, b"cblas_zdotu_sub$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cdotc_sub: get_symbol(&libs, b"cblas_cdotc_sub$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cdotc_sub: get_symbol(&libs, b"cblas_cdotc_sub$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zdotc_sub: get_symbol(&libs, b"cblas_zdotc_sub$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zdotc_sub: get_symbol(&libs, b"cblas_zdotc_sub$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_sdsdot: get_symbol(&libs, b"cblas_sdsdot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_sdsdot: get_symbol(&libs, b"cblas_sdsdot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dsdot: get_symbol(&libs, b"cblas_dsdot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dsdot: get_symbol(&libs, b"cblas_dsdot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_snrm2: get_symbol(&libs, b"cblas_snrm2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_snrm2: get_symbol(&libs, b"cblas_snrm2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dnrm2: get_symbol(&libs, b"cblas_dnrm2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dnrm2: get_symbol(&libs, b"cblas_dnrm2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_scnrm2: get_symbol(&libs, b"cblas_scnrm2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_scnrm2: get_symbol(&libs, b"cblas_scnrm2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dznrm2: get_symbol(&libs, b"cblas_dznrm2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dznrm2: get_symbol(&libs, b"cblas_dznrm2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_srot: get_symbol(&libs, b"cblas_srot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_srot: get_symbol(&libs, b"cblas_srot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_drot: get_symbol(&libs, b"cblas_drot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_drot: get_symbol(&libs, b"cblas_drot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_csrot: get_symbol(&libs, b"cblas_csrot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_csrot: get_symbol(&libs, b"cblas_csrot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zdrot: get_symbol(&libs, b"cblas_zdrot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zdrot: get_symbol(&libs, b"cblas_zdrot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_srotg: get_symbol(&libs, b"cblas_srotg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_srotg: get_symbol(&libs, b"cblas_srotg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_drotg: get_symbol(&libs, b"cblas_drotg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_drotg: get_symbol(&libs, b"cblas_drotg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_crotg: get_symbol(&libs, b"cblas_crotg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_crotg: get_symbol(&libs, b"cblas_crotg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zrotg: get_symbol(&libs, b"cblas_zrotg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zrotg: get_symbol(&libs, b"cblas_zrotg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_srotm: get_symbol(&libs, b"cblas_srotm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_srotm: get_symbol(&libs, b"cblas_srotm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_drotm: get_symbol(&libs, b"cblas_drotm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_drotm: get_symbol(&libs, b"cblas_drotm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_srotmg: get_symbol(&libs, b"cblas_srotmg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_srotmg: get_symbol(&libs, b"cblas_srotmg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_drotmg: get_symbol(&libs, b"cblas_drotmg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_drotmg: get_symbol(&libs, b"cblas_drotmg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_sscal: get_symbol(&libs, b"cblas_sscal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_sscal: get_symbol(&libs, b"cblas_sscal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dscal: get_symbol(&libs, b"cblas_dscal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dscal: get_symbol(&libs, b"cblas_dscal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cscal: get_symbol(&libs, b"cblas_cscal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cscal: get_symbol(&libs, b"cblas_cscal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zscal: get_symbol(&libs, b"cblas_zscal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zscal: get_symbol(&libs, b"cblas_zscal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_csscal: get_symbol(&libs, b"cblas_csscal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_csscal: get_symbol(&libs, b"cblas_csscal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zdscal: get_symbol(&libs, b"cblas_zdscal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zdscal: get_symbol(&libs, b"cblas_zdscal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            catlas_sset: get_symbol(&libs, b"catlas_sset$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            catlas_sset: get_symbol(&libs, b"catlas_sset$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            catlas_dset: get_symbol(&libs, b"catlas_dset$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            catlas_dset: get_symbol(&libs, b"catlas_dset$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            catlas_cset: get_symbol(&libs, b"catlas_cset$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            catlas_cset: get_symbol(&libs, b"catlas_cset$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            catlas_zset: get_symbol(&libs, b"catlas_zset$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            catlas_zset: get_symbol(&libs, b"catlas_zset$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_sswap: get_symbol(&libs, b"cblas_sswap$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_sswap: get_symbol(&libs, b"cblas_sswap$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dswap: get_symbol(&libs, b"cblas_dswap$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dswap: get_symbol(&libs, b"cblas_dswap$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cswap: get_symbol(&libs, b"cblas_cswap$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cswap: get_symbol(&libs, b"cblas_cswap$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zswap: get_symbol(&libs, b"cblas_zswap$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zswap: get_symbol(&libs, b"cblas_zswap$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_sgemv: get_symbol(&libs, b"cblas_sgemv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_sgemv: get_symbol(&libs, b"cblas_sgemv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dgemv: get_symbol(&libs, b"cblas_dgemv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dgemv: get_symbol(&libs, b"cblas_dgemv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cgemv: get_symbol(&libs, b"cblas_cgemv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cgemv: get_symbol(&libs, b"cblas_cgemv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zgemv: get_symbol(&libs, b"cblas_zgemv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zgemv: get_symbol(&libs, b"cblas_zgemv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_sgbmv: get_symbol(&libs, b"cblas_sgbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_sgbmv: get_symbol(&libs, b"cblas_sgbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dgbmv: get_symbol(&libs, b"cblas_dgbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dgbmv: get_symbol(&libs, b"cblas_dgbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cgbmv: get_symbol(&libs, b"cblas_cgbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cgbmv: get_symbol(&libs, b"cblas_cgbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zgbmv: get_symbol(&libs, b"cblas_zgbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zgbmv: get_symbol(&libs, b"cblas_zgbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_sger: get_symbol(&libs, b"cblas_sger$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_sger: get_symbol(&libs, b"cblas_sger$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dger: get_symbol(&libs, b"cblas_dger$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dger: get_symbol(&libs, b"cblas_dger$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cgerc: get_symbol(&libs, b"cblas_cgerc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cgerc: get_symbol(&libs, b"cblas_cgerc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zgerc: get_symbol(&libs, b"cblas_zgerc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zgerc: get_symbol(&libs, b"cblas_zgerc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cgeru: get_symbol(&libs, b"cblas_cgeru$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cgeru: get_symbol(&libs, b"cblas_cgeru$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zgeru: get_symbol(&libs, b"cblas_zgeru$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zgeru: get_symbol(&libs, b"cblas_zgeru$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_chbmv: get_symbol(&libs, b"cblas_chbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_chbmv: get_symbol(&libs, b"cblas_chbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zhbmv: get_symbol(&libs, b"cblas_zhbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zhbmv: get_symbol(&libs, b"cblas_zhbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_chemv: get_symbol(&libs, b"cblas_chemv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_chemv: get_symbol(&libs, b"cblas_chemv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zhemv: get_symbol(&libs, b"cblas_zhemv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zhemv: get_symbol(&libs, b"cblas_zhemv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cher: get_symbol(&libs, b"cblas_cher$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cher: get_symbol(&libs, b"cblas_cher$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zher: get_symbol(&libs, b"cblas_zher$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zher: get_symbol(&libs, b"cblas_zher$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cher2: get_symbol(&libs, b"cblas_cher2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cher2: get_symbol(&libs, b"cblas_cher2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zher2: get_symbol(&libs, b"cblas_zher2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zher2: get_symbol(&libs, b"cblas_zher2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_chpmv: get_symbol(&libs, b"cblas_chpmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_chpmv: get_symbol(&libs, b"cblas_chpmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zhpmv: get_symbol(&libs, b"cblas_zhpmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zhpmv: get_symbol(&libs, b"cblas_zhpmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_chpr: get_symbol(&libs, b"cblas_chpr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_chpr: get_symbol(&libs, b"cblas_chpr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zhpr: get_symbol(&libs, b"cblas_zhpr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zhpr: get_symbol(&libs, b"cblas_zhpr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_chpr2: get_symbol(&libs, b"cblas_chpr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_chpr2: get_symbol(&libs, b"cblas_chpr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zhpr2: get_symbol(&libs, b"cblas_zhpr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zhpr2: get_symbol(&libs, b"cblas_zhpr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ssbmv: get_symbol(&libs, b"cblas_ssbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ssbmv: get_symbol(&libs, b"cblas_ssbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dsbmv: get_symbol(&libs, b"cblas_dsbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dsbmv: get_symbol(&libs, b"cblas_dsbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_sspmv: get_symbol(&libs, b"cblas_sspmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_sspmv: get_symbol(&libs, b"cblas_sspmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dspmv: get_symbol(&libs, b"cblas_dspmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dspmv: get_symbol(&libs, b"cblas_dspmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_sspr: get_symbol(&libs, b"cblas_sspr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_sspr: get_symbol(&libs, b"cblas_sspr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dspr: get_symbol(&libs, b"cblas_dspr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dspr: get_symbol(&libs, b"cblas_dspr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_sspr2: get_symbol(&libs, b"cblas_sspr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_sspr2: get_symbol(&libs, b"cblas_sspr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dspr2: get_symbol(&libs, b"cblas_dspr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dspr2: get_symbol(&libs, b"cblas_dspr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ssymv: get_symbol(&libs, b"cblas_ssymv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ssymv: get_symbol(&libs, b"cblas_ssymv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dsymv: get_symbol(&libs, b"cblas_dsymv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dsymv: get_symbol(&libs, b"cblas_dsymv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ssyr: get_symbol(&libs, b"cblas_ssyr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ssyr: get_symbol(&libs, b"cblas_ssyr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dsyr: get_symbol(&libs, b"cblas_dsyr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dsyr: get_symbol(&libs, b"cblas_dsyr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ssyr2: get_symbol(&libs, b"cblas_ssyr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ssyr2: get_symbol(&libs, b"cblas_ssyr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dsyr2: get_symbol(&libs, b"cblas_dsyr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dsyr2: get_symbol(&libs, b"cblas_dsyr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_stbmv: get_symbol(&libs, b"cblas_stbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_stbmv: get_symbol(&libs, b"cblas_stbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dtbmv: get_symbol(&libs, b"cblas_dtbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dtbmv: get_symbol(&libs, b"cblas_dtbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ctbmv: get_symbol(&libs, b"cblas_ctbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ctbmv: get_symbol(&libs, b"cblas_ctbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ztbmv: get_symbol(&libs, b"cblas_ztbmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ztbmv: get_symbol(&libs, b"cblas_ztbmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_stbsv: get_symbol(&libs, b"cblas_stbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_stbsv: get_symbol(&libs, b"cblas_stbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dtbsv: get_symbol(&libs, b"cblas_dtbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dtbsv: get_symbol(&libs, b"cblas_dtbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ctbsv: get_symbol(&libs, b"cblas_ctbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ctbsv: get_symbol(&libs, b"cblas_ctbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ztbsv: get_symbol(&libs, b"cblas_ztbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ztbsv: get_symbol(&libs, b"cblas_ztbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_stpmv: get_symbol(&libs, b"cblas_stpmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_stpmv: get_symbol(&libs, b"cblas_stpmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dtpmv: get_symbol(&libs, b"cblas_dtpmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dtpmv: get_symbol(&libs, b"cblas_dtpmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ctpmv: get_symbol(&libs, b"cblas_ctpmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ctpmv: get_symbol(&libs, b"cblas_ctpmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ztpmv: get_symbol(&libs, b"cblas_ztpmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ztpmv: get_symbol(&libs, b"cblas_ztpmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_stpsv: get_symbol(&libs, b"cblas_stpsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_stpsv: get_symbol(&libs, b"cblas_stpsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dtpsv: get_symbol(&libs, b"cblas_dtpsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dtpsv: get_symbol(&libs, b"cblas_dtpsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ctpsv: get_symbol(&libs, b"cblas_ctpsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ctpsv: get_symbol(&libs, b"cblas_ctpsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ztpsv: get_symbol(&libs, b"cblas_ztpsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ztpsv: get_symbol(&libs, b"cblas_ztpsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_strmv: get_symbol(&libs, b"cblas_strmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_strmv: get_symbol(&libs, b"cblas_strmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dtrmv: get_symbol(&libs, b"cblas_dtrmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dtrmv: get_symbol(&libs, b"cblas_dtrmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ctrmv: get_symbol(&libs, b"cblas_ctrmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ctrmv: get_symbol(&libs, b"cblas_ctrmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ztrmv: get_symbol(&libs, b"cblas_ztrmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ztrmv: get_symbol(&libs, b"cblas_ztrmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_strsv: get_symbol(&libs, b"cblas_strsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_strsv: get_symbol(&libs, b"cblas_strsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dtrsv: get_symbol(&libs, b"cblas_dtrsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dtrsv: get_symbol(&libs, b"cblas_dtrsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ctrsv: get_symbol(&libs, b"cblas_ctrsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ctrsv: get_symbol(&libs, b"cblas_ctrsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ztrsv: get_symbol(&libs, b"cblas_ztrsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ztrsv: get_symbol(&libs, b"cblas_ztrsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_sgemm: get_symbol(&libs, b"cblas_sgemm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_sgemm: get_symbol(&libs, b"cblas_sgemm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dgemm: get_symbol(&libs, b"cblas_dgemm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dgemm: get_symbol(&libs, b"cblas_dgemm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cgemm: get_symbol(&libs, b"cblas_cgemm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cgemm: get_symbol(&libs, b"cblas_cgemm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zgemm: get_symbol(&libs, b"cblas_zgemm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zgemm: get_symbol(&libs, b"cblas_zgemm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_chemm: get_symbol(&libs, b"cblas_chemm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_chemm: get_symbol(&libs, b"cblas_chemm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zhemm: get_symbol(&libs, b"cblas_zhemm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zhemm: get_symbol(&libs, b"cblas_zhemm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cherk: get_symbol(&libs, b"cblas_cherk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cherk: get_symbol(&libs, b"cblas_cherk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zherk: get_symbol(&libs, b"cblas_zherk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zherk: get_symbol(&libs, b"cblas_zherk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_cher2k: get_symbol(&libs, b"cblas_cher2k$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_cher2k: get_symbol(&libs, b"cblas_cher2k$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zher2k: get_symbol(&libs, b"cblas_zher2k$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zher2k: get_symbol(&libs, b"cblas_zher2k$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ssymm: get_symbol(&libs, b"cblas_ssymm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ssymm: get_symbol(&libs, b"cblas_ssymm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dsymm: get_symbol(&libs, b"cblas_dsymm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dsymm: get_symbol(&libs, b"cblas_dsymm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_csymm: get_symbol(&libs, b"cblas_csymm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_csymm: get_symbol(&libs, b"cblas_csymm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zsymm: get_symbol(&libs, b"cblas_zsymm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zsymm: get_symbol(&libs, b"cblas_zsymm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ssyrk: get_symbol(&libs, b"cblas_ssyrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ssyrk: get_symbol(&libs, b"cblas_ssyrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dsyrk: get_symbol(&libs, b"cblas_dsyrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dsyrk: get_symbol(&libs, b"cblas_dsyrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_csyrk: get_symbol(&libs, b"cblas_csyrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_csyrk: get_symbol(&libs, b"cblas_csyrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zsyrk: get_symbol(&libs, b"cblas_zsyrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zsyrk: get_symbol(&libs, b"cblas_zsyrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ssyr2k: get_symbol(&libs, b"cblas_ssyr2k$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ssyr2k: get_symbol(&libs, b"cblas_ssyr2k$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dsyr2k: get_symbol(&libs, b"cblas_dsyr2k$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dsyr2k: get_symbol(&libs, b"cblas_dsyr2k$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_csyr2k: get_symbol(&libs, b"cblas_csyr2k$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_csyr2k: get_symbol(&libs, b"cblas_csyr2k$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_zsyr2k: get_symbol(&libs, b"cblas_zsyr2k$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_zsyr2k: get_symbol(&libs, b"cblas_zsyr2k$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_strmm: get_symbol(&libs, b"cblas_strmm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_strmm: get_symbol(&libs, b"cblas_strmm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dtrmm: get_symbol(&libs, b"cblas_dtrmm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dtrmm: get_symbol(&libs, b"cblas_dtrmm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ctrmm: get_symbol(&libs, b"cblas_ctrmm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ctrmm: get_symbol(&libs, b"cblas_ctrmm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ztrmm: get_symbol(&libs, b"cblas_ztrmm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ztrmm: get_symbol(&libs, b"cblas_ztrmm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_strsm: get_symbol(&libs, b"cblas_strsm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_strsm: get_symbol(&libs, b"cblas_strsm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_dtrsm: get_symbol(&libs, b"cblas_dtrsm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_dtrsm: get_symbol(&libs, b"cblas_dtrsm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ctrsm: get_symbol(&libs, b"cblas_ctrsm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ctrsm: get_symbol(&libs, b"cblas_ctrsm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cblas_ztrsm: get_symbol(&libs, b"cblas_ztrsm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cblas_ztrsm: get_symbol(&libs, b"cblas_ztrsm$NEWLAPACK\0").map(|sym| *sym),
        };
        result.__libraries = libs;
        result.__libraries_path = libs_path;
        result
    }
}
