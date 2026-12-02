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
            chla_transtype_: get_symbol(&libs, b"chla_transtype$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chla_transtype_: get_symbol(&libs, b"chla_transtype$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sisnan_: get_symbol(&libs, b"sisnan$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sisnan_: get_symbol(&libs, b"sisnan$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            disnan_: get_symbol(&libs, b"disnan$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            disnan_: get_symbol(&libs, b"disnan$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ilatrans_: get_symbol(&libs, b"ilatrans$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ilatrans_: get_symbol(&libs, b"ilatrans$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ilaprec_: get_symbol(&libs, b"ilaprec$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ilaprec_: get_symbol(&libs, b"ilaprec$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ilauplo_: get_symbol(&libs, b"ilauplo$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ilauplo_: get_symbol(&libs, b"ilauplo$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            iladiag_: get_symbol(&libs, b"iladiag$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            iladiag_: get_symbol(&libs, b"iladiag$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slamch_: get_symbol(&libs, b"slamch$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slamch_: get_symbol(&libs, b"slamch$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlamch_: get_symbol(&libs, b"dlamch$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlamch_: get_symbol(&libs, b"dlamch$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slabad_: get_symbol(&libs, b"slabad$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slabad_: get_symbol(&libs, b"slabad$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            scombssq_: get_symbol(&libs, b"scombssq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            scombssq_: get_symbol(&libs, b"scombssq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dcombssq_: get_symbol(&libs, b"dcombssq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dcombssq_: get_symbol(&libs, b"dcombssq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlabad_: get_symbol(&libs, b"dlabad$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlabad_: get_symbol(&libs, b"dlabad$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaisnan_: get_symbol(&libs, b"slaisnan$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaisnan_: get_symbol(&libs, b"slaisnan$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaisnan_: get_symbol(&libs, b"dlaisnan$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaisnan_: get_symbol(&libs, b"dlaisnan$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slamc3_: get_symbol(&libs, b"slamc3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slamc3_: get_symbol(&libs, b"slamc3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slapy2_: get_symbol(&libs, b"slapy2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slapy2_: get_symbol(&libs, b"slapy2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlamc3_: get_symbol(&libs, b"dlamc3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlamc3_: get_symbol(&libs, b"dlamc3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlapy2_: get_symbol(&libs, b"dlapy2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlapy2_: get_symbol(&libs, b"dlapy2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cladiv_: get_symbol(&libs, b"cladiv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cladiv_: get_symbol(&libs, b"cladiv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zladiv_: get_symbol(&libs, b"zladiv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zladiv_: get_symbol(&libs, b"zladiv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slamc4_: get_symbol(&libs, b"slamc4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slamc4_: get_symbol(&libs, b"slamc4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasq2_: get_symbol(&libs, b"slasq2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasq2_: get_symbol(&libs, b"slasq2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clacgv_: get_symbol(&libs, b"clacgv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clacgv_: get_symbol(&libs, b"clacgv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaruv_: get_symbol(&libs, b"slaruv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaruv_: get_symbol(&libs, b"slaruv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlamc4_: get_symbol(&libs, b"dlamc4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlamc4_: get_symbol(&libs, b"dlamc4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasq2_: get_symbol(&libs, b"dlasq2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasq2_: get_symbol(&libs, b"dlasq2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaruv_: get_symbol(&libs, b"dlaruv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaruv_: get_symbol(&libs, b"dlaruv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ilaver_: get_symbol(&libs, b"ilaver$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ilaver_: get_symbol(&libs, b"ilaver$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlacgv_: get_symbol(&libs, b"zlacgv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlacgv_: get_symbol(&libs, b"zlacgv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            lsamen_: get_symbol(&libs, b"lsamen$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            lsamen_: get_symbol(&libs, b"lsamen$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            icmax1_: get_symbol(&libs, b"icmax1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            icmax1_: get_symbol(&libs, b"icmax1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ieeeck_: get_symbol(&libs, b"ieeeck$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ieeeck_: get_symbol(&libs, b"ieeeck$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            izmax1_: get_symbol(&libs, b"izmax1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            izmax1_: get_symbol(&libs, b"izmax1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            scsum1_: get_symbol(&libs, b"scsum1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            scsum1_: get_symbol(&libs, b"scsum1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slapy3_: get_symbol(&libs, b"slapy3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slapy3_: get_symbol(&libs, b"slapy3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarmm_: get_symbol(&libs, b"slarmm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarmm_: get_symbol(&libs, b"slarmm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlapy3_: get_symbol(&libs, b"dlapy3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlapy3_: get_symbol(&libs, b"dlapy3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarmm_: get_symbol(&libs, b"dlarmm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarmm_: get_symbol(&libs, b"dlarmm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dzsum1_: get_symbol(&libs, b"dzsum1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dzsum1_: get_symbol(&libs, b"dzsum1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slamc1_: get_symbol(&libs, b"slamc1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slamc1_: get_symbol(&libs, b"slamc1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasrt_: get_symbol(&libs, b"slasrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasrt_: get_symbol(&libs, b"slasrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csrscl_: get_symbol(&libs, b"csrscl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csrscl_: get_symbol(&libs, b"csrscl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_wwaddw_: get_symbol(&libs, b"cla_wwaddw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_wwaddw_: get_symbol(&libs, b"cla_wwaddw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarnv_: get_symbol(&libs, b"slarnv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarnv_: get_symbol(&libs, b"slarnv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssterf_: get_symbol(&libs, b"ssterf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssterf_: get_symbol(&libs, b"ssterf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarrr_: get_symbol(&libs, b"slarrr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarrr_: get_symbol(&libs, b"slarrr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpptrf_: get_symbol(&libs, b"cpptrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpptrf_: get_symbol(&libs, b"cpptrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarnv_: get_symbol(&libs, b"clarnv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarnv_: get_symbol(&libs, b"clarnv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpptri_: get_symbol(&libs, b"cpptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpptri_: get_symbol(&libs, b"cpptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spttrf_: get_symbol(&libs, b"spttrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spttrf_: get_symbol(&libs, b"spttrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpttrf_: get_symbol(&libs, b"cpttrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpttrf_: get_symbol(&libs, b"cpttrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlamc1_: get_symbol(&libs, b"dlamc1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlamc1_: get_symbol(&libs, b"dlamc1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasrt_: get_symbol(&libs, b"dlasrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasrt_: get_symbol(&libs, b"dlasrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarnv_: get_symbol(&libs, b"dlarnv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarnv_: get_symbol(&libs, b"dlarnv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsterf_: get_symbol(&libs, b"dsterf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsterf_: get_symbol(&libs, b"dsterf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            drscl_: get_symbol(&libs, b"drscl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            drscl_: get_symbol(&libs, b"drscl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_wwaddw_: get_symbol(&libs, b"dla_wwaddw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_wwaddw_: get_symbol(&libs, b"dla_wwaddw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarrr_: get_symbol(&libs, b"dlarrr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarrr_: get_symbol(&libs, b"dlarrr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpptrf_: get_symbol(&libs, b"dpptrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpptrf_: get_symbol(&libs, b"dpptrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpptri_: get_symbol(&libs, b"dpptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpptri_: get_symbol(&libs, b"dpptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpttrf_: get_symbol(&libs, b"dpttrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpttrf_: get_symbol(&libs, b"dpttrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            srscl_: get_symbol(&libs, b"srscl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            srscl_: get_symbol(&libs, b"srscl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_wwaddw_: get_symbol(&libs, b"sla_wwaddw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_wwaddw_: get_symbol(&libs, b"sla_wwaddw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spptrf_: get_symbol(&libs, b"spptrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spptrf_: get_symbol(&libs, b"spptrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spptri_: get_symbol(&libs, b"spptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spptri_: get_symbol(&libs, b"spptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zdrscl_: get_symbol(&libs, b"zdrscl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zdrscl_: get_symbol(&libs, b"zdrscl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_wwaddw_: get_symbol(&libs, b"zla_wwaddw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_wwaddw_: get_symbol(&libs, b"zla_wwaddw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpptrf_: get_symbol(&libs, b"zpptrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpptrf_: get_symbol(&libs, b"zpptrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarnv_: get_symbol(&libs, b"zlarnv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarnv_: get_symbol(&libs, b"zlarnv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpptri_: get_symbol(&libs, b"zpptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpptri_: get_symbol(&libs, b"zpptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpttrf_: get_symbol(&libs, b"zpttrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpttrf_: get_symbol(&libs, b"zpttrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ilaclc_: get_symbol(&libs, b"ilaclc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ilaclc_: get_symbol(&libs, b"ilaclc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ilaclr_: get_symbol(&libs, b"ilaclr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ilaclr_: get_symbol(&libs, b"ilaclr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            iladlc_: get_symbol(&libs, b"iladlc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            iladlc_: get_symbol(&libs, b"iladlc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            iladlr_: get_symbol(&libs, b"iladlr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            iladlr_: get_symbol(&libs, b"iladlr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ilaslc_: get_symbol(&libs, b"ilaslc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ilaslc_: get_symbol(&libs, b"ilaslc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ilaslr_: get_symbol(&libs, b"ilaslr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ilaslr_: get_symbol(&libs, b"ilaslr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ilazlc_: get_symbol(&libs, b"ilazlc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ilazlc_: get_symbol(&libs, b"ilazlc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ilazlr_: get_symbol(&libs, b"ilazlr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ilazlr_: get_symbol(&libs, b"ilazlr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slanst_: get_symbol(&libs, b"slanst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slanst_: get_symbol(&libs, b"slanst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clanht_: get_symbol(&libs, b"clanht$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clanht_: get_symbol(&libs, b"clanht$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlanst_: get_symbol(&libs, b"dlanst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlanst_: get_symbol(&libs, b"dlanst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlanht_: get_symbol(&libs, b"zlanht$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlanht_: get_symbol(&libs, b"zlanht$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slartgp_: get_symbol(&libs, b"slartgp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slartgp_: get_symbol(&libs, b"slartgp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slartgs_: get_symbol(&libs, b"slartgs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slartgs_: get_symbol(&libs, b"slartgs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slas2_: get_symbol(&libs, b"slas2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slas2_: get_symbol(&libs, b"slas2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slartg_: get_symbol(&libs, b"slartg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slartg_: get_symbol(&libs, b"slartg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasq1_: get_symbol(&libs, b"slasq1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasq1_: get_symbol(&libs, b"slasq1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clartg_: get_symbol(&libs, b"clartg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clartg_: get_symbol(&libs, b"clartg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            classq_: get_symbol(&libs, b"classq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            classq_: get_symbol(&libs, b"classq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clascl2_: get_symbol(&libs, b"clascl2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clascl2_: get_symbol(&libs, b"clascl2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarfg_: get_symbol(&libs, b"clarfg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarfg_: get_symbol(&libs, b"clarfg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slassq_: get_symbol(&libs, b"slassq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slassq_: get_symbol(&libs, b"slassq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarfgp_: get_symbol(&libs, b"clarfgp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarfgp_: get_symbol(&libs, b"clarfgp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slae2_: get_symbol(&libs, b"slae2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slae2_: get_symbol(&libs, b"slae2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpotrf2_: get_symbol(&libs, b"cpotrf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpotrf2_: get_symbol(&libs, b"cpotrf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpotrf_: get_symbol(&libs, b"cpotrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpotrf_: get_symbol(&libs, b"cpotrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chptrf_: get_symbol(&libs, b"chptrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chptrf_: get_symbol(&libs, b"chptrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clacon_: get_symbol(&libs, b"clacon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clacon_: get_symbol(&libs, b"clacon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarfp_: get_symbol(&libs, b"clarfp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarfp_: get_symbol(&libs, b"clarfp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarscl2_: get_symbol(&libs, b"clarscl2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarscl2_: get_symbol(&libs, b"clarscl2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clauu2_: get_symbol(&libs, b"clauu2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clauu2_: get_symbol(&libs, b"clauu2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clauum_: get_symbol(&libs, b"clauum$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clauum_: get_symbol(&libs, b"clauum$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpotf2_: get_symbol(&libs, b"cpotf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpotf2_: get_symbol(&libs, b"cpotf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpftrf_: get_symbol(&libs, b"cpftrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpftrf_: get_symbol(&libs, b"cpftrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpftri_: get_symbol(&libs, b"cpftri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpftri_: get_symbol(&libs, b"cpftri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpotri_: get_symbol(&libs, b"cpotri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpotri_: get_symbol(&libs, b"cpotri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctptri_: get_symbol(&libs, b"ctptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctptri_: get_symbol(&libs, b"ctptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csptrf_: get_symbol(&libs, b"csptrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csptrf_: get_symbol(&libs, b"csptrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlartgp_: get_symbol(&libs, b"dlartgp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlartgp_: get_symbol(&libs, b"dlartgp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlartgs_: get_symbol(&libs, b"dlartgs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlartgs_: get_symbol(&libs, b"dlartgs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlas2_: get_symbol(&libs, b"dlas2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlas2_: get_symbol(&libs, b"dlas2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlassq_: get_symbol(&libs, b"dlassq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlassq_: get_symbol(&libs, b"dlassq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlartg_: get_symbol(&libs, b"dlartg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlartg_: get_symbol(&libs, b"dlartg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasq1_: get_symbol(&libs, b"dlasq1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasq1_: get_symbol(&libs, b"dlasq1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlae2_: get_symbol(&libs, b"dlae2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlae2_: get_symbol(&libs, b"dlae2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlascl2_: get_symbol(&libs, b"dlascl2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlascl2_: get_symbol(&libs, b"dlascl2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarfg_: get_symbol(&libs, b"dlarfg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarfg_: get_symbol(&libs, b"dlarfg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarfgp_: get_symbol(&libs, b"dlarfgp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarfgp_: get_symbol(&libs, b"dlarfgp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarfp_: get_symbol(&libs, b"dlarfp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarfp_: get_symbol(&libs, b"dlarfp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarscl2_: get_symbol(&libs, b"dlarscl2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarscl2_: get_symbol(&libs, b"dlarscl2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlauu2_: get_symbol(&libs, b"dlauu2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlauu2_: get_symbol(&libs, b"dlauu2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlauum_: get_symbol(&libs, b"dlauum$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlauum_: get_symbol(&libs, b"dlauum$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpotf2_: get_symbol(&libs, b"dpotf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpotf2_: get_symbol(&libs, b"dpotf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpotrf2_: get_symbol(&libs, b"dpotrf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpotrf2_: get_symbol(&libs, b"dpotrf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpotrf_: get_symbol(&libs, b"dpotrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpotrf_: get_symbol(&libs, b"dpotrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpftrf_: get_symbol(&libs, b"dpftrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpftrf_: get_symbol(&libs, b"dpftrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpftri_: get_symbol(&libs, b"dpftri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpftri_: get_symbol(&libs, b"dpftri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpotri_: get_symbol(&libs, b"dpotri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpotri_: get_symbol(&libs, b"dpotri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtptri_: get_symbol(&libs, b"dtptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtptri_: get_symbol(&libs, b"dtptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spotrf2_: get_symbol(&libs, b"spotrf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spotrf2_: get_symbol(&libs, b"spotrf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spotrf_: get_symbol(&libs, b"spotrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spotrf_: get_symbol(&libs, b"spotrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsptrf_: get_symbol(&libs, b"dsptrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsptrf_: get_symbol(&libs, b"dsptrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slascl2_: get_symbol(&libs, b"slascl2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slascl2_: get_symbol(&libs, b"slascl2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarfg_: get_symbol(&libs, b"slarfg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarfg_: get_symbol(&libs, b"slarfg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarfgp_: get_symbol(&libs, b"slarfgp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarfgp_: get_symbol(&libs, b"slarfgp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarfp_: get_symbol(&libs, b"slarfp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarfp_: get_symbol(&libs, b"slarfp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarscl2_: get_symbol(&libs, b"slarscl2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarscl2_: get_symbol(&libs, b"slarscl2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slauu2_: get_symbol(&libs, b"slauu2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slauu2_: get_symbol(&libs, b"slauu2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slauum_: get_symbol(&libs, b"slauum$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slauum_: get_symbol(&libs, b"slauum$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spotf2_: get_symbol(&libs, b"spotf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spotf2_: get_symbol(&libs, b"spotf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spftrf_: get_symbol(&libs, b"spftrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spftrf_: get_symbol(&libs, b"spftrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spftri_: get_symbol(&libs, b"spftri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spftri_: get_symbol(&libs, b"spftri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spotri_: get_symbol(&libs, b"spotri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spotri_: get_symbol(&libs, b"spotri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stptri_: get_symbol(&libs, b"stptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stptri_: get_symbol(&libs, b"stptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssptrf_: get_symbol(&libs, b"ssptrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssptrf_: get_symbol(&libs, b"ssptrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlassq_: get_symbol(&libs, b"zlassq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlassq_: get_symbol(&libs, b"zlassq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpotrf2_: get_symbol(&libs, b"zpotrf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpotrf2_: get_symbol(&libs, b"zpotrf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpotrf_: get_symbol(&libs, b"zpotrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpotrf_: get_symbol(&libs, b"zpotrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlartg_: get_symbol(&libs, b"zlartg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlartg_: get_symbol(&libs, b"zlartg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlascl2_: get_symbol(&libs, b"zlascl2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlascl2_: get_symbol(&libs, b"zlascl2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarfg_: get_symbol(&libs, b"zlarfg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarfg_: get_symbol(&libs, b"zlarfg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarfgp_: get_symbol(&libs, b"zlarfgp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarfgp_: get_symbol(&libs, b"zlarfgp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhptrf_: get_symbol(&libs, b"zhptrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhptrf_: get_symbol(&libs, b"zhptrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlacon_: get_symbol(&libs, b"zlacon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlacon_: get_symbol(&libs, b"zlacon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarfp_: get_symbol(&libs, b"zlarfp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarfp_: get_symbol(&libs, b"zlarfp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarscl2_: get_symbol(&libs, b"zlarscl2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarscl2_: get_symbol(&libs, b"zlarscl2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlauu2_: get_symbol(&libs, b"zlauu2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlauu2_: get_symbol(&libs, b"zlauu2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlauum_: get_symbol(&libs, b"zlauum$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlauum_: get_symbol(&libs, b"zlauum$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpotf2_: get_symbol(&libs, b"zpotf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpotf2_: get_symbol(&libs, b"zpotf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpftrf_: get_symbol(&libs, b"zpftrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpftrf_: get_symbol(&libs, b"zpftrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpftri_: get_symbol(&libs, b"zpftri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpftri_: get_symbol(&libs, b"zpftri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpotri_: get_symbol(&libs, b"zpotri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpotri_: get_symbol(&libs, b"zpotri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztptri_: get_symbol(&libs, b"ztptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztptri_: get_symbol(&libs, b"ztptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsptrf_: get_symbol(&libs, b"zsptrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsptrf_: get_symbol(&libs, b"zsptrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clanhs_: get_symbol(&libs, b"clanhs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clanhs_: get_symbol(&libs, b"clanhs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clangt_: get_symbol(&libs, b"clangt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clangt_: get_symbol(&libs, b"clangt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clanhp_: get_symbol(&libs, b"clanhp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clanhp_: get_symbol(&libs, b"clanhp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clansp_: get_symbol(&libs, b"clansp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clansp_: get_symbol(&libs, b"clansp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slanhs_: get_symbol(&libs, b"slanhs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slanhs_: get_symbol(&libs, b"slanhs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slangt_: get_symbol(&libs, b"slangt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slangt_: get_symbol(&libs, b"slangt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slansp_: get_symbol(&libs, b"slansp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slansp_: get_symbol(&libs, b"slansp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlanhs_: get_symbol(&libs, b"dlanhs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlanhs_: get_symbol(&libs, b"dlanhs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlangt_: get_symbol(&libs, b"dlangt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlangt_: get_symbol(&libs, b"dlangt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlansp_: get_symbol(&libs, b"dlansp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlansp_: get_symbol(&libs, b"dlansp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlanhs_: get_symbol(&libs, b"zlanhs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlanhs_: get_symbol(&libs, b"zlanhs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlangt_: get_symbol(&libs, b"zlangt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlangt_: get_symbol(&libs, b"zlangt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlanhp_: get_symbol(&libs, b"zlanhp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlanhp_: get_symbol(&libs, b"zlanhp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlansp_: get_symbol(&libs, b"zlansp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlansp_: get_symbol(&libs, b"zlansp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slamc5_: get_symbol(&libs, b"slamc5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slamc5_: get_symbol(&libs, b"slamc5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clacn2_: get_symbol(&libs, b"clacn2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clacn2_: get_symbol(&libs, b"clacn2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sladiv1_: get_symbol(&libs, b"sladiv1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sladiv1_: get_symbol(&libs, b"sladiv1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sladiv_: get_symbol(&libs, b"sladiv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sladiv_: get_symbol(&libs, b"sladiv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_lin_berr_: get_symbol(&libs, b"cla_lin_berr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_lin_berr_: get_symbol(&libs, b"cla_lin_berr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqr1_: get_symbol(&libs, b"claqr1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqr1_: get_symbol(&libs, b"claqr1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clapmr_: get_symbol(&libs, b"clapmr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clapmr_: get_symbol(&libs, b"clapmr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slamrg_: get_symbol(&libs, b"slamrg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slamrg_: get_symbol(&libs, b"slamrg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctzrqf_: get_symbol(&libs, b"ctzrqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctzrqf_: get_symbol(&libs, b"ctzrqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgetrf2_: get_symbol(&libs, b"cgetrf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgetrf2_: get_symbol(&libs, b"cgetrf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgetrf_: get_symbol(&libs, b"cgetrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgetrf_: get_symbol(&libs, b"cgetrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clapmt_: get_symbol(&libs, b"clapmt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clapmt_: get_symbol(&libs, b"clapmt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgetc2_: get_symbol(&libs, b"cgetc2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgetc2_: get_symbol(&libs, b"cgetc2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgetf2_: get_symbol(&libs, b"cgetf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgetf2_: get_symbol(&libs, b"cgetf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrti2_: get_symbol(&libs, b"ctrti2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrti2_: get_symbol(&libs, b"ctrti2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrtri_: get_symbol(&libs, b"ctrtri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrtri_: get_symbol(&libs, b"ctrtri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clapll_: get_symbol(&libs, b"clapll$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clapll_: get_symbol(&libs, b"clapll$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaed5_: get_symbol(&libs, b"slaed5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaed5_: get_symbol(&libs, b"slaed5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpbstf_: get_symbol(&libs, b"cpbstf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpbstf_: get_symbol(&libs, b"cpbstf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetf2_: get_symbol(&libs, b"chetf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetf2_: get_symbol(&libs, b"chetf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetf2_rook_: get_symbol(&libs, b"chetf2_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetf2_rook_: get_symbol(&libs, b"chetf2_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cheswapr_: get_symbol(&libs, b"cheswapr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cheswapr_: get_symbol(&libs, b"cheswapr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpgst_: get_symbol(&libs, b"chpgst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpgst_: get_symbol(&libs, b"chpgst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chptri_: get_symbol(&libs, b"chptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chptri_: get_symbol(&libs, b"chptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claunhr_col_getrfnp2_: get_symbol(&libs, b"claunhr_col_getrfnp2$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claunhr_col_getrfnp2_: get_symbol(&libs, b"claunhr_col_getrfnp2$NEWLAPACK\0")
                .map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claunhr_col_getrfnp_: get_symbol(&libs, b"claunhr_col_getrfnp$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claunhr_col_getrfnp_: get_symbol(&libs, b"claunhr_col_getrfnp$NEWLAPACK\0")
                .map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpbtf2_: get_symbol(&libs, b"cpbtf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpbtf2_: get_symbol(&libs, b"cpbtf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpbtrf_: get_symbol(&libs, b"cpbtrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpbtrf_: get_symbol(&libs, b"cpbtrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctftri_: get_symbol(&libs, b"ctftri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctftri_: get_symbol(&libs, b"ctftri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cspr_: get_symbol(&libs, b"cspr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cspr_: get_symbol(&libs, b"cspr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csptri_: get_symbol(&libs, b"csptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csptri_: get_symbol(&libs, b"csptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytf2_: get_symbol(&libs, b"csytf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytf2_: get_symbol(&libs, b"csytf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytf2_rook_: get_symbol(&libs, b"csytf2_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytf2_rook_: get_symbol(&libs, b"csytf2_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csyswapr_: get_symbol(&libs, b"csyswapr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csyswapr_: get_symbol(&libs, b"csyswapr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctfttp_: get_symbol(&libs, b"ctfttp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctfttp_: get_symbol(&libs, b"ctfttp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctpttf_: get_symbol(&libs, b"ctpttf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctpttf_: get_symbol(&libs, b"ctpttf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctpttr_: get_symbol(&libs, b"ctpttr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctpttr_: get_symbol(&libs, b"ctpttr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrttp_: get_symbol(&libs, b"ctrttp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrttp_: get_symbol(&libs, b"ctrttp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlamc5_: get_symbol(&libs, b"dlamc5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlamc5_: get_symbol(&libs, b"dlamc5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlamrg_: get_symbol(&libs, b"dlamrg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlamrg_: get_symbol(&libs, b"dlamrg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ddisna_: get_symbol(&libs, b"ddisna$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ddisna_: get_symbol(&libs, b"ddisna$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_lin_berr_: get_symbol(&libs, b"dla_lin_berr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_lin_berr_: get_symbol(&libs, b"dla_lin_berr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dladiv1_: get_symbol(&libs, b"dladiv1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dladiv1_: get_symbol(&libs, b"dladiv1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dladiv_: get_symbol(&libs, b"dladiv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dladiv_: get_symbol(&libs, b"dladiv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtzrqf_: get_symbol(&libs, b"dtzrqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtzrqf_: get_symbol(&libs, b"dtzrqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgetrf2_: get_symbol(&libs, b"dgetrf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgetrf2_: get_symbol(&libs, b"dgetrf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgetrf_: get_symbol(&libs, b"dgetrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgetrf_: get_symbol(&libs, b"dgetrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlapmt_: get_symbol(&libs, b"dlapmt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlapmt_: get_symbol(&libs, b"dlapmt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgetc2_: get_symbol(&libs, b"dgetc2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgetc2_: get_symbol(&libs, b"dgetc2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgetf2_: get_symbol(&libs, b"dgetf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgetf2_: get_symbol(&libs, b"dgetf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrti2_: get_symbol(&libs, b"dtrti2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrti2_: get_symbol(&libs, b"dtrti2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrtri_: get_symbol(&libs, b"dtrtri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrtri_: get_symbol(&libs, b"dtrtri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlapll_: get_symbol(&libs, b"dlapll$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlapll_: get_symbol(&libs, b"dlapll$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlacon_: get_symbol(&libs, b"dlacon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlacon_: get_symbol(&libs, b"dlacon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaed5_: get_symbol(&libs, b"dlaed5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaed5_: get_symbol(&libs, b"dlaed5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaorhr_col_getrfnp2_: get_symbol(&libs, b"dlaorhr_col_getrfnp2$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaorhr_col_getrfnp2_: get_symbol(&libs, b"dlaorhr_col_getrfnp2$NEWLAPACK\0")
                .map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaorhr_col_getrfnp_: get_symbol(&libs, b"dlaorhr_col_getrfnp$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaorhr_col_getrfnp_: get_symbol(&libs, b"dlaorhr_col_getrfnp$NEWLAPACK\0")
                .map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlapmr_: get_symbol(&libs, b"dlapmr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlapmr_: get_symbol(&libs, b"dlapmr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpbstf_: get_symbol(&libs, b"dpbstf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpbstf_: get_symbol(&libs, b"dpbstf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpbtf2_: get_symbol(&libs, b"dpbtf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpbtf2_: get_symbol(&libs, b"dpbtf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpbtrf_: get_symbol(&libs, b"dpbtrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpbtrf_: get_symbol(&libs, b"dpbtrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtftri_: get_symbol(&libs, b"dtftri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtftri_: get_symbol(&libs, b"dtftri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dptts2_: get_symbol(&libs, b"dptts2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dptts2_: get_symbol(&libs, b"dptts2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgetrf2_: get_symbol(&libs, b"sgetrf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgetrf2_: get_symbol(&libs, b"sgetrf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgetrf_: get_symbol(&libs, b"sgetrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgetrf_: get_symbol(&libs, b"sgetrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspgst_: get_symbol(&libs, b"dspgst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspgst_: get_symbol(&libs, b"dspgst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsptri_: get_symbol(&libs, b"dsptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsptri_: get_symbol(&libs, b"dsptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytf2_: get_symbol(&libs, b"dsytf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytf2_: get_symbol(&libs, b"dsytf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytf2_rook_: get_symbol(&libs, b"dsytf2_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytf2_rook_: get_symbol(&libs, b"dsytf2_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyswapr_: get_symbol(&libs, b"dsyswapr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyswapr_: get_symbol(&libs, b"dsyswapr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtfttp_: get_symbol(&libs, b"dtfttp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtfttp_: get_symbol(&libs, b"dtfttp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtpttf_: get_symbol(&libs, b"dtpttf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtpttf_: get_symbol(&libs, b"dtpttf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtpttr_: get_symbol(&libs, b"dtpttr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtpttr_: get_symbol(&libs, b"dtpttr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrttp_: get_symbol(&libs, b"dtrttp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrttp_: get_symbol(&libs, b"dtrttp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sdisna_: get_symbol(&libs, b"sdisna$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sdisna_: get_symbol(&libs, b"sdisna$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_lin_berr_: get_symbol(&libs, b"sla_lin_berr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_lin_berr_: get_symbol(&libs, b"sla_lin_berr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stzrqf_: get_symbol(&libs, b"stzrqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stzrqf_: get_symbol(&libs, b"stzrqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slapmt_: get_symbol(&libs, b"slapmt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slapmt_: get_symbol(&libs, b"slapmt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgetc2_: get_symbol(&libs, b"sgetc2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgetc2_: get_symbol(&libs, b"sgetc2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgetf2_: get_symbol(&libs, b"sgetf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgetf2_: get_symbol(&libs, b"sgetf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strti2_: get_symbol(&libs, b"strti2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strti2_: get_symbol(&libs, b"strti2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strtri_: get_symbol(&libs, b"strtri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strtri_: get_symbol(&libs, b"strtri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slapll_: get_symbol(&libs, b"slapll$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slapll_: get_symbol(&libs, b"slapll$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slacon_: get_symbol(&libs, b"slacon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slacon_: get_symbol(&libs, b"slacon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaorhr_col_getrfnp2_: get_symbol(&libs, b"slaorhr_col_getrfnp2$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaorhr_col_getrfnp2_: get_symbol(&libs, b"slaorhr_col_getrfnp2$NEWLAPACK\0")
                .map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaorhr_col_getrfnp_: get_symbol(&libs, b"slaorhr_col_getrfnp$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaorhr_col_getrfnp_: get_symbol(&libs, b"slaorhr_col_getrfnp$NEWLAPACK\0")
                .map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slapmr_: get_symbol(&libs, b"slapmr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slapmr_: get_symbol(&libs, b"slapmr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spbstf_: get_symbol(&libs, b"spbstf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spbstf_: get_symbol(&libs, b"spbstf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spbtf2_: get_symbol(&libs, b"spbtf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spbtf2_: get_symbol(&libs, b"spbtf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spbtrf_: get_symbol(&libs, b"spbtrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spbtrf_: get_symbol(&libs, b"spbtrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stftri_: get_symbol(&libs, b"stftri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stftri_: get_symbol(&libs, b"stftri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sptts2_: get_symbol(&libs, b"sptts2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sptts2_: get_symbol(&libs, b"sptts2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspgst_: get_symbol(&libs, b"sspgst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspgst_: get_symbol(&libs, b"sspgst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssptri_: get_symbol(&libs, b"ssptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssptri_: get_symbol(&libs, b"ssptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytf2_: get_symbol(&libs, b"ssytf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytf2_: get_symbol(&libs, b"ssytf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytf2_rook_: get_symbol(&libs, b"ssytf2_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytf2_rook_: get_symbol(&libs, b"ssytf2_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyswapr_: get_symbol(&libs, b"ssyswapr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyswapr_: get_symbol(&libs, b"ssyswapr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stfttp_: get_symbol(&libs, b"stfttp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stfttp_: get_symbol(&libs, b"stfttp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stpttf_: get_symbol(&libs, b"stpttf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stpttf_: get_symbol(&libs, b"stpttf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stpttr_: get_symbol(&libs, b"stpttr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stpttr_: get_symbol(&libs, b"stpttr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strttp_: get_symbol(&libs, b"strttp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strttp_: get_symbol(&libs, b"strttp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgetrf2_: get_symbol(&libs, b"zgetrf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgetrf2_: get_symbol(&libs, b"zgetrf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgetrf_: get_symbol(&libs, b"zgetrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgetrf_: get_symbol(&libs, b"zgetrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlacn2_: get_symbol(&libs, b"zlacn2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlacn2_: get_symbol(&libs, b"zlacn2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_lin_berr_: get_symbol(&libs, b"zla_lin_berr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_lin_berr_: get_symbol(&libs, b"zla_lin_berr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqr1_: get_symbol(&libs, b"zlaqr1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqr1_: get_symbol(&libs, b"zlaqr1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlapmr_: get_symbol(&libs, b"zlapmr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlapmr_: get_symbol(&libs, b"zlapmr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztzrqf_: get_symbol(&libs, b"ztzrqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztzrqf_: get_symbol(&libs, b"ztzrqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlapmt_: get_symbol(&libs, b"zlapmt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlapmt_: get_symbol(&libs, b"zlapmt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgetc2_: get_symbol(&libs, b"zgetc2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgetc2_: get_symbol(&libs, b"zgetc2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgetf2_: get_symbol(&libs, b"zgetf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgetf2_: get_symbol(&libs, b"zgetf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrti2_: get_symbol(&libs, b"ztrti2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrti2_: get_symbol(&libs, b"ztrti2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrtri_: get_symbol(&libs, b"ztrtri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrtri_: get_symbol(&libs, b"ztrtri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlapll_: get_symbol(&libs, b"zlapll$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlapll_: get_symbol(&libs, b"zlapll$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpbstf_: get_symbol(&libs, b"zpbstf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpbstf_: get_symbol(&libs, b"zpbstf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetf2_: get_symbol(&libs, b"zhetf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetf2_: get_symbol(&libs, b"zhetf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetf2_rook_: get_symbol(&libs, b"zhetf2_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetf2_rook_: get_symbol(&libs, b"zhetf2_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zheswapr_: get_symbol(&libs, b"zheswapr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zheswapr_: get_symbol(&libs, b"zheswapr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpgst_: get_symbol(&libs, b"zhpgst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpgst_: get_symbol(&libs, b"zhpgst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhptri_: get_symbol(&libs, b"zhptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhptri_: get_symbol(&libs, b"zhptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaunhr_col_getrfnp2_: get_symbol(&libs, b"zlaunhr_col_getrfnp2$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaunhr_col_getrfnp2_: get_symbol(&libs, b"zlaunhr_col_getrfnp2$NEWLAPACK\0")
                .map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaunhr_col_getrfnp_: get_symbol(&libs, b"zlaunhr_col_getrfnp$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaunhr_col_getrfnp_: get_symbol(&libs, b"zlaunhr_col_getrfnp$NEWLAPACK\0")
                .map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpbtf2_: get_symbol(&libs, b"zpbtf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpbtf2_: get_symbol(&libs, b"zpbtf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpbtrf_: get_symbol(&libs, b"zpbtrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpbtrf_: get_symbol(&libs, b"zpbtrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztftri_: get_symbol(&libs, b"ztftri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztftri_: get_symbol(&libs, b"ztftri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zspr_: get_symbol(&libs, b"zspr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zspr_: get_symbol(&libs, b"zspr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsptri_: get_symbol(&libs, b"zsptri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsptri_: get_symbol(&libs, b"zsptri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytf2_: get_symbol(&libs, b"zsytf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytf2_: get_symbol(&libs, b"zsytf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytf2_rook_: get_symbol(&libs, b"zsytf2_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytf2_rook_: get_symbol(&libs, b"zsytf2_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsyswapr_: get_symbol(&libs, b"zsyswapr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsyswapr_: get_symbol(&libs, b"zsyswapr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztfttp_: get_symbol(&libs, b"ztfttp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztfttp_: get_symbol(&libs, b"ztfttp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztpttf_: get_symbol(&libs, b"ztpttf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztpttf_: get_symbol(&libs, b"ztpttf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztpttr_: get_symbol(&libs, b"ztpttr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztpttr_: get_symbol(&libs, b"ztpttr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrttp_: get_symbol(&libs, b"ztrttp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrttp_: get_symbol(&libs, b"ztrttp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaneg_: get_symbol(&libs, b"slaneg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaneg_: get_symbol(&libs, b"slaneg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaneg_: get_symbol(&libs, b"dlaneg$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaneg_: get_symbol(&libs, b"dlaneg$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sladiv2_: get_symbol(&libs, b"sladiv2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sladiv2_: get_symbol(&libs, b"sladiv2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clange_: get_symbol(&libs, b"clange$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clange_: get_symbol(&libs, b"clange$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_gerpvgrw_: get_symbol(&libs, b"cla_gerpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_gerpvgrw_: get_symbol(&libs, b"cla_gerpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clanhe_: get_symbol(&libs, b"clanhe$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clanhe_: get_symbol(&libs, b"clanhe$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clansy_: get_symbol(&libs, b"clansy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clansy_: get_symbol(&libs, b"clansy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clanhf_: get_symbol(&libs, b"clanhf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clanhf_: get_symbol(&libs, b"clanhf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clantp_: get_symbol(&libs, b"clantp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clantp_: get_symbol(&libs, b"clantp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slange_: get_symbol(&libs, b"slange$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slange_: get_symbol(&libs, b"slange$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_gerpvgrw_: get_symbol(&libs, b"sla_gerpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_gerpvgrw_: get_symbol(&libs, b"sla_gerpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slansf_: get_symbol(&libs, b"slansf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slansf_: get_symbol(&libs, b"slansf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slansy_: get_symbol(&libs, b"slansy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slansy_: get_symbol(&libs, b"slansy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slantp_: get_symbol(&libs, b"slantp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slantp_: get_symbol(&libs, b"slantp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlange_: get_symbol(&libs, b"dlange$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlange_: get_symbol(&libs, b"dlange$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dladiv2_: get_symbol(&libs, b"dladiv2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dladiv2_: get_symbol(&libs, b"dladiv2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_gerpvgrw_: get_symbol(&libs, b"dla_gerpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_gerpvgrw_: get_symbol(&libs, b"dla_gerpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlansf_: get_symbol(&libs, b"dlansf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlansf_: get_symbol(&libs, b"dlansf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlansy_: get_symbol(&libs, b"dlansy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlansy_: get_symbol(&libs, b"dlansy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlantp_: get_symbol(&libs, b"dlantp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlantp_: get_symbol(&libs, b"dlantp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlange_: get_symbol(&libs, b"zlange$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlange_: get_symbol(&libs, b"zlange$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlanhe_: get_symbol(&libs, b"zlanhe$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlanhe_: get_symbol(&libs, b"zlanhe$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_gerpvgrw_: get_symbol(&libs, b"zla_gerpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_gerpvgrw_: get_symbol(&libs, b"zla_gerpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlansy_: get_symbol(&libs, b"zlansy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlansy_: get_symbol(&libs, b"zlansy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlanhf_: get_symbol(&libs, b"zlanhf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlanhf_: get_symbol(&libs, b"zlanhf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlantp_: get_symbol(&libs, b"zlantp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlantp_: get_symbol(&libs, b"zlantp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clargv_: get_symbol(&libs, b"clargv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clargv_: get_symbol(&libs, b"clargv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claset_: get_symbol(&libs, b"claset$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claset_: get_symbol(&libs, b"claset$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            crot_: get_symbol(&libs, b"crot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            crot_: get_symbol(&libs, b"crot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claswp_: get_symbol(&libs, b"claswp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claswp_: get_symbol(&libs, b"claswp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clacpy_: get_symbol(&libs, b"clacpy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clacpy_: get_symbol(&libs, b"clacpy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeqr2_: get_symbol(&libs, b"cgeqr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeqr2_: get_symbol(&libs, b"cgeqr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgelq2_: get_symbol(&libs, b"cgelq2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgelq2_: get_symbol(&libs, b"cgelq2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgelqt3_: get_symbol(&libs, b"cgelqt3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgelqt3_: get_symbol(&libs, b"cgelqt3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasdt_: get_symbol(&libs, b"slasdt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasdt_: get_symbol(&libs, b"slasdt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasd5_: get_symbol(&libs, b"slasd5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasd5_: get_symbol(&libs, b"slasd5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaset_: get_symbol(&libs, b"slaset$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaset_: get_symbol(&libs, b"slaset$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clatrz_: get_symbol(&libs, b"clatrz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clatrz_: get_symbol(&libs, b"clatrz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeql2_: get_symbol(&libs, b"cgeql2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeql2_: get_symbol(&libs, b"cgeql2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeqrt2_: get_symbol(&libs, b"cgeqrt2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeqrt2_: get_symbol(&libs, b"cgeqrt2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeqrt3_: get_symbol(&libs, b"cgeqrt3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeqrt3_: get_symbol(&libs, b"cgeqrt3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeqr2p_: get_symbol(&libs, b"cgeqr2p$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeqr2p_: get_symbol(&libs, b"cgeqr2p$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgerq2_: get_symbol(&libs, b"cgerq2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgerq2_: get_symbol(&libs, b"cgerq2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgesc2_: get_symbol(&libs, b"cgesc2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgesc2_: get_symbol(&libs, b"cgesc2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clacp2_: get_symbol(&libs, b"clacp2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clacp2_: get_symbol(&libs, b"clacp2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slacpy_: get_symbol(&libs, b"slacpy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slacpy_: get_symbol(&libs, b"slacpy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaev2_: get_symbol(&libs, b"slaev2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaev2_: get_symbol(&libs, b"slaev2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgetri_: get_symbol(&libs, b"cgetri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgetri_: get_symbol(&libs, b"cgetri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgttrf_: get_symbol(&libs, b"cgttrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgttrf_: get_symbol(&libs, b"cgttrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetf2_rk_: get_symbol(&libs, b"chetf2_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetf2_rk_: get_symbol(&libs, b"chetf2_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetri_: get_symbol(&libs, b"chetri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetri_: get_symbol(&libs, b"chetri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetri_rook_: get_symbol(&libs, b"chetri_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetri_rook_: get_symbol(&libs, b"chetri_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chptrd_: get_symbol(&libs, b"chptrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chptrd_: get_symbol(&libs, b"chptrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clacrt_: get_symbol(&libs, b"clacrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clacrt_: get_symbol(&libs, b"clacrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claev2_: get_symbol(&libs, b"claev2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claev2_: get_symbol(&libs, b"claev2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clag2z_: get_symbol(&libs, b"clag2z$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clag2z_: get_symbol(&libs, b"clag2z$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqhp_: get_symbol(&libs, b"claqhp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqhp_: get_symbol(&libs, b"claqhp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqsp_: get_symbol(&libs, b"claqsp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqsp_: get_symbol(&libs, b"claqsp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpoequ_: get_symbol(&libs, b"cpoequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpoequ_: get_symbol(&libs, b"cpoequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpoequb_: get_symbol(&libs, b"cpoequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpoequb_: get_symbol(&libs, b"cpoequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cppequ_: get_symbol(&libs, b"cppequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cppequ_: get_symbol(&libs, b"cppequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpptrs_: get_symbol(&libs, b"cpptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpptrs_: get_symbol(&libs, b"cpptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cppsv_: get_symbol(&libs, b"cppsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cppsv_: get_symbol(&libs, b"cppsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cptcon_: get_symbol(&libs, b"cptcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cptcon_: get_symbol(&libs, b"cptcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cptts2_: get_symbol(&libs, b"cptts2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cptts2_: get_symbol(&libs, b"cptts2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cptsv_: get_symbol(&libs, b"cptsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cptsv_: get_symbol(&libs, b"cptsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csyr_: get_symbol(&libs, b"csyr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csyr_: get_symbol(&libs, b"csyr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytf2_rk_: get_symbol(&libs, b"csytf2_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytf2_rk_: get_symbol(&libs, b"csytf2_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytri_: get_symbol(&libs, b"csytri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytri_: get_symbol(&libs, b"csytri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytri_rook_: get_symbol(&libs, b"csytri_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytri_rook_: get_symbol(&libs, b"csytri_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctfttr_: get_symbol(&libs, b"ctfttr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctfttr_: get_symbol(&libs, b"ctfttr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrttf_: get_symbol(&libs, b"ctrttf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrttf_: get_symbol(&libs, b"ctrttf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlacpy_: get_symbol(&libs, b"dlacpy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlacpy_: get_symbol(&libs, b"dlacpy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaset_: get_symbol(&libs, b"dlaset$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaset_: get_symbol(&libs, b"dlaset$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasd5_: get_symbol(&libs, b"dlasd5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasd5_: get_symbol(&libs, b"dlasd5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasdt_: get_symbol(&libs, b"dlasdt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasdt_: get_symbol(&libs, b"dlasdt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaev2_: get_symbol(&libs, b"dlaev2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaev2_: get_symbol(&libs, b"dlaev2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlargv_: get_symbol(&libs, b"dlargv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlargv_: get_symbol(&libs, b"dlargv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlacn2_: get_symbol(&libs, b"dlacn2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlacn2_: get_symbol(&libs, b"dlacn2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaswp_: get_symbol(&libs, b"dlaswp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaswp_: get_symbol(&libs, b"dlaswp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeqr2_: get_symbol(&libs, b"dgeqr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeqr2_: get_symbol(&libs, b"dgeqr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgelq2_: get_symbol(&libs, b"dgelq2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgelq2_: get_symbol(&libs, b"dgelq2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgelqt3_: get_symbol(&libs, b"dgelqt3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgelqt3_: get_symbol(&libs, b"dgelqt3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlatrz_: get_symbol(&libs, b"dlatrz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlatrz_: get_symbol(&libs, b"dlatrz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeql2_: get_symbol(&libs, b"dgeql2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeql2_: get_symbol(&libs, b"dgeql2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeqrt2_: get_symbol(&libs, b"dgeqrt2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeqrt2_: get_symbol(&libs, b"dgeqrt2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeqrt3_: get_symbol(&libs, b"dgeqrt3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeqrt3_: get_symbol(&libs, b"dgeqrt3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeqr2p_: get_symbol(&libs, b"dgeqr2p$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeqr2p_: get_symbol(&libs, b"dgeqr2p$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgerq2_: get_symbol(&libs, b"dgerq2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgerq2_: get_symbol(&libs, b"dgerq2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgesc2_: get_symbol(&libs, b"dgesc2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgesc2_: get_symbol(&libs, b"dgesc2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgetri_: get_symbol(&libs, b"dgetri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgetri_: get_symbol(&libs, b"dgetri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgttrf_: get_symbol(&libs, b"dgttrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgttrf_: get_symbol(&libs, b"dgttrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlag2s_: get_symbol(&libs, b"dlag2s$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlag2s_: get_symbol(&libs, b"dlag2s$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqsp_: get_symbol(&libs, b"dlaqsp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqsp_: get_symbol(&libs, b"dlaqsp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlat2s_: get_symbol(&libs, b"dlat2s$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlat2s_: get_symbol(&libs, b"dlat2s$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpoequ_: get_symbol(&libs, b"dpoequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpoequ_: get_symbol(&libs, b"dpoequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpoequb_: get_symbol(&libs, b"dpoequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpoequb_: get_symbol(&libs, b"dpoequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dppequ_: get_symbol(&libs, b"dppequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dppequ_: get_symbol(&libs, b"dppequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpptrs_: get_symbol(&libs, b"dpptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpptrs_: get_symbol(&libs, b"dpptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dppsv_: get_symbol(&libs, b"dppsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dppsv_: get_symbol(&libs, b"dppsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dptcon_: get_symbol(&libs, b"dptcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dptcon_: get_symbol(&libs, b"dptcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpttrs_: get_symbol(&libs, b"dpttrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpttrs_: get_symbol(&libs, b"dpttrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dptsv_: get_symbol(&libs, b"dptsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dptsv_: get_symbol(&libs, b"dptsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaswp_: get_symbol(&libs, b"slaswp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaswp_: get_symbol(&libs, b"slaswp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slag2d_: get_symbol(&libs, b"slag2d$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slag2d_: get_symbol(&libs, b"slag2d$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsptrd_: get_symbol(&libs, b"dsptrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsptrd_: get_symbol(&libs, b"dsptrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytf2_rk_: get_symbol(&libs, b"dsytf2_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytf2_rk_: get_symbol(&libs, b"dsytf2_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytri_: get_symbol(&libs, b"dsytri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytri_: get_symbol(&libs, b"dsytri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytri_rook_: get_symbol(&libs, b"dsytri_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytri_rook_: get_symbol(&libs, b"dsytri_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtfttr_: get_symbol(&libs, b"dtfttr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtfttr_: get_symbol(&libs, b"dtfttr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrttf_: get_symbol(&libs, b"dtrttf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrttf_: get_symbol(&libs, b"dtrttf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slargv_: get_symbol(&libs, b"slargv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slargv_: get_symbol(&libs, b"slargv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slacn2_: get_symbol(&libs, b"slacn2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slacn2_: get_symbol(&libs, b"slacn2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeqr2_: get_symbol(&libs, b"sgeqr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeqr2_: get_symbol(&libs, b"sgeqr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgelq2_: get_symbol(&libs, b"sgelq2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgelq2_: get_symbol(&libs, b"sgelq2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgelqt3_: get_symbol(&libs, b"sgelqt3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgelqt3_: get_symbol(&libs, b"sgelqt3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeqrt2_: get_symbol(&libs, b"sgeqrt2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeqrt2_: get_symbol(&libs, b"sgeqrt2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeqrt3_: get_symbol(&libs, b"sgeqrt3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeqrt3_: get_symbol(&libs, b"sgeqrt3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slatrz_: get_symbol(&libs, b"slatrz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slatrz_: get_symbol(&libs, b"slatrz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeql2_: get_symbol(&libs, b"sgeql2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeql2_: get_symbol(&libs, b"sgeql2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeqr2p_: get_symbol(&libs, b"sgeqr2p$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeqr2p_: get_symbol(&libs, b"sgeqr2p$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgerq2_: get_symbol(&libs, b"sgerq2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgerq2_: get_symbol(&libs, b"sgerq2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgesc2_: get_symbol(&libs, b"sgesc2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgesc2_: get_symbol(&libs, b"sgesc2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgetri_: get_symbol(&libs, b"sgetri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgetri_: get_symbol(&libs, b"sgetri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgttrf_: get_symbol(&libs, b"sgttrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgttrf_: get_symbol(&libs, b"sgttrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqsp_: get_symbol(&libs, b"slaqsp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqsp_: get_symbol(&libs, b"slaqsp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spoequ_: get_symbol(&libs, b"spoequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spoequ_: get_symbol(&libs, b"spoequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spoequb_: get_symbol(&libs, b"spoequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spoequb_: get_symbol(&libs, b"spoequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sppequ_: get_symbol(&libs, b"sppequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sppequ_: get_symbol(&libs, b"sppequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spptrs_: get_symbol(&libs, b"spptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spptrs_: get_symbol(&libs, b"spptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sppsv_: get_symbol(&libs, b"sppsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sppsv_: get_symbol(&libs, b"sppsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sptcon_: get_symbol(&libs, b"sptcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sptcon_: get_symbol(&libs, b"sptcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spttrs_: get_symbol(&libs, b"spttrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spttrs_: get_symbol(&libs, b"spttrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sptsv_: get_symbol(&libs, b"sptsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sptsv_: get_symbol(&libs, b"sptsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssptrd_: get_symbol(&libs, b"ssptrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssptrd_: get_symbol(&libs, b"ssptrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytf2_rk_: get_symbol(&libs, b"ssytf2_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytf2_rk_: get_symbol(&libs, b"ssytf2_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytri_: get_symbol(&libs, b"ssytri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytri_: get_symbol(&libs, b"ssytri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytri_rook_: get_symbol(&libs, b"ssytri_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytri_rook_: get_symbol(&libs, b"ssytri_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stfttr_: get_symbol(&libs, b"stfttr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stfttr_: get_symbol(&libs, b"stfttr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strttf_: get_symbol(&libs, b"strttf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strttf_: get_symbol(&libs, b"strttf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaswp_: get_symbol(&libs, b"zlaswp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaswp_: get_symbol(&libs, b"zlaswp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlacpy_: get_symbol(&libs, b"zlacpy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlacpy_: get_symbol(&libs, b"zlacpy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlag2c_: get_symbol(&libs, b"zlag2c$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlag2c_: get_symbol(&libs, b"zlag2c$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlat2c_: get_symbol(&libs, b"zlat2c$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlat2c_: get_symbol(&libs, b"zlat2c$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlargv_: get_symbol(&libs, b"zlargv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlargv_: get_symbol(&libs, b"zlargv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaset_: get_symbol(&libs, b"zlaset$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaset_: get_symbol(&libs, b"zlaset$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zrot_: get_symbol(&libs, b"zrot$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zrot_: get_symbol(&libs, b"zrot$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeqr2_: get_symbol(&libs, b"zgeqr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeqr2_: get_symbol(&libs, b"zgeqr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgelq2_: get_symbol(&libs, b"zgelq2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgelq2_: get_symbol(&libs, b"zgelq2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgelqt3_: get_symbol(&libs, b"zgelqt3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgelqt3_: get_symbol(&libs, b"zgelqt3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlatrz_: get_symbol(&libs, b"zlatrz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlatrz_: get_symbol(&libs, b"zlatrz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeql2_: get_symbol(&libs, b"zgeql2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeql2_: get_symbol(&libs, b"zgeql2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeqrt2_: get_symbol(&libs, b"zgeqrt2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeqrt2_: get_symbol(&libs, b"zgeqrt2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeqrt3_: get_symbol(&libs, b"zgeqrt3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeqrt3_: get_symbol(&libs, b"zgeqrt3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeqr2p_: get_symbol(&libs, b"zgeqr2p$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeqr2p_: get_symbol(&libs, b"zgeqr2p$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgerq2_: get_symbol(&libs, b"zgerq2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgerq2_: get_symbol(&libs, b"zgerq2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgesc2_: get_symbol(&libs, b"zgesc2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgesc2_: get_symbol(&libs, b"zgesc2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlacp2_: get_symbol(&libs, b"zlacp2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlacp2_: get_symbol(&libs, b"zlacp2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgetri_: get_symbol(&libs, b"zgetri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgetri_: get_symbol(&libs, b"zgetri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgttrf_: get_symbol(&libs, b"zgttrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgttrf_: get_symbol(&libs, b"zgttrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetf2_rk_: get_symbol(&libs, b"zhetf2_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetf2_rk_: get_symbol(&libs, b"zhetf2_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetri_: get_symbol(&libs, b"zhetri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetri_: get_symbol(&libs, b"zhetri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetri_rook_: get_symbol(&libs, b"zhetri_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetri_rook_: get_symbol(&libs, b"zhetri_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhptrd_: get_symbol(&libs, b"zhptrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhptrd_: get_symbol(&libs, b"zhptrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlacrt_: get_symbol(&libs, b"zlacrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlacrt_: get_symbol(&libs, b"zlacrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaev2_: get_symbol(&libs, b"zlaev2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaev2_: get_symbol(&libs, b"zlaev2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqhp_: get_symbol(&libs, b"zlaqhp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqhp_: get_symbol(&libs, b"zlaqhp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqsp_: get_symbol(&libs, b"zlaqsp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqsp_: get_symbol(&libs, b"zlaqsp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpoequ_: get_symbol(&libs, b"zpoequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpoequ_: get_symbol(&libs, b"zpoequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpoequb_: get_symbol(&libs, b"zpoequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpoequb_: get_symbol(&libs, b"zpoequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zppequ_: get_symbol(&libs, b"zppequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zppequ_: get_symbol(&libs, b"zppequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpptrs_: get_symbol(&libs, b"zpptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpptrs_: get_symbol(&libs, b"zpptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zppsv_: get_symbol(&libs, b"zppsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zppsv_: get_symbol(&libs, b"zppsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zptcon_: get_symbol(&libs, b"zptcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zptcon_: get_symbol(&libs, b"zptcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zptts2_: get_symbol(&libs, b"zptts2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zptts2_: get_symbol(&libs, b"zptts2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zptsv_: get_symbol(&libs, b"zptsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zptsv_: get_symbol(&libs, b"zptsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsyr_: get_symbol(&libs, b"zsyr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsyr_: get_symbol(&libs, b"zsyr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytf2_rk_: get_symbol(&libs, b"zsytf2_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytf2_rk_: get_symbol(&libs, b"zsytf2_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytri_: get_symbol(&libs, b"zsytri$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytri_: get_symbol(&libs, b"zsytri$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytri_rook_: get_symbol(&libs, b"zsytri_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytri_rook_: get_symbol(&libs, b"zsytri_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztfttr_: get_symbol(&libs, b"ztfttr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztfttr_: get_symbol(&libs, b"ztfttr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrttf_: get_symbol(&libs, b"ztrttf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrttf_: get_symbol(&libs, b"ztrttf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            iparmq_: get_symbol(&libs, b"iparmq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            iparmq_: get_symbol(&libs, b"iparmq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            iparam2stage_: get_symbol(&libs, b"iparam2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            iparam2stage_: get_symbol(&libs, b"iparam2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ilaenv_: get_symbol(&libs, b"ilaenv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ilaenv_: get_symbol(&libs, b"ilaenv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ilaenv2stage_: get_symbol(&libs, b"ilaenv2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ilaenv2stage_: get_symbol(&libs, b"ilaenv2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clangb_: get_symbol(&libs, b"clangb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clangb_: get_symbol(&libs, b"clangb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clanhb_: get_symbol(&libs, b"clanhb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clanhb_: get_symbol(&libs, b"clanhb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_porpvgrw_: get_symbol(&libs, b"cla_porpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_porpvgrw_: get_symbol(&libs, b"cla_porpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clansb_: get_symbol(&libs, b"clansb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clansb_: get_symbol(&libs, b"clansb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slangb_: get_symbol(&libs, b"slangb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slangb_: get_symbol(&libs, b"slangb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_porpvgrw_: get_symbol(&libs, b"sla_porpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_porpvgrw_: get_symbol(&libs, b"sla_porpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slansb_: get_symbol(&libs, b"slansb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slansb_: get_symbol(&libs, b"slansb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlangb_: get_symbol(&libs, b"dlangb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlangb_: get_symbol(&libs, b"dlangb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_porpvgrw_: get_symbol(&libs, b"dla_porpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_porpvgrw_: get_symbol(&libs, b"dla_porpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlansb_: get_symbol(&libs, b"dlansb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlansb_: get_symbol(&libs, b"dlansb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlangb_: get_symbol(&libs, b"zlangb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlangb_: get_symbol(&libs, b"zlangb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlanhb_: get_symbol(&libs, b"zlanhb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlanhb_: get_symbol(&libs, b"zlanhb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_porpvgrw_: get_symbol(&libs, b"zla_porpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_porpvgrw_: get_symbol(&libs, b"zla_porpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlansb_: get_symbol(&libs, b"zlansb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlansb_: get_symbol(&libs, b"zlansb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slamc2_: get_symbol(&libs, b"slamc2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slamc2_: get_symbol(&libs, b"slamc2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clartv_: get_symbol(&libs, b"clartv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clartv_: get_symbol(&libs, b"clartv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgbtf2_: get_symbol(&libs, b"cgbtf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgbtf2_: get_symbol(&libs, b"cgbtf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgbtrf_: get_symbol(&libs, b"cgbtrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgbtrf_: get_symbol(&libs, b"cgbtrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgebal_: get_symbol(&libs, b"cgebal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgebal_: get_symbol(&libs, b"cgebal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgehd2_: get_symbol(&libs, b"cgehd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgehd2_: get_symbol(&libs, b"cgehd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cung2r_: get_symbol(&libs, b"cung2r$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cung2r_: get_symbol(&libs, b"cung2r$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeqrf_: get_symbol(&libs, b"cgeqrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeqrf_: get_symbol(&libs, b"cgeqrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgelqf_: get_symbol(&libs, b"cgelqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgelqf_: get_symbol(&libs, b"cgelqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaed6_: get_symbol(&libs, b"slaed6$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaed6_: get_symbol(&libs, b"slaed6$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cungl2_: get_symbol(&libs, b"cungl2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cungl2_: get_symbol(&libs, b"cungl2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctzrzf_: get_symbol(&libs, b"ctzrzf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctzrzf_: get_symbol(&libs, b"ctzrzf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeqlf_: get_symbol(&libs, b"cgeqlf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeqlf_: get_symbol(&libs, b"cgeqlf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeqrfp_: get_symbol(&libs, b"cgeqrfp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeqrfp_: get_symbol(&libs, b"cgeqrfp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgerqf_: get_symbol(&libs, b"cgerqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgerqf_: get_symbol(&libs, b"cgerqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgesv_: get_symbol(&libs, b"cgesv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgesv_: get_symbol(&libs, b"cgesv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssteqr_: get_symbol(&libs, b"ssteqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssteqr_: get_symbol(&libs, b"ssteqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgtsv_: get_symbol(&libs, b"cgtsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgtsv_: get_symbol(&libs, b"cgtsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarfx_: get_symbol(&libs, b"clarfx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarfx_: get_symbol(&libs, b"clarfx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarfy_: get_symbol(&libs, b"clarfy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarfy_: get_symbol(&libs, b"clarfy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clar2v_: get_symbol(&libs, b"clar2v$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clar2v_: get_symbol(&libs, b"clar2v$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csteqr_: get_symbol(&libs, b"csteqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csteqr_: get_symbol(&libs, b"csteqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaed4_: get_symbol(&libs, b"slaed4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaed4_: get_symbol(&libs, b"slaed4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetd2_: get_symbol(&libs, b"chetd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetd2_: get_symbol(&libs, b"chetd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cung2l_: get_symbol(&libs, b"cung2l$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cung2l_: get_symbol(&libs, b"cung2l$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cungtr_: get_symbol(&libs, b"cungtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cungtr_: get_symbol(&libs, b"cungtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chegs2_: get_symbol(&libs, b"chegs2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chegs2_: get_symbol(&libs, b"chegs2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chegst_: get_symbol(&libs, b"chegst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chegst_: get_symbol(&libs, b"chegst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrf_: get_symbol(&libs, b"chetrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrf_: get_symbol(&libs, b"chetrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csyconv_: get_symbol(&libs, b"csyconv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csyconv_: get_symbol(&libs, b"csyconv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrf_aa_: get_symbol(&libs, b"chetrf_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrf_aa_: get_symbol(&libs, b"chetrf_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrf_rook_: get_symbol(&libs, b"chetrf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrf_rook_: get_symbol(&libs, b"chetrf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqhe_: get_symbol(&libs, b"claqhe$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqhe_: get_symbol(&libs, b"claqhe$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetri2x_: get_symbol(&libs, b"chetri2x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetri2x_: get_symbol(&libs, b"chetri2x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetri2_: get_symbol(&libs, b"chetri2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetri2_: get_symbol(&libs, b"chetri2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chptrs_: get_symbol(&libs, b"chptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chptrs_: get_symbol(&libs, b"chptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpcon_: get_symbol(&libs, b"chpcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpcon_: get_symbol(&libs, b"chpcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cupgtr_: get_symbol(&libs, b"cupgtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cupgtr_: get_symbol(&libs, b"cupgtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpsv_: get_symbol(&libs, b"chpsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpsv_: get_symbol(&libs, b"chpsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpotrs_: get_symbol(&libs, b"cpotrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpotrs_: get_symbol(&libs, b"cpotrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claesy_: get_symbol(&libs, b"claesy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claesy_: get_symbol(&libs, b"claesy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqsy_: get_symbol(&libs, b"claqsy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqsy_: get_symbol(&libs, b"claqsy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpftrs_: get_symbol(&libs, b"cpftrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpftrs_: get_symbol(&libs, b"cpftrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cposv_: get_symbol(&libs, b"cposv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cposv_: get_symbol(&libs, b"cposv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cppcon_: get_symbol(&libs, b"cppcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cppcon_: get_symbol(&libs, b"cppcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpteqr_: get_symbol(&libs, b"cpteqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpteqr_: get_symbol(&libs, b"cpteqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpttrs_: get_symbol(&libs, b"cpttrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpttrs_: get_symbol(&libs, b"cpttrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csptrs_: get_symbol(&libs, b"csptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csptrs_: get_symbol(&libs, b"csptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cspcon_: get_symbol(&libs, b"cspcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cspcon_: get_symbol(&libs, b"cspcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cspsv_: get_symbol(&libs, b"cspsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cspsv_: get_symbol(&libs, b"cspsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csyconvf_: get_symbol(&libs, b"csyconvf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csyconvf_: get_symbol(&libs, b"csyconvf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csyconvf_rook_: get_symbol(&libs, b"csyconvf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csyconvf_rook_: get_symbol(&libs, b"csyconvf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytrf_: get_symbol(&libs, b"csytrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytrf_: get_symbol(&libs, b"csytrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytrf_aa_: get_symbol(&libs, b"csytrf_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytrf_aa_: get_symbol(&libs, b"csytrf_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytrf_rook_: get_symbol(&libs, b"csytrf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytrf_rook_: get_symbol(&libs, b"csytrf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytri2x_: get_symbol(&libs, b"csytri2x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytri2x_: get_symbol(&libs, b"csytri2x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytri2_: get_symbol(&libs, b"csytri2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytri2_: get_symbol(&libs, b"csytri2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cungr2_: get_symbol(&libs, b"cungr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cungr2_: get_symbol(&libs, b"cungr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlamc2_: get_symbol(&libs, b"dlamc2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlamc2_: get_symbol(&libs, b"dlamc2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaed6_: get_symbol(&libs, b"dlaed6$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaed6_: get_symbol(&libs, b"dlaed6$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsteqr_: get_symbol(&libs, b"dsteqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsteqr_: get_symbol(&libs, b"dsteqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlartv_: get_symbol(&libs, b"dlartv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlartv_: get_symbol(&libs, b"dlartv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgbtf2_: get_symbol(&libs, b"dgbtf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgbtf2_: get_symbol(&libs, b"dgbtf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgbtrf_: get_symbol(&libs, b"dgbtrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgbtrf_: get_symbol(&libs, b"dgbtrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgebal_: get_symbol(&libs, b"dgebal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgebal_: get_symbol(&libs, b"dgebal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgehd2_: get_symbol(&libs, b"dgehd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgehd2_: get_symbol(&libs, b"dgehd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarfx_: get_symbol(&libs, b"dlarfx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarfx_: get_symbol(&libs, b"dlarfx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqr1_: get_symbol(&libs, b"dlaqr1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqr1_: get_symbol(&libs, b"dlaqr1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorg2r_: get_symbol(&libs, b"dorg2r$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorg2r_: get_symbol(&libs, b"dorg2r$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeqrf_: get_symbol(&libs, b"dgeqrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeqrf_: get_symbol(&libs, b"dgeqrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgelqf_: get_symbol(&libs, b"dgelqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgelqf_: get_symbol(&libs, b"dgelqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorgl2_: get_symbol(&libs, b"dorgl2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorgl2_: get_symbol(&libs, b"dorgl2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeqpf_: get_symbol(&libs, b"dgeqpf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeqpf_: get_symbol(&libs, b"dgeqpf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtzrzf_: get_symbol(&libs, b"dtzrzf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtzrzf_: get_symbol(&libs, b"dtzrzf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeqlf_: get_symbol(&libs, b"dgeqlf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeqlf_: get_symbol(&libs, b"dgeqlf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeqrfp_: get_symbol(&libs, b"dgeqrfp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeqrfp_: get_symbol(&libs, b"dgeqrfp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgerqf_: get_symbol(&libs, b"dgerqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgerqf_: get_symbol(&libs, b"dgerqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgesv_: get_symbol(&libs, b"dgesv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgesv_: get_symbol(&libs, b"dgesv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorgr2_: get_symbol(&libs, b"dorgr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorgr2_: get_symbol(&libs, b"dorgr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgtsv_: get_symbol(&libs, b"dgtsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgtsv_: get_symbol(&libs, b"dgtsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpotrs_: get_symbol(&libs, b"dpotrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpotrs_: get_symbol(&libs, b"dpotrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaed4_: get_symbol(&libs, b"dlaed4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaed4_: get_symbol(&libs, b"dlaed4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqsy_: get_symbol(&libs, b"dlaqsy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqsy_: get_symbol(&libs, b"dlaqsy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlar2v_: get_symbol(&libs, b"dlar2v$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlar2v_: get_symbol(&libs, b"dlar2v$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarfy_: get_symbol(&libs, b"dlarfy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarfy_: get_symbol(&libs, b"dlarfy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorg2l_: get_symbol(&libs, b"dorg2l$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorg2l_: get_symbol(&libs, b"dorg2l$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dopgtr_: get_symbol(&libs, b"dopgtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dopgtr_: get_symbol(&libs, b"dopgtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorgtr_: get_symbol(&libs, b"dorgtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorgtr_: get_symbol(&libs, b"dorgtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpftrs_: get_symbol(&libs, b"dpftrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpftrs_: get_symbol(&libs, b"dpftrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dposv_: get_symbol(&libs, b"dposv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dposv_: get_symbol(&libs, b"dposv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dppcon_: get_symbol(&libs, b"dppcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dppcon_: get_symbol(&libs, b"dppcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpteqr_: get_symbol(&libs, b"dpteqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpteqr_: get_symbol(&libs, b"dpteqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsptrs_: get_symbol(&libs, b"dsptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsptrs_: get_symbol(&libs, b"dsptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spotrs_: get_symbol(&libs, b"spotrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spotrs_: get_symbol(&libs, b"spotrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspsv_: get_symbol(&libs, b"dspsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspsv_: get_symbol(&libs, b"dspsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dstev_: get_symbol(&libs, b"dstev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dstev_: get_symbol(&libs, b"dstev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyconv_: get_symbol(&libs, b"dsyconv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyconv_: get_symbol(&libs, b"dsyconv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyconvf_: get_symbol(&libs, b"dsyconvf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyconvf_: get_symbol(&libs, b"dsyconvf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyconvf_rook_: get_symbol(&libs, b"dsyconvf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyconvf_rook_: get_symbol(&libs, b"dsyconvf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytd2_: get_symbol(&libs, b"dsytd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytd2_: get_symbol(&libs, b"dsytd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsygs2_: get_symbol(&libs, b"dsygs2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsygs2_: get_symbol(&libs, b"dsygs2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsygst_: get_symbol(&libs, b"dsygst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsygst_: get_symbol(&libs, b"dsygst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrf_: get_symbol(&libs, b"dsytrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrf_: get_symbol(&libs, b"dsytrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrf_aa_: get_symbol(&libs, b"dsytrf_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrf_aa_: get_symbol(&libs, b"dsytrf_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrf_rook_: get_symbol(&libs, b"dsytrf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrf_rook_: get_symbol(&libs, b"dsytrf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytri2x_: get_symbol(&libs, b"dsytri2x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytri2x_: get_symbol(&libs, b"dsytri2x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytri2_: get_symbol(&libs, b"dsytri2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytri2_: get_symbol(&libs, b"dsytri2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slartv_: get_symbol(&libs, b"slartv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slartv_: get_symbol(&libs, b"slartv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgbtf2_: get_symbol(&libs, b"sgbtf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgbtf2_: get_symbol(&libs, b"sgbtf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgbtrf_: get_symbol(&libs, b"sgbtrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgbtrf_: get_symbol(&libs, b"sgbtrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgebal_: get_symbol(&libs, b"sgebal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgebal_: get_symbol(&libs, b"sgebal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgehd2_: get_symbol(&libs, b"sgehd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgehd2_: get_symbol(&libs, b"sgehd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarfx_: get_symbol(&libs, b"slarfx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarfx_: get_symbol(&libs, b"slarfx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqr1_: get_symbol(&libs, b"slaqr1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqr1_: get_symbol(&libs, b"slaqr1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorg2r_: get_symbol(&libs, b"sorg2r$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorg2r_: get_symbol(&libs, b"sorg2r$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeqrf_: get_symbol(&libs, b"sgeqrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeqrf_: get_symbol(&libs, b"sgeqrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgelqf_: get_symbol(&libs, b"sgelqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgelqf_: get_symbol(&libs, b"sgelqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorgl2_: get_symbol(&libs, b"sorgl2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorgl2_: get_symbol(&libs, b"sorgl2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeqpf_: get_symbol(&libs, b"sgeqpf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeqpf_: get_symbol(&libs, b"sgeqpf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stzrzf_: get_symbol(&libs, b"stzrzf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stzrzf_: get_symbol(&libs, b"stzrzf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeqlf_: get_symbol(&libs, b"sgeqlf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeqlf_: get_symbol(&libs, b"sgeqlf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeqrfp_: get_symbol(&libs, b"sgeqrfp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeqrfp_: get_symbol(&libs, b"sgeqrfp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgerqf_: get_symbol(&libs, b"sgerqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgerqf_: get_symbol(&libs, b"sgerqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgesv_: get_symbol(&libs, b"sgesv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgesv_: get_symbol(&libs, b"sgesv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorgr2_: get_symbol(&libs, b"sorgr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorgr2_: get_symbol(&libs, b"sorgr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgtsv_: get_symbol(&libs, b"sgtsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgtsv_: get_symbol(&libs, b"sgtsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqsy_: get_symbol(&libs, b"slaqsy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqsy_: get_symbol(&libs, b"slaqsy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slar2v_: get_symbol(&libs, b"slar2v$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slar2v_: get_symbol(&libs, b"slar2v$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarfy_: get_symbol(&libs, b"slarfy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarfy_: get_symbol(&libs, b"slarfy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorg2l_: get_symbol(&libs, b"sorg2l$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorg2l_: get_symbol(&libs, b"sorg2l$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sopgtr_: get_symbol(&libs, b"sopgtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sopgtr_: get_symbol(&libs, b"sopgtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorgtr_: get_symbol(&libs, b"sorgtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorgtr_: get_symbol(&libs, b"sorgtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spftrs_: get_symbol(&libs, b"spftrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spftrs_: get_symbol(&libs, b"spftrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sposv_: get_symbol(&libs, b"sposv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sposv_: get_symbol(&libs, b"sposv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sppcon_: get_symbol(&libs, b"sppcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sppcon_: get_symbol(&libs, b"sppcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spteqr_: get_symbol(&libs, b"spteqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spteqr_: get_symbol(&libs, b"spteqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssptrs_: get_symbol(&libs, b"ssptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssptrs_: get_symbol(&libs, b"ssptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspsv_: get_symbol(&libs, b"sspsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspsv_: get_symbol(&libs, b"sspsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sstev_: get_symbol(&libs, b"sstev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sstev_: get_symbol(&libs, b"sstev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyconv_: get_symbol(&libs, b"ssyconv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyconv_: get_symbol(&libs, b"ssyconv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyconvf_: get_symbol(&libs, b"ssyconvf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyconvf_: get_symbol(&libs, b"ssyconvf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyconvf_rook_: get_symbol(&libs, b"ssyconvf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyconvf_rook_: get_symbol(&libs, b"ssyconvf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytd2_: get_symbol(&libs, b"ssytd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytd2_: get_symbol(&libs, b"ssytd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssygs2_: get_symbol(&libs, b"ssygs2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssygs2_: get_symbol(&libs, b"ssygs2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssygst_: get_symbol(&libs, b"ssygst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssygst_: get_symbol(&libs, b"ssygst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrf_: get_symbol(&libs, b"ssytrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrf_: get_symbol(&libs, b"ssytrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrf_aa_: get_symbol(&libs, b"ssytrf_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrf_aa_: get_symbol(&libs, b"ssytrf_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrf_rook_: get_symbol(&libs, b"ssytrf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrf_rook_: get_symbol(&libs, b"ssytrf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytri2x_: get_symbol(&libs, b"ssytri2x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytri2x_: get_symbol(&libs, b"ssytri2x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytri2_: get_symbol(&libs, b"ssytri2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytri2_: get_symbol(&libs, b"ssytri2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpotrs_: get_symbol(&libs, b"zpotrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpotrs_: get_symbol(&libs, b"zpotrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlartv_: get_symbol(&libs, b"zlartv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlartv_: get_symbol(&libs, b"zlartv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgbtf2_: get_symbol(&libs, b"zgbtf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgbtf2_: get_symbol(&libs, b"zgbtf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgbtrf_: get_symbol(&libs, b"zgbtrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgbtrf_: get_symbol(&libs, b"zgbtrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgebal_: get_symbol(&libs, b"zgebal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgebal_: get_symbol(&libs, b"zgebal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgehd2_: get_symbol(&libs, b"zgehd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgehd2_: get_symbol(&libs, b"zgehd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zung2r_: get_symbol(&libs, b"zung2r$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zung2r_: get_symbol(&libs, b"zung2r$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeqrf_: get_symbol(&libs, b"zgeqrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeqrf_: get_symbol(&libs, b"zgeqrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgelqf_: get_symbol(&libs, b"zgelqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgelqf_: get_symbol(&libs, b"zgelqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zungl2_: get_symbol(&libs, b"zungl2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zungl2_: get_symbol(&libs, b"zungl2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztzrzf_: get_symbol(&libs, b"ztzrzf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztzrzf_: get_symbol(&libs, b"ztzrzf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeqlf_: get_symbol(&libs, b"zgeqlf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeqlf_: get_symbol(&libs, b"zgeqlf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeqrfp_: get_symbol(&libs, b"zgeqrfp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeqrfp_: get_symbol(&libs, b"zgeqrfp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgerqf_: get_symbol(&libs, b"zgerqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgerqf_: get_symbol(&libs, b"zgerqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgesv_: get_symbol(&libs, b"zgesv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgesv_: get_symbol(&libs, b"zgesv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgtsv_: get_symbol(&libs, b"zgtsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgtsv_: get_symbol(&libs, b"zgtsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarfx_: get_symbol(&libs, b"zlarfx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarfx_: get_symbol(&libs, b"zlarfx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarfy_: get_symbol(&libs, b"zlarfy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarfy_: get_symbol(&libs, b"zlarfy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlar2v_: get_symbol(&libs, b"zlar2v$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlar2v_: get_symbol(&libs, b"zlar2v$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsteqr_: get_symbol(&libs, b"zsteqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsteqr_: get_symbol(&libs, b"zsteqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetd2_: get_symbol(&libs, b"zhetd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetd2_: get_symbol(&libs, b"zhetd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zung2l_: get_symbol(&libs, b"zung2l$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zung2l_: get_symbol(&libs, b"zung2l$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zungtr_: get_symbol(&libs, b"zungtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zungtr_: get_symbol(&libs, b"zungtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhegs2_: get_symbol(&libs, b"zhegs2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhegs2_: get_symbol(&libs, b"zhegs2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhegst_: get_symbol(&libs, b"zhegst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhegst_: get_symbol(&libs, b"zhegst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrf_: get_symbol(&libs, b"zhetrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrf_: get_symbol(&libs, b"zhetrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsyconv_: get_symbol(&libs, b"zsyconv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsyconv_: get_symbol(&libs, b"zsyconv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrf_aa_: get_symbol(&libs, b"zhetrf_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrf_aa_: get_symbol(&libs, b"zhetrf_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrf_rook_: get_symbol(&libs, b"zhetrf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrf_rook_: get_symbol(&libs, b"zhetrf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqhe_: get_symbol(&libs, b"zlaqhe$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqhe_: get_symbol(&libs, b"zlaqhe$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetri2x_: get_symbol(&libs, b"zhetri2x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetri2x_: get_symbol(&libs, b"zhetri2x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetri2_: get_symbol(&libs, b"zhetri2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetri2_: get_symbol(&libs, b"zhetri2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhptrs_: get_symbol(&libs, b"zhptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhptrs_: get_symbol(&libs, b"zhptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpcon_: get_symbol(&libs, b"zhpcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpcon_: get_symbol(&libs, b"zhpcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zupgtr_: get_symbol(&libs, b"zupgtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zupgtr_: get_symbol(&libs, b"zupgtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpsv_: get_symbol(&libs, b"zhpsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpsv_: get_symbol(&libs, b"zhpsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaesy_: get_symbol(&libs, b"zlaesy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaesy_: get_symbol(&libs, b"zlaesy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqsy_: get_symbol(&libs, b"zlaqsy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqsy_: get_symbol(&libs, b"zlaqsy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpftrs_: get_symbol(&libs, b"zpftrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpftrs_: get_symbol(&libs, b"zpftrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zposv_: get_symbol(&libs, b"zposv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zposv_: get_symbol(&libs, b"zposv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zppcon_: get_symbol(&libs, b"zppcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zppcon_: get_symbol(&libs, b"zppcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpteqr_: get_symbol(&libs, b"zpteqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpteqr_: get_symbol(&libs, b"zpteqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpttrs_: get_symbol(&libs, b"zpttrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpttrs_: get_symbol(&libs, b"zpttrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsptrs_: get_symbol(&libs, b"zsptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsptrs_: get_symbol(&libs, b"zsptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zspcon_: get_symbol(&libs, b"zspcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zspcon_: get_symbol(&libs, b"zspcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zspsv_: get_symbol(&libs, b"zspsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zspsv_: get_symbol(&libs, b"zspsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsyconvf_: get_symbol(&libs, b"zsyconvf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsyconvf_: get_symbol(&libs, b"zsyconvf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsyconvf_rook_: get_symbol(&libs, b"zsyconvf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsyconvf_rook_: get_symbol(&libs, b"zsyconvf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytrf_: get_symbol(&libs, b"zsytrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytrf_: get_symbol(&libs, b"zsytrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytrf_aa_: get_symbol(&libs, b"zsytrf_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytrf_aa_: get_symbol(&libs, b"zsytrf_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytrf_rook_: get_symbol(&libs, b"zsytrf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytrf_rook_: get_symbol(&libs, b"zsytrf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytri2x_: get_symbol(&libs, b"zsytri2x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytri2x_: get_symbol(&libs, b"zsytri2x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytri2_: get_symbol(&libs, b"zsytri2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytri2_: get_symbol(&libs, b"zsytri2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zungr2_: get_symbol(&libs, b"zungr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zungr2_: get_symbol(&libs, b"zungr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clantb_: get_symbol(&libs, b"clantb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clantb_: get_symbol(&libs, b"clantb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_gbrpvgrw_: get_symbol(&libs, b"cla_gbrpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_gbrpvgrw_: get_symbol(&libs, b"cla_gbrpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clantr_: get_symbol(&libs, b"clantr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clantr_: get_symbol(&libs, b"clantr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slantb_: get_symbol(&libs, b"slantb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slantb_: get_symbol(&libs, b"slantb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_gbrpvgrw_: get_symbol(&libs, b"sla_gbrpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_gbrpvgrw_: get_symbol(&libs, b"sla_gbrpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slantr_: get_symbol(&libs, b"slantr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slantr_: get_symbol(&libs, b"slantr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlantb_: get_symbol(&libs, b"dlantb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlantb_: get_symbol(&libs, b"dlantb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_gbrpvgrw_: get_symbol(&libs, b"dla_gbrpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_gbrpvgrw_: get_symbol(&libs, b"dla_gbrpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlantr_: get_symbol(&libs, b"dlantr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlantr_: get_symbol(&libs, b"dlantr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlantb_: get_symbol(&libs, b"zlantb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlantb_: get_symbol(&libs, b"zlantb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_gbrpvgrw_: get_symbol(&libs, b"zla_gbrpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_gbrpvgrw_: get_symbol(&libs, b"zla_gbrpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlantr_: get_symbol(&libs, b"zlantr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlantr_: get_symbol(&libs, b"zlantr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clasr_: get_symbol(&libs, b"clasr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clasr_: get_symbol(&libs, b"clasr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasv2_: get_symbol(&libs, b"slasv2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasv2_: get_symbol(&libs, b"slasv2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarf_: get_symbol(&libs, b"clarf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarf_: get_symbol(&libs, b"clarf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgecon_: get_symbol(&libs, b"cgecon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgecon_: get_symbol(&libs, b"cgecon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgehrd_: get_symbol(&libs, b"cgehrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgehrd_: get_symbol(&libs, b"cgehrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrexc_: get_symbol(&libs, b"ctrexc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrexc_: get_symbol(&libs, b"ctrexc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarft_: get_symbol(&libs, b"clarft$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarft_: get_symbol(&libs, b"clarft$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cungqr_: get_symbol(&libs, b"cungqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cungqr_: get_symbol(&libs, b"cungqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunghr_: get_symbol(&libs, b"cunghr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunghr_: get_symbol(&libs, b"cunghr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpocon_: get_symbol(&libs, b"cpocon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpocon_: get_symbol(&libs, b"cpocon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgelqt_: get_symbol(&libs, b"cgelqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgelqt_: get_symbol(&libs, b"cgelqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgelq_: get_symbol(&libs, b"cgelq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgelq_: get_symbol(&libs, b"cgelq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasd4_: get_symbol(&libs, b"slasd4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasd4_: get_symbol(&libs, b"slasd4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasr_: get_symbol(&libs, b"slasr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasr_: get_symbol(&libs, b"slasr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunglq_: get_symbol(&libs, b"cunglq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunglq_: get_symbol(&libs, b"cunglq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeqpf_: get_symbol(&libs, b"cgeqpf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeqpf_: get_symbol(&libs, b"cgeqpf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claic1_: get_symbol(&libs, b"claic1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claic1_: get_symbol(&libs, b"claic1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarzt_: get_symbol(&libs, b"clarzt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarzt_: get_symbol(&libs, b"clarzt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeqrt_: get_symbol(&libs, b"cgeqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeqrt_: get_symbol(&libs, b"cgeqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeqr_: get_symbol(&libs, b"cgeqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeqr_: get_symbol(&libs, b"cgeqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgetrs_: get_symbol(&libs, b"cgetrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgetrs_: get_symbol(&libs, b"cgetrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clacrm_: get_symbol(&libs, b"clacrm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clacrm_: get_symbol(&libs, b"clacrm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarcm_: get_symbol(&libs, b"clarcm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarcm_: get_symbol(&libs, b"clarcm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slagtf_: get_symbol(&libs, b"slagtf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slagtf_: get_symbol(&libs, b"slagtf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clatdf_: get_symbol(&libs, b"clatdf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clatdf_: get_symbol(&libs, b"clatdf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrs_: get_symbol(&libs, b"chetrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrs_: get_symbol(&libs, b"chetrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            checon_: get_symbol(&libs, b"checon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            checon_: get_symbol(&libs, b"checon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrs_rook_: get_symbol(&libs, b"chetrs_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrs_rook_: get_symbol(&libs, b"chetrs_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            checon_rook_: get_symbol(&libs, b"checon_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            checon_rook_: get_symbol(&libs, b"checon_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cheequb_: get_symbol(&libs, b"cheequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cheequb_: get_symbol(&libs, b"cheequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clatrd_: get_symbol(&libs, b"clatrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clatrd_: get_symbol(&libs, b"clatrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cungql_: get_symbol(&libs, b"cungql$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cungql_: get_symbol(&libs, b"cungql$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarra_: get_symbol(&libs, b"slarra$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarra_: get_symbol(&libs, b"slarra$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrf_rk_: get_symbol(&libs, b"chetrf_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrf_rk_: get_symbol(&libs, b"chetrf_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetri_3x_: get_symbol(&libs, b"chetri_3x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetri_3x_: get_symbol(&libs, b"chetri_3x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetri_3_: get_symbol(&libs, b"chetri_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetri_3_: get_symbol(&libs, b"chetri_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytrs_: get_symbol(&libs, b"csytrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytrs_: get_symbol(&libs, b"csytrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqhb_: get_symbol(&libs, b"claqhb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqhb_: get_symbol(&libs, b"claqhb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqsb_: get_symbol(&libs, b"claqsb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqsb_: get_symbol(&libs, b"claqsb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpbequ_: get_symbol(&libs, b"cpbequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpbequ_: get_symbol(&libs, b"cpbequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpbtrs_: get_symbol(&libs, b"cpbtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpbtrs_: get_symbol(&libs, b"cpbtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpbsv_: get_symbol(&libs, b"cpbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpbsv_: get_symbol(&libs, b"cpbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpstf2_: get_symbol(&libs, b"cpstf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpstf2_: get_symbol(&libs, b"cpstf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpstrf_: get_symbol(&libs, b"cpstrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpstrf_: get_symbol(&libs, b"cpstrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cspmv_: get_symbol(&libs, b"cspmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cspmv_: get_symbol(&libs, b"cspmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csycon_: get_symbol(&libs, b"csycon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csycon_: get_symbol(&libs, b"csycon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytrs_rook_: get_symbol(&libs, b"csytrs_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytrs_rook_: get_symbol(&libs, b"csytrs_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csycon_rook_: get_symbol(&libs, b"csycon_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csycon_rook_: get_symbol(&libs, b"csycon_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csyequb_: get_symbol(&libs, b"csyequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csyequb_: get_symbol(&libs, b"csyequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytrf_rk_: get_symbol(&libs, b"csytrf_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytrf_rk_: get_symbol(&libs, b"csytrf_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytri_3x_: get_symbol(&libs, b"csytri_3x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytri_3x_: get_symbol(&libs, b"csytri_3x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytri_3_: get_symbol(&libs, b"csytri_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytri_3_: get_symbol(&libs, b"csytri_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctpcon_: get_symbol(&libs, b"ctpcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctpcon_: get_symbol(&libs, b"ctpcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctptrs_: get_symbol(&libs, b"ctptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctptrs_: get_symbol(&libs, b"ctptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cungrq_: get_symbol(&libs, b"cungrq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cungrq_: get_symbol(&libs, b"cungrq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunhr_col_: get_symbol(&libs, b"cunhr_col$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunhr_col_: get_symbol(&libs, b"cunhr_col$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasr_: get_symbol(&libs, b"dlasr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasr_: get_symbol(&libs, b"dlasr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasd4_: get_symbol(&libs, b"dlasd4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasd4_: get_symbol(&libs, b"dlasd4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasv2_: get_symbol(&libs, b"dlasv2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasv2_: get_symbol(&libs, b"dlasv2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlagtf_: get_symbol(&libs, b"dlagtf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlagtf_: get_symbol(&libs, b"dlagtf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarf_: get_symbol(&libs, b"dlarf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarf_: get_symbol(&libs, b"dlarf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgecon_: get_symbol(&libs, b"dgecon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgecon_: get_symbol(&libs, b"dgecon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgehrd_: get_symbol(&libs, b"dgehrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgehrd_: get_symbol(&libs, b"dgehrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarft_: get_symbol(&libs, b"dlarft$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarft_: get_symbol(&libs, b"dlarft$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorgqr_: get_symbol(&libs, b"dorgqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorgqr_: get_symbol(&libs, b"dorgqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorghr_: get_symbol(&libs, b"dorghr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorghr_: get_symbol(&libs, b"dorghr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeqp3_: get_symbol(&libs, b"dgeqp3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeqp3_: get_symbol(&libs, b"dgeqp3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpocon_: get_symbol(&libs, b"dpocon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpocon_: get_symbol(&libs, b"dpocon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgelqt_: get_symbol(&libs, b"dgelqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgelqt_: get_symbol(&libs, b"dgelqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgelq_: get_symbol(&libs, b"dgelq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgelq_: get_symbol(&libs, b"dgelq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorglq_: get_symbol(&libs, b"dorglq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorglq_: get_symbol(&libs, b"dorglq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaic1_: get_symbol(&libs, b"dlaic1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaic1_: get_symbol(&libs, b"dlaic1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarzt_: get_symbol(&libs, b"dlarzt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarzt_: get_symbol(&libs, b"dlarzt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeqrt_: get_symbol(&libs, b"dgeqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeqrt_: get_symbol(&libs, b"dgeqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeqr_: get_symbol(&libs, b"dgeqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeqr_: get_symbol(&libs, b"dgeqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgetrs_: get_symbol(&libs, b"dgetrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgetrs_: get_symbol(&libs, b"dgetrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlatdf_: get_symbol(&libs, b"dlatdf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlatdf_: get_symbol(&libs, b"dlatdf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrs_: get_symbol(&libs, b"dsytrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrs_: get_symbol(&libs, b"dsytrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqsb_: get_symbol(&libs, b"dlaqsb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqsb_: get_symbol(&libs, b"dlaqsb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarra_: get_symbol(&libs, b"dlarra$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarra_: get_symbol(&libs, b"dlarra$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlatrd_: get_symbol(&libs, b"dlatrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlatrd_: get_symbol(&libs, b"dlatrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorgql_: get_symbol(&libs, b"dorgql$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorgql_: get_symbol(&libs, b"dorgql$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorgrq_: get_symbol(&libs, b"dorgrq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorgrq_: get_symbol(&libs, b"dorgrq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorhr_col_: get_symbol(&libs, b"dorhr_col$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorhr_col_: get_symbol(&libs, b"dorhr_col$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpbequ_: get_symbol(&libs, b"dpbequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpbequ_: get_symbol(&libs, b"dpbequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpbtrs_: get_symbol(&libs, b"dpbtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpbtrs_: get_symbol(&libs, b"dpbtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpbsv_: get_symbol(&libs, b"dpbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpbsv_: get_symbol(&libs, b"dpbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpstf2_: get_symbol(&libs, b"dpstf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpstf2_: get_symbol(&libs, b"dpstf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpstrf_: get_symbol(&libs, b"dpstrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpstrf_: get_symbol(&libs, b"dpstrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgetrs_: get_symbol(&libs, b"sgetrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgetrs_: get_symbol(&libs, b"sgetrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspcon_: get_symbol(&libs, b"dspcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspcon_: get_symbol(&libs, b"dspcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspev_: get_symbol(&libs, b"dspev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspev_: get_symbol(&libs, b"dspev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrs_rook_: get_symbol(&libs, b"dsytrs_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrs_rook_: get_symbol(&libs, b"dsytrs_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyequb_: get_symbol(&libs, b"dsyequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyequb_: get_symbol(&libs, b"dsyequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyev_: get_symbol(&libs, b"dsyev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyev_: get_symbol(&libs, b"dsyev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyev_2stage_: get_symbol(&libs, b"dsyev_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyev_2stage_: get_symbol(&libs, b"dsyev_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrf_rk_: get_symbol(&libs, b"dsytrf_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrf_rk_: get_symbol(&libs, b"dsytrf_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytri_3x_: get_symbol(&libs, b"dsytri_3x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytri_3x_: get_symbol(&libs, b"dsytri_3x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytri_3_: get_symbol(&libs, b"dsytri_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytri_3_: get_symbol(&libs, b"dsytri_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtpcon_: get_symbol(&libs, b"dtpcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtpcon_: get_symbol(&libs, b"dtpcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtptrs_: get_symbol(&libs, b"dtptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtptrs_: get_symbol(&libs, b"dtptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarf_: get_symbol(&libs, b"slarf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarf_: get_symbol(&libs, b"slarf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgecon_: get_symbol(&libs, b"sgecon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgecon_: get_symbol(&libs, b"sgecon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgehrd_: get_symbol(&libs, b"sgehrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgehrd_: get_symbol(&libs, b"sgehrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarft_: get_symbol(&libs, b"slarft$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarft_: get_symbol(&libs, b"slarft$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorgqr_: get_symbol(&libs, b"sorgqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorgqr_: get_symbol(&libs, b"sorgqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorghr_: get_symbol(&libs, b"sorghr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorghr_: get_symbol(&libs, b"sorghr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeqp3_: get_symbol(&libs, b"sgeqp3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeqp3_: get_symbol(&libs, b"sgeqp3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spocon_: get_symbol(&libs, b"spocon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spocon_: get_symbol(&libs, b"spocon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgelqt_: get_symbol(&libs, b"sgelqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgelqt_: get_symbol(&libs, b"sgelqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeqrt_: get_symbol(&libs, b"sgeqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeqrt_: get_symbol(&libs, b"sgeqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgelq_: get_symbol(&libs, b"sgelq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgelq_: get_symbol(&libs, b"sgelq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorglq_: get_symbol(&libs, b"sorglq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorglq_: get_symbol(&libs, b"sorglq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaic1_: get_symbol(&libs, b"slaic1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaic1_: get_symbol(&libs, b"slaic1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarzt_: get_symbol(&libs, b"slarzt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarzt_: get_symbol(&libs, b"slarzt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeqr_: get_symbol(&libs, b"sgeqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeqr_: get_symbol(&libs, b"sgeqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slatdf_: get_symbol(&libs, b"slatdf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slatdf_: get_symbol(&libs, b"slatdf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrs_: get_symbol(&libs, b"ssytrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrs_: get_symbol(&libs, b"ssytrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqsb_: get_symbol(&libs, b"slaqsb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqsb_: get_symbol(&libs, b"slaqsb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slatrd_: get_symbol(&libs, b"slatrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slatrd_: get_symbol(&libs, b"slatrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorgql_: get_symbol(&libs, b"sorgql$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorgql_: get_symbol(&libs, b"sorgql$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorgrq_: get_symbol(&libs, b"sorgrq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorgrq_: get_symbol(&libs, b"sorgrq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorhr_col_: get_symbol(&libs, b"sorhr_col$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorhr_col_: get_symbol(&libs, b"sorhr_col$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spbequ_: get_symbol(&libs, b"spbequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spbequ_: get_symbol(&libs, b"spbequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spbtrs_: get_symbol(&libs, b"spbtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spbtrs_: get_symbol(&libs, b"spbtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spbsv_: get_symbol(&libs, b"spbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spbsv_: get_symbol(&libs, b"spbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spstf2_: get_symbol(&libs, b"spstf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spstf2_: get_symbol(&libs, b"spstf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spstrf_: get_symbol(&libs, b"spstrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spstrf_: get_symbol(&libs, b"spstrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspcon_: get_symbol(&libs, b"sspcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspcon_: get_symbol(&libs, b"sspcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspev_: get_symbol(&libs, b"sspev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspev_: get_symbol(&libs, b"sspev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrs_rook_: get_symbol(&libs, b"ssytrs_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrs_rook_: get_symbol(&libs, b"ssytrs_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyequb_: get_symbol(&libs, b"ssyequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyequb_: get_symbol(&libs, b"ssyequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyev_: get_symbol(&libs, b"ssyev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyev_: get_symbol(&libs, b"ssyev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyev_2stage_: get_symbol(&libs, b"ssyev_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyev_2stage_: get_symbol(&libs, b"ssyev_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrf_rk_: get_symbol(&libs, b"ssytrf_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrf_rk_: get_symbol(&libs, b"ssytrf_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytri_3x_: get_symbol(&libs, b"ssytri_3x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytri_3x_: get_symbol(&libs, b"ssytri_3x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytri_3_: get_symbol(&libs, b"ssytri_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytri_3_: get_symbol(&libs, b"ssytri_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stpcon_: get_symbol(&libs, b"stpcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stpcon_: get_symbol(&libs, b"stpcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stptrs_: get_symbol(&libs, b"stptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stptrs_: get_symbol(&libs, b"stptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlasr_: get_symbol(&libs, b"zlasr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlasr_: get_symbol(&libs, b"zlasr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgetrs_: get_symbol(&libs, b"zgetrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgetrs_: get_symbol(&libs, b"zgetrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarf_: get_symbol(&libs, b"zlarf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarf_: get_symbol(&libs, b"zlarf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgecon_: get_symbol(&libs, b"zgecon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgecon_: get_symbol(&libs, b"zgecon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgehrd_: get_symbol(&libs, b"zgehrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgehrd_: get_symbol(&libs, b"zgehrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrexc_: get_symbol(&libs, b"ztrexc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrexc_: get_symbol(&libs, b"ztrexc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarft_: get_symbol(&libs, b"zlarft$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarft_: get_symbol(&libs, b"zlarft$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zungqr_: get_symbol(&libs, b"zungqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zungqr_: get_symbol(&libs, b"zungqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunghr_: get_symbol(&libs, b"zunghr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunghr_: get_symbol(&libs, b"zunghr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpocon_: get_symbol(&libs, b"zpocon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpocon_: get_symbol(&libs, b"zpocon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgelqt_: get_symbol(&libs, b"zgelqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgelqt_: get_symbol(&libs, b"zgelqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgelq_: get_symbol(&libs, b"zgelq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgelq_: get_symbol(&libs, b"zgelq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunglq_: get_symbol(&libs, b"zunglq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunglq_: get_symbol(&libs, b"zunglq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeqpf_: get_symbol(&libs, b"zgeqpf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeqpf_: get_symbol(&libs, b"zgeqpf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaic1_: get_symbol(&libs, b"zlaic1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaic1_: get_symbol(&libs, b"zlaic1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarzt_: get_symbol(&libs, b"zlarzt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarzt_: get_symbol(&libs, b"zlarzt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeqrt_: get_symbol(&libs, b"zgeqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeqrt_: get_symbol(&libs, b"zgeqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeqr_: get_symbol(&libs, b"zgeqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeqr_: get_symbol(&libs, b"zgeqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlacrm_: get_symbol(&libs, b"zlacrm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlacrm_: get_symbol(&libs, b"zlacrm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarcm_: get_symbol(&libs, b"zlarcm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarcm_: get_symbol(&libs, b"zlarcm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlatdf_: get_symbol(&libs, b"zlatdf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlatdf_: get_symbol(&libs, b"zlatdf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrs_: get_symbol(&libs, b"zhetrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrs_: get_symbol(&libs, b"zhetrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhecon_: get_symbol(&libs, b"zhecon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhecon_: get_symbol(&libs, b"zhecon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrs_rook_: get_symbol(&libs, b"zhetrs_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrs_rook_: get_symbol(&libs, b"zhetrs_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhecon_rook_: get_symbol(&libs, b"zhecon_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhecon_rook_: get_symbol(&libs, b"zhecon_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zheequb_: get_symbol(&libs, b"zheequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zheequb_: get_symbol(&libs, b"zheequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlatrd_: get_symbol(&libs, b"zlatrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlatrd_: get_symbol(&libs, b"zlatrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zungql_: get_symbol(&libs, b"zungql$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zungql_: get_symbol(&libs, b"zungql$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrf_rk_: get_symbol(&libs, b"zhetrf_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrf_rk_: get_symbol(&libs, b"zhetrf_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetri_3x_: get_symbol(&libs, b"zhetri_3x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetri_3x_: get_symbol(&libs, b"zhetri_3x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetri_3_: get_symbol(&libs, b"zhetri_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetri_3_: get_symbol(&libs, b"zhetri_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytrs_: get_symbol(&libs, b"zsytrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytrs_: get_symbol(&libs, b"zsytrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqhb_: get_symbol(&libs, b"zlaqhb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqhb_: get_symbol(&libs, b"zlaqhb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqsb_: get_symbol(&libs, b"zlaqsb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqsb_: get_symbol(&libs, b"zlaqsb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpbequ_: get_symbol(&libs, b"zpbequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpbequ_: get_symbol(&libs, b"zpbequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpbtrs_: get_symbol(&libs, b"zpbtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpbtrs_: get_symbol(&libs, b"zpbtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpbsv_: get_symbol(&libs, b"zpbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpbsv_: get_symbol(&libs, b"zpbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpstf2_: get_symbol(&libs, b"zpstf2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpstf2_: get_symbol(&libs, b"zpstf2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpstrf_: get_symbol(&libs, b"zpstrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpstrf_: get_symbol(&libs, b"zpstrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zspmv_: get_symbol(&libs, b"zspmv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zspmv_: get_symbol(&libs, b"zspmv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsycon_: get_symbol(&libs, b"zsycon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsycon_: get_symbol(&libs, b"zsycon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytrs_rook_: get_symbol(&libs, b"zsytrs_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytrs_rook_: get_symbol(&libs, b"zsytrs_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsycon_rook_: get_symbol(&libs, b"zsycon_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsycon_rook_: get_symbol(&libs, b"zsycon_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsyequb_: get_symbol(&libs, b"zsyequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsyequb_: get_symbol(&libs, b"zsyequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytrf_rk_: get_symbol(&libs, b"zsytrf_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytrf_rk_: get_symbol(&libs, b"zsytrf_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytri_3x_: get_symbol(&libs, b"zsytri_3x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytri_3x_: get_symbol(&libs, b"zsytri_3x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytri_3_: get_symbol(&libs, b"zsytri_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytri_3_: get_symbol(&libs, b"zsytri_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztpcon_: get_symbol(&libs, b"ztpcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztpcon_: get_symbol(&libs, b"ztpcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztptrs_: get_symbol(&libs, b"ztptrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztptrs_: get_symbol(&libs, b"ztptrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zungrq_: get_symbol(&libs, b"zungrq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zungrq_: get_symbol(&libs, b"zungrq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunhr_col_: get_symbol(&libs, b"zunhr_col$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunhr_col_: get_symbol(&libs, b"zunhr_col$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_herpvgrw_: get_symbol(&libs, b"cla_herpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_herpvgrw_: get_symbol(&libs, b"cla_herpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_syrpvgrw_: get_symbol(&libs, b"cla_syrpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_syrpvgrw_: get_symbol(&libs, b"cla_syrpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_syrpvgrw_: get_symbol(&libs, b"sla_syrpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_syrpvgrw_: get_symbol(&libs, b"sla_syrpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_syrpvgrw_: get_symbol(&libs, b"dla_syrpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_syrpvgrw_: get_symbol(&libs, b"dla_syrpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_herpvgrw_: get_symbol(&libs, b"zla_herpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_herpvgrw_: get_symbol(&libs, b"zla_herpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_syrpvgrw_: get_symbol(&libs, b"zla_syrpvgrw$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_syrpvgrw_: get_symbol(&libs, b"zla_syrpvgrw$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slascl_: get_symbol(&libs, b"slascl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slascl_: get_symbol(&libs, b"slascl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasq6_: get_symbol(&libs, b"slasq6$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasq6_: get_symbol(&libs, b"slasq6$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgbsv_: get_symbol(&libs, b"cgbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgbsv_: get_symbol(&libs, b"cgbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgebak_: get_symbol(&libs, b"cgebak$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgebak_: get_symbol(&libs, b"cgebak$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgebd2_: get_symbol(&libs, b"cgebd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgebd2_: get_symbol(&libs, b"cgebd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeequ_: get_symbol(&libs, b"cgeequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeequ_: get_symbol(&libs, b"cgeequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeequb_: get_symbol(&libs, b"cgeequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeequb_: get_symbol(&libs, b"cgeequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clahr2_: get_symbol(&libs, b"clahr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clahr2_: get_symbol(&libs, b"clahr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clascl_: get_symbol(&libs, b"clascl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clascl_: get_symbol(&libs, b"clascl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqp2_: get_symbol(&libs, b"claqp2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqp2_: get_symbol(&libs, b"claqp2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeqp3_: get_symbol(&libs, b"cgeqp3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeqp3_: get_symbol(&libs, b"cgeqp3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctplqt2_: get_symbol(&libs, b"ctplqt2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctplqt2_: get_symbol(&libs, b"ctplqt2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrtrs_: get_symbol(&libs, b"ctrtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrtrs_: get_symbol(&libs, b"ctrtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cungbr_: get_symbol(&libs, b"cungbr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cungbr_: get_symbol(&libs, b"cungbr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clatzm_: get_symbol(&libs, b"clatzm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clatzm_: get_symbol(&libs, b"clatzm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarz_: get_symbol(&libs, b"clarz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarz_: get_symbol(&libs, b"clarz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctpqrt2_: get_symbol(&libs, b"ctpqrt2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctpqrt2_: get_symbol(&libs, b"ctpqrt2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slagts_: get_symbol(&libs, b"slagts$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slagts_: get_symbol(&libs, b"slagts$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqge_: get_symbol(&libs, b"claqge$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqge_: get_symbol(&libs, b"claqge$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgtts2_: get_symbol(&libs, b"cgtts2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgtts2_: get_symbol(&libs, b"cgtts2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaed1_: get_symbol(&libs, b"slaed1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaed1_: get_symbol(&libs, b"slaed1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrs_3_: get_symbol(&libs, b"chetrs_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrs_3_: get_symbol(&libs, b"chetrs_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            checon_3_: get_symbol(&libs, b"checon_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            checon_3_: get_symbol(&libs, b"checon_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrd_: get_symbol(&libs, b"chetrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrd_: get_symbol(&libs, b"chetrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cheev_: get_symbol(&libs, b"cheev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cheev_: get_symbol(&libs, b"cheev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cheev_2stage_: get_symbol(&libs, b"cheev_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cheev_2stage_: get_symbol(&libs, b"cheev_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_heamv_: get_symbol(&libs, b"cla_heamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_heamv_: get_symbol(&libs, b"cla_heamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clahef_: get_symbol(&libs, b"clahef$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clahef_: get_symbol(&libs, b"clahef$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrs2_: get_symbol(&libs, b"chetrs2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrs2_: get_symbol(&libs, b"chetrs2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clahef_aa_: get_symbol(&libs, b"clahef_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clahef_aa_: get_symbol(&libs, b"clahef_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clahef_rook_: get_symbol(&libs, b"clahef_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clahef_rook_: get_symbol(&libs, b"clahef_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chfrk_: get_symbol(&libs, b"chfrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chfrk_: get_symbol(&libs, b"chfrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpev_: get_symbol(&libs, b"chpev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpev_: get_symbol(&libs, b"chpev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_syamv_: get_symbol(&libs, b"cla_syamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_syamv_: get_symbol(&libs, b"cla_syamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csymv_: get_symbol(&libs, b"csymv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csymv_: get_symbol(&libs, b"csymv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clahrd_: get_symbol(&libs, b"clahrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clahrd_: get_symbol(&libs, b"clahrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clasyf_: get_symbol(&libs, b"clasyf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clasyf_: get_symbol(&libs, b"clasyf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clasyf_aa_: get_symbol(&libs, b"clasyf_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clasyf_aa_: get_symbol(&libs, b"clasyf_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clasyf_rook_: get_symbol(&libs, b"clasyf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clasyf_rook_: get_symbol(&libs, b"clasyf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clatps_: get_symbol(&libs, b"clatps$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clatps_: get_symbol(&libs, b"clatps$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpbcon_: get_symbol(&libs, b"cpbcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpbcon_: get_symbol(&libs, b"cpbcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytrs_3_: get_symbol(&libs, b"csytrs_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytrs_3_: get_symbol(&libs, b"csytrs_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csycon_3_: get_symbol(&libs, b"csycon_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csycon_3_: get_symbol(&libs, b"csycon_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytrs2_: get_symbol(&libs, b"csytrs2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytrs2_: get_symbol(&libs, b"csytrs2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrcon_: get_symbol(&libs, b"ctrcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrcon_: get_symbol(&libs, b"ctrcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlascl_: get_symbol(&libs, b"dlascl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlascl_: get_symbol(&libs, b"dlascl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasq6_: get_symbol(&libs, b"dlasq6$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasq6_: get_symbol(&libs, b"dlasq6$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlagts_: get_symbol(&libs, b"dlagts$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlagts_: get_symbol(&libs, b"dlagts$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgbsv_: get_symbol(&libs, b"dgbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgbsv_: get_symbol(&libs, b"dgbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgebak_: get_symbol(&libs, b"dgebak$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgebak_: get_symbol(&libs, b"dgebak$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgebd2_: get_symbol(&libs, b"dgebd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgebd2_: get_symbol(&libs, b"dgebd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeequ_: get_symbol(&libs, b"dgeequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeequ_: get_symbol(&libs, b"dgeequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeequb_: get_symbol(&libs, b"dgeequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeequb_: get_symbol(&libs, b"dgeequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlahr2_: get_symbol(&libs, b"dlahr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlahr2_: get_symbol(&libs, b"dlahr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlanv2_: get_symbol(&libs, b"dlanv2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlanv2_: get_symbol(&libs, b"dlanv2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrexc_: get_symbol(&libs, b"dtrexc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrexc_: get_symbol(&libs, b"dtrexc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlag2_: get_symbol(&libs, b"dlag2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlag2_: get_symbol(&libs, b"dlag2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqz1_: get_symbol(&libs, b"dlaqz1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqz1_: get_symbol(&libs, b"dlaqz1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqp2_: get_symbol(&libs, b"dlaqp2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqp2_: get_symbol(&libs, b"dlaqp2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtplqt2_: get_symbol(&libs, b"dtplqt2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtplqt2_: get_symbol(&libs, b"dtplqt2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrtrs_: get_symbol(&libs, b"dtrtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrtrs_: get_symbol(&libs, b"dtrtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorgbr_: get_symbol(&libs, b"dorgbr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorgbr_: get_symbol(&libs, b"dorgbr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlatzm_: get_symbol(&libs, b"dlatzm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlatzm_: get_symbol(&libs, b"dlatzm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarz_: get_symbol(&libs, b"dlarz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarz_: get_symbol(&libs, b"dlarz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtpqrt2_: get_symbol(&libs, b"dtpqrt2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtpqrt2_: get_symbol(&libs, b"dtpqrt2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqge_: get_symbol(&libs, b"dlaqge$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqge_: get_symbol(&libs, b"dlaqge$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgtts2_: get_symbol(&libs, b"dgtts2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgtts2_: get_symbol(&libs, b"dgtts2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_syamv_: get_symbol(&libs, b"dla_syamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_syamv_: get_symbol(&libs, b"dla_syamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaed1_: get_symbol(&libs, b"dlaed1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaed1_: get_symbol(&libs, b"dlaed1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlahrd_: get_symbol(&libs, b"dlahrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlahrd_: get_symbol(&libs, b"dlahrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasyf_: get_symbol(&libs, b"dlasyf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasyf_: get_symbol(&libs, b"dlasyf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasyf_aa_: get_symbol(&libs, b"dlasyf_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasyf_aa_: get_symbol(&libs, b"dlasyf_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasyf_rook_: get_symbol(&libs, b"dlasyf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasyf_rook_: get_symbol(&libs, b"dlasyf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlatps_: get_symbol(&libs, b"dlatps$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlatps_: get_symbol(&libs, b"dlatps$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpbcon_: get_symbol(&libs, b"dpbcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpbcon_: get_symbol(&libs, b"dpbcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsfrk_: get_symbol(&libs, b"dsfrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsfrk_: get_symbol(&libs, b"dsfrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsycon_: get_symbol(&libs, b"dsycon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsycon_: get_symbol(&libs, b"dsycon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrs_3_: get_symbol(&libs, b"dsytrs_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrs_3_: get_symbol(&libs, b"dsytrs_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsycon_rook_: get_symbol(&libs, b"dsycon_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsycon_rook_: get_symbol(&libs, b"dsycon_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrd_: get_symbol(&libs, b"dsytrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrd_: get_symbol(&libs, b"dsytrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrs2_: get_symbol(&libs, b"dsytrs2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrs2_: get_symbol(&libs, b"dsytrs2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrcon_: get_symbol(&libs, b"dtrcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrcon_: get_symbol(&libs, b"dtrcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgbsv_: get_symbol(&libs, b"sgbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgbsv_: get_symbol(&libs, b"sgbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgebak_: get_symbol(&libs, b"sgebak$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgebak_: get_symbol(&libs, b"sgebak$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgebd2_: get_symbol(&libs, b"sgebd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgebd2_: get_symbol(&libs, b"sgebd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeequ_: get_symbol(&libs, b"sgeequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeequ_: get_symbol(&libs, b"sgeequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeequb_: get_symbol(&libs, b"sgeequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeequb_: get_symbol(&libs, b"sgeequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slahr2_: get_symbol(&libs, b"slahr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slahr2_: get_symbol(&libs, b"slahr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slanv2_: get_symbol(&libs, b"slanv2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slanv2_: get_symbol(&libs, b"slanv2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strexc_: get_symbol(&libs, b"strexc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strexc_: get_symbol(&libs, b"strexc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slag2_: get_symbol(&libs, b"slag2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slag2_: get_symbol(&libs, b"slag2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqz1_: get_symbol(&libs, b"slaqz1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqz1_: get_symbol(&libs, b"slaqz1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqp2_: get_symbol(&libs, b"slaqp2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqp2_: get_symbol(&libs, b"slaqp2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stplqt2_: get_symbol(&libs, b"stplqt2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stplqt2_: get_symbol(&libs, b"stplqt2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stpqrt2_: get_symbol(&libs, b"stpqrt2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stpqrt2_: get_symbol(&libs, b"stpqrt2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strtrs_: get_symbol(&libs, b"strtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strtrs_: get_symbol(&libs, b"strtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorgbr_: get_symbol(&libs, b"sorgbr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorgbr_: get_symbol(&libs, b"sorgbr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slatzm_: get_symbol(&libs, b"slatzm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slatzm_: get_symbol(&libs, b"slatzm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarz_: get_symbol(&libs, b"slarz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarz_: get_symbol(&libs, b"slarz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqge_: get_symbol(&libs, b"slaqge$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqge_: get_symbol(&libs, b"slaqge$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgtts2_: get_symbol(&libs, b"sgtts2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgtts2_: get_symbol(&libs, b"sgtts2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_syamv_: get_symbol(&libs, b"sla_syamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_syamv_: get_symbol(&libs, b"sla_syamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slahrd_: get_symbol(&libs, b"slahrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slahrd_: get_symbol(&libs, b"slahrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasyf_: get_symbol(&libs, b"slasyf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasyf_: get_symbol(&libs, b"slasyf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasyf_aa_: get_symbol(&libs, b"slasyf_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasyf_aa_: get_symbol(&libs, b"slasyf_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasyf_rook_: get_symbol(&libs, b"slasyf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasyf_rook_: get_symbol(&libs, b"slasyf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slatps_: get_symbol(&libs, b"slatps$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slatps_: get_symbol(&libs, b"slatps$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spbcon_: get_symbol(&libs, b"spbcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spbcon_: get_symbol(&libs, b"spbcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssfrk_: get_symbol(&libs, b"ssfrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssfrk_: get_symbol(&libs, b"ssfrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssycon_: get_symbol(&libs, b"ssycon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssycon_: get_symbol(&libs, b"ssycon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrs_3_: get_symbol(&libs, b"ssytrs_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrs_3_: get_symbol(&libs, b"ssytrs_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssycon_rook_: get_symbol(&libs, b"ssycon_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssycon_rook_: get_symbol(&libs, b"ssycon_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrd_: get_symbol(&libs, b"ssytrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrd_: get_symbol(&libs, b"ssytrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrs2_: get_symbol(&libs, b"ssytrs2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrs2_: get_symbol(&libs, b"ssytrs2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strcon_: get_symbol(&libs, b"strcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strcon_: get_symbol(&libs, b"strcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgbsv_: get_symbol(&libs, b"zgbsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgbsv_: get_symbol(&libs, b"zgbsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgebak_: get_symbol(&libs, b"zgebak$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgebak_: get_symbol(&libs, b"zgebak$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgebd2_: get_symbol(&libs, b"zgebd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgebd2_: get_symbol(&libs, b"zgebd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeequ_: get_symbol(&libs, b"zgeequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeequ_: get_symbol(&libs, b"zgeequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeequb_: get_symbol(&libs, b"zgeequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeequb_: get_symbol(&libs, b"zgeequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlahr2_: get_symbol(&libs, b"zlahr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlahr2_: get_symbol(&libs, b"zlahr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlascl_: get_symbol(&libs, b"zlascl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlascl_: get_symbol(&libs, b"zlascl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqp2_: get_symbol(&libs, b"zlaqp2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqp2_: get_symbol(&libs, b"zlaqp2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeqp3_: get_symbol(&libs, b"zgeqp3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeqp3_: get_symbol(&libs, b"zgeqp3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztplqt2_: get_symbol(&libs, b"ztplqt2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztplqt2_: get_symbol(&libs, b"ztplqt2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrtrs_: get_symbol(&libs, b"ztrtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrtrs_: get_symbol(&libs, b"ztrtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zungbr_: get_symbol(&libs, b"zungbr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zungbr_: get_symbol(&libs, b"zungbr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlatzm_: get_symbol(&libs, b"zlatzm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlatzm_: get_symbol(&libs, b"zlatzm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarz_: get_symbol(&libs, b"zlarz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarz_: get_symbol(&libs, b"zlarz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztpqrt2_: get_symbol(&libs, b"ztpqrt2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztpqrt2_: get_symbol(&libs, b"ztpqrt2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqge_: get_symbol(&libs, b"zlaqge$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqge_: get_symbol(&libs, b"zlaqge$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgtts2_: get_symbol(&libs, b"zgtts2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgtts2_: get_symbol(&libs, b"zgtts2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrs_3_: get_symbol(&libs, b"zhetrs_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrs_3_: get_symbol(&libs, b"zhetrs_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhecon_3_: get_symbol(&libs, b"zhecon_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhecon_3_: get_symbol(&libs, b"zhecon_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrd_: get_symbol(&libs, b"zhetrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrd_: get_symbol(&libs, b"zhetrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zheev_: get_symbol(&libs, b"zheev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zheev_: get_symbol(&libs, b"zheev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zheev_2stage_: get_symbol(&libs, b"zheev_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zheev_2stage_: get_symbol(&libs, b"zheev_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_heamv_: get_symbol(&libs, b"zla_heamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_heamv_: get_symbol(&libs, b"zla_heamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlahef_: get_symbol(&libs, b"zlahef$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlahef_: get_symbol(&libs, b"zlahef$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrs2_: get_symbol(&libs, b"zhetrs2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrs2_: get_symbol(&libs, b"zhetrs2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlahef_aa_: get_symbol(&libs, b"zlahef_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlahef_aa_: get_symbol(&libs, b"zlahef_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlahef_rook_: get_symbol(&libs, b"zlahef_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlahef_rook_: get_symbol(&libs, b"zlahef_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhfrk_: get_symbol(&libs, b"zhfrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhfrk_: get_symbol(&libs, b"zhfrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpev_: get_symbol(&libs, b"zhpev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpev_: get_symbol(&libs, b"zhpev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_syamv_: get_symbol(&libs, b"zla_syamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_syamv_: get_symbol(&libs, b"zla_syamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsymv_: get_symbol(&libs, b"zsymv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsymv_: get_symbol(&libs, b"zsymv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlahrd_: get_symbol(&libs, b"zlahrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlahrd_: get_symbol(&libs, b"zlahrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlasyf_: get_symbol(&libs, b"zlasyf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlasyf_: get_symbol(&libs, b"zlasyf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlasyf_aa_: get_symbol(&libs, b"zlasyf_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlasyf_aa_: get_symbol(&libs, b"zlasyf_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlasyf_rook_: get_symbol(&libs, b"zlasyf_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlasyf_rook_: get_symbol(&libs, b"zlasyf_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlatps_: get_symbol(&libs, b"zlatps$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlatps_: get_symbol(&libs, b"zlatps$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpbcon_: get_symbol(&libs, b"zpbcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpbcon_: get_symbol(&libs, b"zpbcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytrs_3_: get_symbol(&libs, b"zsytrs_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytrs_3_: get_symbol(&libs, b"zsytrs_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsycon_3_: get_symbol(&libs, b"zsycon_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsycon_3_: get_symbol(&libs, b"zsycon_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytrs2_: get_symbol(&libs, b"zsytrs2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytrs2_: get_symbol(&libs, b"zsytrs2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrcon_: get_symbol(&libs, b"ztrcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrcon_: get_symbol(&libs, b"ztrcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_porcond_x_: get_symbol(&libs, b"cla_porcond_x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_porcond_x_: get_symbol(&libs, b"cla_porcond_x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_porcond_x_: get_symbol(&libs, b"zla_porcond_x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_porcond_x_: get_symbol(&libs, b"zla_porcond_x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgbtrs_: get_symbol(&libs, b"cgbtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgbtrs_: get_symbol(&libs, b"cgbtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgebrd_: get_symbol(&libs, b"cgebrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgebrd_: get_symbol(&libs, b"cgebrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clatrs_: get_symbol(&libs, b"clatrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clatrs_: get_symbol(&libs, b"clatrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggbak_: get_symbol(&libs, b"cggbak$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggbak_: get_symbol(&libs, b"cggbak$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claswlq_: get_symbol(&libs, b"claswlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claswlq_: get_symbol(&libs, b"claswlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgels_: get_symbol(&libs, b"cgels$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgels_: get_symbol(&libs, b"cgels$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgelst_: get_symbol(&libs, b"cgelst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgelst_: get_symbol(&libs, b"cgelst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clatsqr_: get_symbol(&libs, b"clatsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clatsqr_: get_symbol(&libs, b"clatsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_geamv_: get_symbol(&libs, b"cla_geamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_geamv_: get_symbol(&libs, b"cla_geamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgetsls_: get_symbol(&libs, b"cgetsls$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgetsls_: get_symbol(&libs, b"cgetsls$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cungtsqr_row_: get_symbol(&libs, b"cungtsqr_row$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cungtsqr_row_: get_symbol(&libs, b"cungtsqr_row$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgttrs_: get_symbol(&libs, b"cgttrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgttrs_: get_symbol(&libs, b"cgttrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgtcon_: get_symbol(&libs, b"cgtcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgtcon_: get_symbol(&libs, b"cgtcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrd_he2hb_: get_symbol(&libs, b"chetrd_he2hb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrd_he2hb_: get_symbol(&libs, b"chetrd_he2hb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claed0_: get_symbol(&libs, b"claed0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claed0_: get_symbol(&libs, b"claed0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sstedc_: get_symbol(&libs, b"sstedc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sstedc_: get_symbol(&libs, b"sstedc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarrc_: get_symbol(&libs, b"slarrc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarrc_: get_symbol(&libs, b"slarrc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarrk_: get_symbol(&libs, b"slarrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarrk_: get_symbol(&libs, b"slarrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chesv_: get_symbol(&libs, b"chesv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chesv_: get_symbol(&libs, b"chesv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrs_aa_: get_symbol(&libs, b"chetrs_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrs_aa_: get_symbol(&libs, b"chetrs_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chesv_aa_: get_symbol(&libs, b"chesv_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chesv_aa_: get_symbol(&libs, b"chesv_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrf_aa_2stage_: get_symbol(&libs, b"chetrf_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrf_aa_2stage_: get_symbol(&libs, b"chetrf_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clahef_rk_: get_symbol(&libs, b"clahef_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clahef_rk_: get_symbol(&libs, b"clahef_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chesv_rook_: get_symbol(&libs, b"chesv_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chesv_rook_: get_symbol(&libs, b"chesv_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cupmtr_: get_symbol(&libs, b"cupmtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cupmtr_: get_symbol(&libs, b"cupmtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clasyf_rk_: get_symbol(&libs, b"clasyf_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clasyf_rk_: get_symbol(&libs, b"clasyf_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctfsm_: get_symbol(&libs, b"ctfsm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctfsm_: get_symbol(&libs, b"ctfsm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csysv_: get_symbol(&libs, b"csysv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csysv_: get_symbol(&libs, b"csysv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytrs_aa_: get_symbol(&libs, b"csytrs_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytrs_aa_: get_symbol(&libs, b"csytrs_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csysv_aa_: get_symbol(&libs, b"csysv_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csysv_aa_: get_symbol(&libs, b"csysv_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytrf_aa_2stage_: get_symbol(&libs, b"csytrf_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytrf_aa_2stage_: get_symbol(&libs, b"csytrf_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csysv_rook_: get_symbol(&libs, b"csysv_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csysv_rook_: get_symbol(&libs, b"csysv_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctbcon_: get_symbol(&libs, b"ctbcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctbcon_: get_symbol(&libs, b"ctbcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctbtrs_: get_symbol(&libs, b"ctbtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctbtrs_: get_symbol(&libs, b"ctbtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cungtsqr_: get_symbol(&libs, b"cungtsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cungtsqr_: get_symbol(&libs, b"cungtsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgbtrs_: get_symbol(&libs, b"dgbtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgbtrs_: get_symbol(&libs, b"dgbtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgebrd_: get_symbol(&libs, b"dgebrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgebrd_: get_symbol(&libs, b"dgebrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlatrs_: get_symbol(&libs, b"dlatrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlatrs_: get_symbol(&libs, b"dlatrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaexc_: get_symbol(&libs, b"dlaexc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaexc_: get_symbol(&libs, b"dlaexc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqtr_: get_symbol(&libs, b"dlaqtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqtr_: get_symbol(&libs, b"dlaqtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggbak_: get_symbol(&libs, b"dggbak$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggbak_: get_symbol(&libs, b"dggbak$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaswlq_: get_symbol(&libs, b"dlaswlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaswlq_: get_symbol(&libs, b"dlaswlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgels_: get_symbol(&libs, b"dgels$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgels_: get_symbol(&libs, b"dgels$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgelst_: get_symbol(&libs, b"dgelst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgelst_: get_symbol(&libs, b"dgelst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlatsqr_: get_symbol(&libs, b"dlatsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlatsqr_: get_symbol(&libs, b"dlatsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_geamv_: get_symbol(&libs, b"dla_geamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_geamv_: get_symbol(&libs, b"dla_geamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgetsls_: get_symbol(&libs, b"dgetsls$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgetsls_: get_symbol(&libs, b"dgetsls$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorgtsqr_row_: get_symbol(&libs, b"dorgtsqr_row$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorgtsqr_row_: get_symbol(&libs, b"dorgtsqr_row$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlagv2_: get_symbol(&libs, b"dlagv2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlagv2_: get_symbol(&libs, b"dlagv2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgttrs_: get_symbol(&libs, b"dgttrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgttrs_: get_symbol(&libs, b"dgttrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarrc_: get_symbol(&libs, b"dlarrc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarrc_: get_symbol(&libs, b"dlarrc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarrk_: get_symbol(&libs, b"dlarrk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarrk_: get_symbol(&libs, b"dlarrk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasyf_rk_: get_symbol(&libs, b"dlasyf_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasyf_rk_: get_symbol(&libs, b"dlasyf_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dopmtr_: get_symbol(&libs, b"dopmtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dopmtr_: get_symbol(&libs, b"dopmtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorgtsqr_: get_symbol(&libs, b"dorgtsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorgtsqr_: get_symbol(&libs, b"dorgtsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtfsm_: get_symbol(&libs, b"dtfsm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtfsm_: get_symbol(&libs, b"dtfsm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsbev_: get_symbol(&libs, b"dsbev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsbev_: get_symbol(&libs, b"dsbev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dstedc_: get_symbol(&libs, b"dstedc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dstedc_: get_symbol(&libs, b"dstedc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspgv_: get_symbol(&libs, b"dspgv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspgv_: get_symbol(&libs, b"dspgv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dstevd_: get_symbol(&libs, b"dstevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dstevd_: get_symbol(&libs, b"dstevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsycon_3_: get_symbol(&libs, b"dsycon_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsycon_3_: get_symbol(&libs, b"dsycon_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrd_sy2sb_: get_symbol(&libs, b"dsytrd_sy2sb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrd_sy2sb_: get_symbol(&libs, b"dsytrd_sy2sb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyevd_: get_symbol(&libs, b"dsyevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyevd_: get_symbol(&libs, b"dsyevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyevd_2stage_: get_symbol(&libs, b"dsyevd_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyevd_2stage_: get_symbol(&libs, b"dsyevd_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsysv_: get_symbol(&libs, b"dsysv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsysv_: get_symbol(&libs, b"dsysv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrs_aa_: get_symbol(&libs, b"dsytrs_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrs_aa_: get_symbol(&libs, b"dsytrs_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsysv_aa_: get_symbol(&libs, b"dsysv_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsysv_aa_: get_symbol(&libs, b"dsysv_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrf_aa_2stage_: get_symbol(&libs, b"dsytrf_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrf_aa_2stage_: get_symbol(&libs, b"dsytrf_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsysv_rook_: get_symbol(&libs, b"dsysv_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsysv_rook_: get_symbol(&libs, b"dsysv_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtbcon_: get_symbol(&libs, b"dtbcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtbcon_: get_symbol(&libs, b"dtbcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtbtrs_: get_symbol(&libs, b"dtbtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtbtrs_: get_symbol(&libs, b"dtbtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgbtrs_: get_symbol(&libs, b"sgbtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgbtrs_: get_symbol(&libs, b"sgbtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgebrd_: get_symbol(&libs, b"sgebrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgebrd_: get_symbol(&libs, b"sgebrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slatrs_: get_symbol(&libs, b"slatrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slatrs_: get_symbol(&libs, b"slatrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaexc_: get_symbol(&libs, b"slaexc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaexc_: get_symbol(&libs, b"slaexc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqtr_: get_symbol(&libs, b"slaqtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqtr_: get_symbol(&libs, b"slaqtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggbak_: get_symbol(&libs, b"sggbak$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggbak_: get_symbol(&libs, b"sggbak$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaswlq_: get_symbol(&libs, b"slaswlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaswlq_: get_symbol(&libs, b"slaswlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgels_: get_symbol(&libs, b"sgels$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgels_: get_symbol(&libs, b"sgels$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgelst_: get_symbol(&libs, b"sgelst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgelst_: get_symbol(&libs, b"sgelst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slatsqr_: get_symbol(&libs, b"slatsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slatsqr_: get_symbol(&libs, b"slatsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_geamv_: get_symbol(&libs, b"sla_geamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_geamv_: get_symbol(&libs, b"sla_geamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgetsls_: get_symbol(&libs, b"sgetsls$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgetsls_: get_symbol(&libs, b"sgetsls$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorgtsqr_row_: get_symbol(&libs, b"sorgtsqr_row$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorgtsqr_row_: get_symbol(&libs, b"sorgtsqr_row$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slagv2_: get_symbol(&libs, b"slagv2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slagv2_: get_symbol(&libs, b"slagv2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgttrs_: get_symbol(&libs, b"sgttrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgttrs_: get_symbol(&libs, b"sgttrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasyf_rk_: get_symbol(&libs, b"slasyf_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasyf_rk_: get_symbol(&libs, b"slasyf_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sopmtr_: get_symbol(&libs, b"sopmtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sopmtr_: get_symbol(&libs, b"sopmtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorgtsqr_: get_symbol(&libs, b"sorgtsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorgtsqr_: get_symbol(&libs, b"sorgtsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stfsm_: get_symbol(&libs, b"stfsm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stfsm_: get_symbol(&libs, b"stfsm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssbev_: get_symbol(&libs, b"ssbev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssbev_: get_symbol(&libs, b"ssbev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspgv_: get_symbol(&libs, b"sspgv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspgv_: get_symbol(&libs, b"sspgv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sstevd_: get_symbol(&libs, b"sstevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sstevd_: get_symbol(&libs, b"sstevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssycon_3_: get_symbol(&libs, b"ssycon_3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssycon_3_: get_symbol(&libs, b"ssycon_3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrd_sy2sb_: get_symbol(&libs, b"ssytrd_sy2sb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrd_sy2sb_: get_symbol(&libs, b"ssytrd_sy2sb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyevd_: get_symbol(&libs, b"ssyevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyevd_: get_symbol(&libs, b"ssyevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyevd_2stage_: get_symbol(&libs, b"ssyevd_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyevd_2stage_: get_symbol(&libs, b"ssyevd_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssysv_: get_symbol(&libs, b"ssysv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssysv_: get_symbol(&libs, b"ssysv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrs_aa_: get_symbol(&libs, b"ssytrs_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrs_aa_: get_symbol(&libs, b"ssytrs_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssysv_aa_: get_symbol(&libs, b"ssysv_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssysv_aa_: get_symbol(&libs, b"ssysv_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrf_aa_2stage_: get_symbol(&libs, b"ssytrf_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrf_aa_2stage_: get_symbol(&libs, b"ssytrf_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssysv_rook_: get_symbol(&libs, b"ssysv_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssysv_rook_: get_symbol(&libs, b"ssysv_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stbcon_: get_symbol(&libs, b"stbcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stbcon_: get_symbol(&libs, b"stbcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stbtrs_: get_symbol(&libs, b"stbtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stbtrs_: get_symbol(&libs, b"stbtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgbtrs_: get_symbol(&libs, b"zgbtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgbtrs_: get_symbol(&libs, b"zgbtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgebrd_: get_symbol(&libs, b"zgebrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgebrd_: get_symbol(&libs, b"zgebrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlatrs_: get_symbol(&libs, b"zlatrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlatrs_: get_symbol(&libs, b"zlatrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggbak_: get_symbol(&libs, b"zggbak$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggbak_: get_symbol(&libs, b"zggbak$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaswlq_: get_symbol(&libs, b"zlaswlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaswlq_: get_symbol(&libs, b"zlaswlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgels_: get_symbol(&libs, b"zgels$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgels_: get_symbol(&libs, b"zgels$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgelst_: get_symbol(&libs, b"zgelst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgelst_: get_symbol(&libs, b"zgelst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlatsqr_: get_symbol(&libs, b"zlatsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlatsqr_: get_symbol(&libs, b"zlatsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_geamv_: get_symbol(&libs, b"zla_geamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_geamv_: get_symbol(&libs, b"zla_geamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgetsls_: get_symbol(&libs, b"zgetsls$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgetsls_: get_symbol(&libs, b"zgetsls$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zungtsqr_row_: get_symbol(&libs, b"zungtsqr_row$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zungtsqr_row_: get_symbol(&libs, b"zungtsqr_row$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgttrs_: get_symbol(&libs, b"zgttrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgttrs_: get_symbol(&libs, b"zgttrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgtcon_: get_symbol(&libs, b"zgtcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgtcon_: get_symbol(&libs, b"zgtcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrd_he2hb_: get_symbol(&libs, b"zhetrd_he2hb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrd_he2hb_: get_symbol(&libs, b"zhetrd_he2hb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaed0_: get_symbol(&libs, b"zlaed0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaed0_: get_symbol(&libs, b"zlaed0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhesv_: get_symbol(&libs, b"zhesv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhesv_: get_symbol(&libs, b"zhesv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrs_aa_: get_symbol(&libs, b"zhetrs_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrs_aa_: get_symbol(&libs, b"zhetrs_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhesv_aa_: get_symbol(&libs, b"zhesv_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhesv_aa_: get_symbol(&libs, b"zhesv_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrf_aa_2stage_: get_symbol(&libs, b"zhetrf_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrf_aa_2stage_: get_symbol(&libs, b"zhetrf_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlahef_rk_: get_symbol(&libs, b"zlahef_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlahef_rk_: get_symbol(&libs, b"zlahef_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhesv_rook_: get_symbol(&libs, b"zhesv_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhesv_rook_: get_symbol(&libs, b"zhesv_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zupmtr_: get_symbol(&libs, b"zupmtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zupmtr_: get_symbol(&libs, b"zupmtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlasyf_rk_: get_symbol(&libs, b"zlasyf_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlasyf_rk_: get_symbol(&libs, b"zlasyf_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztfsm_: get_symbol(&libs, b"ztfsm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztfsm_: get_symbol(&libs, b"ztfsm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsysv_: get_symbol(&libs, b"zsysv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsysv_: get_symbol(&libs, b"zsysv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytrs_aa_: get_symbol(&libs, b"zsytrs_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytrs_aa_: get_symbol(&libs, b"zsytrs_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsysv_aa_: get_symbol(&libs, b"zsysv_aa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsysv_aa_: get_symbol(&libs, b"zsysv_aa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytrf_aa_2stage_: get_symbol(&libs, b"zsytrf_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytrf_aa_2stage_: get_symbol(&libs, b"zsytrf_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsysv_rook_: get_symbol(&libs, b"zsysv_rook$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsysv_rook_: get_symbol(&libs, b"zsysv_rook$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztbcon_: get_symbol(&libs, b"ztbcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztbcon_: get_symbol(&libs, b"ztbcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztbtrs_: get_symbol(&libs, b"ztbtrs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztbtrs_: get_symbol(&libs, b"ztbtrs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zungtsqr_: get_symbol(&libs, b"zungtsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zungtsqr_: get_symbol(&libs, b"zungtsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_gercond_x_: get_symbol(&libs, b"cla_gercond_x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_gercond_x_: get_symbol(&libs, b"cla_gercond_x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_hercond_x_: get_symbol(&libs, b"cla_hercond_x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_hercond_x_: get_symbol(&libs, b"cla_hercond_x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_porcond_c_: get_symbol(&libs, b"cla_porcond_c$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_porcond_c_: get_symbol(&libs, b"cla_porcond_c$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_syrcond_x_: get_symbol(&libs, b"cla_syrcond_x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_syrcond_x_: get_symbol(&libs, b"cla_syrcond_x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_porcond_: get_symbol(&libs, b"sla_porcond$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_porcond_: get_symbol(&libs, b"sla_porcond$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_porcond_: get_symbol(&libs, b"dla_porcond$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_porcond_: get_symbol(&libs, b"dla_porcond$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_gercond_x_: get_symbol(&libs, b"zla_gercond_x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_gercond_x_: get_symbol(&libs, b"zla_gercond_x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_hercond_x_: get_symbol(&libs, b"zla_hercond_x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_hercond_x_: get_symbol(&libs, b"zla_hercond_x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_porcond_c_: get_symbol(&libs, b"zla_porcond_c$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_porcond_c_: get_symbol(&libs, b"zla_porcond_c$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_syrcond_x_: get_symbol(&libs, b"zla_syrcond_x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_syrcond_x_: get_symbol(&libs, b"zla_syrcond_x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clatbs_: get_symbol(&libs, b"clatbs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clatbs_: get_symbol(&libs, b"clatbs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgbcon_: get_symbol(&libs, b"cgbcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgbcon_: get_symbol(&libs, b"cgbcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgbequ_: get_symbol(&libs, b"cgbequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgbequ_: get_symbol(&libs, b"cgbequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgbequb_: get_symbol(&libs, b"cgbequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgbequb_: get_symbol(&libs, b"cgbequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqgb_: get_symbol(&libs, b"claqgb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqgb_: get_symbol(&libs, b"claqgb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunm2r_: get_symbol(&libs, b"cunm2r$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunm2r_: get_symbol(&libs, b"cunm2r$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggbal_: get_symbol(&libs, b"cggbal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggbal_: get_symbol(&libs, b"cggbal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunml2_: get_symbol(&libs, b"cunml2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunml2_: get_symbol(&libs, b"cunml2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctplqt_: get_symbol(&libs, b"ctplqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctplqt_: get_symbol(&libs, b"ctplqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasd8_: get_symbol(&libs, b"slasd8$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasd8_: get_symbol(&libs, b"slasd8$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctpqrt_: get_symbol(&libs, b"ctpqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctpqrt_: get_symbol(&libs, b"ctpqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasd0_: get_symbol(&libs, b"slasd0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasd0_: get_symbol(&libs, b"slasd0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarfb_gett_: get_symbol(&libs, b"clarfb_gett$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarfb_gett_: get_symbol(&libs, b"clarfb_gett$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgetsqrhrt_: get_symbol(&libs, b"cgetsqrhrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgetsqrhrt_: get_symbol(&libs, b"cgetsqrhrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggqrf_: get_symbol(&libs, b"cggqrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggqrf_: get_symbol(&libs, b"cggqrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunmr2_: get_symbol(&libs, b"cunmr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunmr2_: get_symbol(&libs, b"cunmr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggrqf_: get_symbol(&libs, b"cggrqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggrqf_: get_symbol(&libs, b"cggrqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clagtm_: get_symbol(&libs, b"clagtm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clagtm_: get_symbol(&libs, b"clagtm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chbtrd_: get_symbol(&libs, b"chbtrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chbtrd_: get_symbol(&libs, b"chbtrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chbev_: get_symbol(&libs, b"chbev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chbev_: get_symbol(&libs, b"chbev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaed0_: get_symbol(&libs, b"slaed0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaed0_: get_symbol(&libs, b"slaed0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunm2l_: get_symbol(&libs, b"cunm2l$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunm2l_: get_symbol(&libs, b"cunm2l$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrs_aa_2stage_: get_symbol(&libs, b"chetrs_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrs_aa_2stage_: get_symbol(&libs, b"chetrs_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chesv_rk_: get_symbol(&libs, b"chesv_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chesv_rk_: get_symbol(&libs, b"chesv_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpgv_: get_symbol(&libs, b"chpgv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpgv_: get_symbol(&libs, b"chpgv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csytrs_aa_2stage_: get_symbol(&libs, b"csytrs_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csytrs_aa_2stage_: get_symbol(&libs, b"csytrs_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csysv_rk_: get_symbol(&libs, b"csysv_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csysv_rk_: get_symbol(&libs, b"csysv_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasd0_: get_symbol(&libs, b"dlasd0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasd0_: get_symbol(&libs, b"dlasd0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasd8_: get_symbol(&libs, b"dlasd8$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasd8_: get_symbol(&libs, b"dlasd8$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlatbs_: get_symbol(&libs, b"dlatbs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlatbs_: get_symbol(&libs, b"dlatbs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgbcon_: get_symbol(&libs, b"dgbcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgbcon_: get_symbol(&libs, b"dgbcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgbequ_: get_symbol(&libs, b"dgbequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgbequ_: get_symbol(&libs, b"dgbequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgbequb_: get_symbol(&libs, b"dgbequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgbequb_: get_symbol(&libs, b"dgbequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqgb_: get_symbol(&libs, b"dlaqgb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqgb_: get_symbol(&libs, b"dlaqgb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorm2r_: get_symbol(&libs, b"dorm2r$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorm2r_: get_symbol(&libs, b"dorm2r$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggbal_: get_symbol(&libs, b"dggbal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggbal_: get_symbol(&libs, b"dggbal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorml2_: get_symbol(&libs, b"dorml2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorml2_: get_symbol(&libs, b"dorml2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtplqt_: get_symbol(&libs, b"dtplqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtplqt_: get_symbol(&libs, b"dtplqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgelsx_: get_symbol(&libs, b"dgelsx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgelsx_: get_symbol(&libs, b"dgelsx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtpqrt_: get_symbol(&libs, b"dtpqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtpqrt_: get_symbol(&libs, b"dtpqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarfb_gett_: get_symbol(&libs, b"dlarfb_gett$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarfb_gett_: get_symbol(&libs, b"dlarfb_gett$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgetsqrhrt_: get_symbol(&libs, b"dgetsqrhrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgetsqrhrt_: get_symbol(&libs, b"dgetsqrhrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dormr2_: get_symbol(&libs, b"dormr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dormr2_: get_symbol(&libs, b"dormr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggqrf_: get_symbol(&libs, b"dggqrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggqrf_: get_symbol(&libs, b"dggqrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggrqf_: get_symbol(&libs, b"dggrqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggrqf_: get_symbol(&libs, b"dggrqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgtcon_: get_symbol(&libs, b"dgtcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgtcon_: get_symbol(&libs, b"dgtcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlagtm_: get_symbol(&libs, b"dlagtm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlagtm_: get_symbol(&libs, b"dlagtm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaed0_: get_symbol(&libs, b"dlaed0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaed0_: get_symbol(&libs, b"dlaed0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorm2l_: get_symbol(&libs, b"dorm2l$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorm2l_: get_symbol(&libs, b"dorm2l$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsbtrd_: get_symbol(&libs, b"dsbtrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsbtrd_: get_symbol(&libs, b"dsbtrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsbev_2stage_: get_symbol(&libs, b"dsbev_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsbev_2stage_: get_symbol(&libs, b"dsbev_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspevd_: get_symbol(&libs, b"dspevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspevd_: get_symbol(&libs, b"dspevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsygv_: get_symbol(&libs, b"dsygv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsygv_: get_symbol(&libs, b"dsygv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsygv_2stage_: get_symbol(&libs, b"dsygv_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsygv_2stage_: get_symbol(&libs, b"dsygv_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrs_aa_2stage_: get_symbol(&libs, b"dsytrs_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrs_aa_2stage_: get_symbol(&libs, b"dsytrs_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsysv_rk_: get_symbol(&libs, b"dsysv_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsysv_rk_: get_symbol(&libs, b"dsysv_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slatbs_: get_symbol(&libs, b"slatbs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slatbs_: get_symbol(&libs, b"slatbs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgbcon_: get_symbol(&libs, b"sgbcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgbcon_: get_symbol(&libs, b"sgbcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgbequ_: get_symbol(&libs, b"sgbequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgbequ_: get_symbol(&libs, b"sgbequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgbequb_: get_symbol(&libs, b"sgbequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgbequb_: get_symbol(&libs, b"sgbequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqgb_: get_symbol(&libs, b"slaqgb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqgb_: get_symbol(&libs, b"slaqgb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorm2r_: get_symbol(&libs, b"sorm2r$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorm2r_: get_symbol(&libs, b"sorm2r$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggbal_: get_symbol(&libs, b"sggbal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggbal_: get_symbol(&libs, b"sggbal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorml2_: get_symbol(&libs, b"sorml2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorml2_: get_symbol(&libs, b"sorml2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stplqt_: get_symbol(&libs, b"stplqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stplqt_: get_symbol(&libs, b"stplqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stpqrt_: get_symbol(&libs, b"stpqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stpqrt_: get_symbol(&libs, b"stpqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarfb_gett_: get_symbol(&libs, b"slarfb_gett$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarfb_gett_: get_symbol(&libs, b"slarfb_gett$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgetsqrhrt_: get_symbol(&libs, b"sgetsqrhrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgetsqrhrt_: get_symbol(&libs, b"sgetsqrhrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgelsx_: get_symbol(&libs, b"sgelsx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgelsx_: get_symbol(&libs, b"sgelsx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sormr2_: get_symbol(&libs, b"sormr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sormr2_: get_symbol(&libs, b"sormr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggqrf_: get_symbol(&libs, b"sggqrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggqrf_: get_symbol(&libs, b"sggqrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggrqf_: get_symbol(&libs, b"sggrqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggrqf_: get_symbol(&libs, b"sggrqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgtcon_: get_symbol(&libs, b"sgtcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgtcon_: get_symbol(&libs, b"sgtcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slagtm_: get_symbol(&libs, b"slagtm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slagtm_: get_symbol(&libs, b"slagtm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorm2l_: get_symbol(&libs, b"sorm2l$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorm2l_: get_symbol(&libs, b"sorm2l$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssbtrd_: get_symbol(&libs, b"ssbtrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssbtrd_: get_symbol(&libs, b"ssbtrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssbev_2stage_: get_symbol(&libs, b"ssbev_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssbev_2stage_: get_symbol(&libs, b"ssbev_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspevd_: get_symbol(&libs, b"sspevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspevd_: get_symbol(&libs, b"sspevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssygv_: get_symbol(&libs, b"ssygv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssygv_: get_symbol(&libs, b"ssygv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssygv_2stage_: get_symbol(&libs, b"ssygv_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssygv_2stage_: get_symbol(&libs, b"ssygv_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrs_aa_2stage_: get_symbol(&libs, b"ssytrs_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrs_aa_2stage_: get_symbol(&libs, b"ssytrs_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssysv_rk_: get_symbol(&libs, b"ssysv_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssysv_rk_: get_symbol(&libs, b"ssysv_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlatbs_: get_symbol(&libs, b"zlatbs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlatbs_: get_symbol(&libs, b"zlatbs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgbcon_: get_symbol(&libs, b"zgbcon$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgbcon_: get_symbol(&libs, b"zgbcon$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgbequ_: get_symbol(&libs, b"zgbequ$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgbequ_: get_symbol(&libs, b"zgbequ$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgbequb_: get_symbol(&libs, b"zgbequb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgbequb_: get_symbol(&libs, b"zgbequb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqgb_: get_symbol(&libs, b"zlaqgb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqgb_: get_symbol(&libs, b"zlaqgb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunm2r_: get_symbol(&libs, b"zunm2r$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunm2r_: get_symbol(&libs, b"zunm2r$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggbal_: get_symbol(&libs, b"zggbal$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggbal_: get_symbol(&libs, b"zggbal$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunml2_: get_symbol(&libs, b"zunml2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunml2_: get_symbol(&libs, b"zunml2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztplqt_: get_symbol(&libs, b"ztplqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztplqt_: get_symbol(&libs, b"ztplqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztpqrt_: get_symbol(&libs, b"ztpqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztpqrt_: get_symbol(&libs, b"ztpqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarfb_gett_: get_symbol(&libs, b"zlarfb_gett$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarfb_gett_: get_symbol(&libs, b"zlarfb_gett$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgetsqrhrt_: get_symbol(&libs, b"zgetsqrhrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgetsqrhrt_: get_symbol(&libs, b"zgetsqrhrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggqrf_: get_symbol(&libs, b"zggqrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggqrf_: get_symbol(&libs, b"zggqrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunmr2_: get_symbol(&libs, b"zunmr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunmr2_: get_symbol(&libs, b"zunmr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggrqf_: get_symbol(&libs, b"zggrqf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggrqf_: get_symbol(&libs, b"zggrqf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlagtm_: get_symbol(&libs, b"zlagtm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlagtm_: get_symbol(&libs, b"zlagtm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhbtrd_: get_symbol(&libs, b"zhbtrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhbtrd_: get_symbol(&libs, b"zhbtrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhbev_: get_symbol(&libs, b"zhbev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhbev_: get_symbol(&libs, b"zhbev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunm2l_: get_symbol(&libs, b"zunm2l$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunm2l_: get_symbol(&libs, b"zunm2l$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrs_aa_2stage_: get_symbol(&libs, b"zhetrs_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrs_aa_2stage_: get_symbol(&libs, b"zhetrs_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhesv_rk_: get_symbol(&libs, b"zhesv_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhesv_rk_: get_symbol(&libs, b"zhesv_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpgv_: get_symbol(&libs, b"zhpgv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpgv_: get_symbol(&libs, b"zhpgv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsytrs_aa_2stage_: get_symbol(&libs, b"zsytrs_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsytrs_aa_2stage_: get_symbol(&libs, b"zsytrs_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsysv_rk_: get_symbol(&libs, b"zsysv_rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsysv_rk_: get_symbol(&libs, b"zsysv_rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_gercond_c_: get_symbol(&libs, b"cla_gercond_c$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_gercond_c_: get_symbol(&libs, b"cla_gercond_c$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_hercond_c_: get_symbol(&libs, b"cla_hercond_c$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_hercond_c_: get_symbol(&libs, b"cla_hercond_c$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_syrcond_c_: get_symbol(&libs, b"cla_syrcond_c$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_syrcond_c_: get_symbol(&libs, b"cla_syrcond_c$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_gercond_: get_symbol(&libs, b"sla_gercond$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_gercond_: get_symbol(&libs, b"sla_gercond$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_syrcond_: get_symbol(&libs, b"sla_syrcond$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_syrcond_: get_symbol(&libs, b"sla_syrcond$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_gercond_: get_symbol(&libs, b"dla_gercond$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_gercond_: get_symbol(&libs, b"dla_gercond$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_syrcond_: get_symbol(&libs, b"dla_syrcond$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_syrcond_: get_symbol(&libs, b"dla_syrcond$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_gercond_c_: get_symbol(&libs, b"zla_gercond_c$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_gercond_c_: get_symbol(&libs, b"zla_gercond_c$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_hercond_c_: get_symbol(&libs, b"zla_hercond_c$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_hercond_c_: get_symbol(&libs, b"zla_hercond_c$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_syrcond_c_: get_symbol(&libs, b"zla_syrcond_c$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_syrcond_c_: get_symbol(&libs, b"zla_syrcond_c$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_gbamv_: get_symbol(&libs, b"cla_gbamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_gbamv_: get_symbol(&libs, b"cla_gbamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clabrd_: get_symbol(&libs, b"clabrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clabrd_: get_symbol(&libs, b"clabrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clahqr_: get_symbol(&libs, b"clahqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clahqr_: get_symbol(&libs, b"clahqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunmqr_: get_symbol(&libs, b"cunmqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunmqr_: get_symbol(&libs, b"cunmqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chseqr_: get_symbol(&libs, b"chseqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chseqr_: get_symbol(&libs, b"chseqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrsyl_: get_symbol(&libs, b"ctrsyl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrsyl_: get_symbol(&libs, b"ctrsyl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunmlq_: get_symbol(&libs, b"cunmlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunmlq_: get_symbol(&libs, b"cunmlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgelsx_: get_symbol(&libs, b"cgelsx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgelsx_: get_symbol(&libs, b"cgelsx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunmr3_: get_symbol(&libs, b"cunmr3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunmr3_: get_symbol(&libs, b"cunmr3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sstein_: get_symbol(&libs, b"sstein$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sstein_: get_symbol(&libs, b"sstein$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctgex2_: get_symbol(&libs, b"ctgex2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctgex2_: get_symbol(&libs, b"ctgex2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunm22_: get_symbol(&libs, b"cunm22$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunm22_: get_symbol(&libs, b"cunm22$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunmrq_: get_symbol(&libs, b"cunmrq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunmrq_: get_symbol(&libs, b"cunmrq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggglm_: get_symbol(&libs, b"cggglm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggglm_: get_symbol(&libs, b"cggglm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgglse_: get_symbol(&libs, b"cgglse$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgglse_: get_symbol(&libs, b"cgglse$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clags2_: get_symbol(&libs, b"clags2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clags2_: get_symbol(&libs, b"clags2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrd_2stage_: get_symbol(&libs, b"chetrd_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrd_2stage_: get_symbol(&libs, b"chetrd_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chbev_2stage_: get_symbol(&libs, b"chbev_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chbev_2stage_: get_symbol(&libs, b"chbev_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaed9_: get_symbol(&libs, b"slaed9$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaed9_: get_symbol(&libs, b"slaed9$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cstedc_: get_symbol(&libs, b"cstedc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cstedc_: get_symbol(&libs, b"cstedc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cstein_: get_symbol(&libs, b"cstein$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cstein_: get_symbol(&libs, b"cstein$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunmql_: get_symbol(&libs, b"cunmql$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunmql_: get_symbol(&libs, b"cunmql$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunmtr_: get_symbol(&libs, b"cunmtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunmtr_: get_symbol(&libs, b"cunmtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cheevd_: get_symbol(&libs, b"cheevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cheevd_: get_symbol(&libs, b"cheevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cheevd_2stage_: get_symbol(&libs, b"cheevd_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cheevd_2stage_: get_symbol(&libs, b"cheevd_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chegv_: get_symbol(&libs, b"chegv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chegv_: get_symbol(&libs, b"chegv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chegv_2stage_: get_symbol(&libs, b"chegv_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chegv_2stage_: get_symbol(&libs, b"chegv_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claein_: get_symbol(&libs, b"claein$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claein_: get_symbol(&libs, b"claein$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dstein_: get_symbol(&libs, b"dstein$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dstein_: get_symbol(&libs, b"dstein$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_gbamv_: get_symbol(&libs, b"dla_gbamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_gbamv_: get_symbol(&libs, b"dla_gbamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlabrd_: get_symbol(&libs, b"dlabrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlabrd_: get_symbol(&libs, b"dlabrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dormqr_: get_symbol(&libs, b"dormqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dormqr_: get_symbol(&libs, b"dormqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrsyl_: get_symbol(&libs, b"dtrsyl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrsyl_: get_symbol(&libs, b"dtrsyl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dormlq_: get_symbol(&libs, b"dormlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dormlq_: get_symbol(&libs, b"dormlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlalsd_: get_symbol(&libs, b"dlalsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlalsd_: get_symbol(&libs, b"dlalsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgelss_: get_symbol(&libs, b"dgelss$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgelss_: get_symbol(&libs, b"dgelss$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dormr3_: get_symbol(&libs, b"dormr3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dormr3_: get_symbol(&libs, b"dormr3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgelsy_: get_symbol(&libs, b"dgelsy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgelsy_: get_symbol(&libs, b"dgelsy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorm22_: get_symbol(&libs, b"dorm22$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorm22_: get_symbol(&libs, b"dorm22$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dormrq_: get_symbol(&libs, b"dormrq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dormrq_: get_symbol(&libs, b"dormrq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggglm_: get_symbol(&libs, b"dggglm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggglm_: get_symbol(&libs, b"dggglm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgglse_: get_symbol(&libs, b"dgglse$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgglse_: get_symbol(&libs, b"dgglse$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlags2_: get_symbol(&libs, b"dlags2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlags2_: get_symbol(&libs, b"dlags2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaed9_: get_symbol(&libs, b"dlaed9$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaed9_: get_symbol(&libs, b"dlaed9$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dormql_: get_symbol(&libs, b"dormql$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dormql_: get_symbol(&libs, b"dormql$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dormtr_: get_symbol(&libs, b"dormtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dormtr_: get_symbol(&libs, b"dormtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsbgst_: get_symbol(&libs, b"dsbgst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsbgst_: get_symbol(&libs, b"dsbgst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsgesv_: get_symbol(&libs, b"dsgesv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsgesv_: get_symbol(&libs, b"dsgesv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsposv_: get_symbol(&libs, b"dsposv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsposv_: get_symbol(&libs, b"dsposv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrd_2stage_: get_symbol(&libs, b"dsytrd_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrd_2stage_: get_symbol(&libs, b"dsytrd_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_gbamv_: get_symbol(&libs, b"sla_gbamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_gbamv_: get_symbol(&libs, b"sla_gbamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slabrd_: get_symbol(&libs, b"slabrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slabrd_: get_symbol(&libs, b"slabrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sormqr_: get_symbol(&libs, b"sormqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sormqr_: get_symbol(&libs, b"sormqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strsyl_: get_symbol(&libs, b"strsyl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strsyl_: get_symbol(&libs, b"strsyl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sormlq_: get_symbol(&libs, b"sormlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sormlq_: get_symbol(&libs, b"sormlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slalsd_: get_symbol(&libs, b"slalsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slalsd_: get_symbol(&libs, b"slalsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgelss_: get_symbol(&libs, b"sgelss$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgelss_: get_symbol(&libs, b"sgelss$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sormr3_: get_symbol(&libs, b"sormr3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sormr3_: get_symbol(&libs, b"sormr3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgelsy_: get_symbol(&libs, b"sgelsy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgelsy_: get_symbol(&libs, b"sgelsy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorm22_: get_symbol(&libs, b"sorm22$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorm22_: get_symbol(&libs, b"sorm22$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sormrq_: get_symbol(&libs, b"sormrq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sormrq_: get_symbol(&libs, b"sormrq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggglm_: get_symbol(&libs, b"sggglm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggglm_: get_symbol(&libs, b"sggglm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgglse_: get_symbol(&libs, b"sgglse$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgglse_: get_symbol(&libs, b"sgglse$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slags2_: get_symbol(&libs, b"slags2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slags2_: get_symbol(&libs, b"slags2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sormql_: get_symbol(&libs, b"sormql$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sormql_: get_symbol(&libs, b"sormql$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sormtr_: get_symbol(&libs, b"sormtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sormtr_: get_symbol(&libs, b"sormtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssbgst_: get_symbol(&libs, b"ssbgst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssbgst_: get_symbol(&libs, b"ssbgst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrd_2stage_: get_symbol(&libs, b"ssytrd_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrd_2stage_: get_symbol(&libs, b"ssytrd_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_gbamv_: get_symbol(&libs, b"zla_gbamv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_gbamv_: get_symbol(&libs, b"zla_gbamv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlabrd_: get_symbol(&libs, b"zlabrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlabrd_: get_symbol(&libs, b"zlabrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlahqr_: get_symbol(&libs, b"zlahqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlahqr_: get_symbol(&libs, b"zlahqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunmqr_: get_symbol(&libs, b"zunmqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunmqr_: get_symbol(&libs, b"zunmqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhseqr_: get_symbol(&libs, b"zhseqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhseqr_: get_symbol(&libs, b"zhseqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrsyl_: get_symbol(&libs, b"ztrsyl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrsyl_: get_symbol(&libs, b"ztrsyl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunmlq_: get_symbol(&libs, b"zunmlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunmlq_: get_symbol(&libs, b"zunmlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgelsx_: get_symbol(&libs, b"zgelsx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgelsx_: get_symbol(&libs, b"zgelsx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunmr3_: get_symbol(&libs, b"zunmr3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunmr3_: get_symbol(&libs, b"zunmr3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztgex2_: get_symbol(&libs, b"ztgex2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztgex2_: get_symbol(&libs, b"ztgex2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunm22_: get_symbol(&libs, b"zunm22$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunm22_: get_symbol(&libs, b"zunm22$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunmrq_: get_symbol(&libs, b"zunmrq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunmrq_: get_symbol(&libs, b"zunmrq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggglm_: get_symbol(&libs, b"zggglm$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggglm_: get_symbol(&libs, b"zggglm$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgglse_: get_symbol(&libs, b"zgglse$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgglse_: get_symbol(&libs, b"zgglse$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlags2_: get_symbol(&libs, b"zlags2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlags2_: get_symbol(&libs, b"zlags2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrd_2stage_: get_symbol(&libs, b"zhetrd_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrd_2stage_: get_symbol(&libs, b"zhetrd_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhbev_2stage_: get_symbol(&libs, b"zhbev_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhbev_2stage_: get_symbol(&libs, b"zhbev_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zstedc_: get_symbol(&libs, b"zstedc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zstedc_: get_symbol(&libs, b"zstedc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zstein_: get_symbol(&libs, b"zstein$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zstein_: get_symbol(&libs, b"zstein$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunmql_: get_symbol(&libs, b"zunmql$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunmql_: get_symbol(&libs, b"zunmql$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunmtr_: get_symbol(&libs, b"zunmtr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunmtr_: get_symbol(&libs, b"zunmtr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zheevd_: get_symbol(&libs, b"zheevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zheevd_: get_symbol(&libs, b"zheevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zheevd_2stage_: get_symbol(&libs, b"zheevd_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zheevd_2stage_: get_symbol(&libs, b"zheevd_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhegv_: get_symbol(&libs, b"zhegv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhegv_: get_symbol(&libs, b"zhegv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhegv_2stage_: get_symbol(&libs, b"zhegv_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhegv_2stage_: get_symbol(&libs, b"zhegv_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaein_: get_symbol(&libs, b"zlaein$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaein_: get_symbol(&libs, b"zlaein$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_gbrcond_x_: get_symbol(&libs, b"cla_gbrcond_x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_gbrcond_x_: get_symbol(&libs, b"cla_gbrcond_x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_gbrcond_x_: get_symbol(&libs, b"zla_gbrcond_x$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_gbrcond_x_: get_symbol(&libs, b"zla_gbrcond_x$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasq4_: get_symbol(&libs, b"slasq4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasq4_: get_symbol(&libs, b"slasq4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasq5_: get_symbol(&libs, b"slasq5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasq5_: get_symbol(&libs, b"slasq5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunmhr_: get_symbol(&libs, b"cunmhr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunmhr_: get_symbol(&libs, b"cunmhr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeev_: get_symbol(&libs, b"cgeev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeev_: get_symbol(&libs, b"cgeev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgghrd_: get_symbol(&libs, b"cgghrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgghrd_: get_symbol(&libs, b"cgghrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqps_: get_symbol(&libs, b"claqps$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqps_: get_symbol(&libs, b"claqps$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clalsd_: get_symbol(&libs, b"clalsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clalsd_: get_symbol(&libs, b"clalsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunmbr_: get_symbol(&libs, b"cunmbr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunmbr_: get_symbol(&libs, b"cunmbr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgelss_: get_symbol(&libs, b"cgelss$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgelss_: get_symbol(&libs, b"cgelss$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunmrz_: get_symbol(&libs, b"cunmrz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunmrz_: get_symbol(&libs, b"cunmrz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgelsy_: get_symbol(&libs, b"cgelsy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgelsy_: get_symbol(&libs, b"cgelsy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgemlqt_: get_symbol(&libs, b"cgemlqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgemlqt_: get_symbol(&libs, b"cgemlqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgemlq_: get_symbol(&libs, b"cgemlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgemlq_: get_symbol(&libs, b"cgemlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgemqrt_: get_symbol(&libs, b"cgemqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgemqrt_: get_symbol(&libs, b"cgemqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgemqr_: get_symbol(&libs, b"cgemqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgemqr_: get_symbol(&libs, b"cgemqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasd1_: get_symbol(&libs, b"slasd1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasd1_: get_symbol(&libs, b"slasd1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sbdsdc_: get_symbol(&libs, b"sbdsdc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sbdsdc_: get_symbol(&libs, b"sbdsdc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctgexc_: get_symbol(&libs, b"ctgexc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctgexc_: get_symbol(&libs, b"ctgexc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chetrd_hb2st_: get_symbol(&libs, b"chetrd_hb2st$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chetrd_hb2st_: get_symbol(&libs, b"chetrd_hb2st$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaeda_: get_symbol(&libs, b"slaeda$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaeda_: get_symbol(&libs, b"slaeda$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaed3_: get_symbol(&libs, b"slaed3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaed3_: get_symbol(&libs, b"slaed3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chbgst_: get_symbol(&libs, b"chbgst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chbgst_: get_symbol(&libs, b"chbgst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarrj_: get_symbol(&libs, b"slarrj$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarrj_: get_symbol(&libs, b"slarrj$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chesv_aa_2stage_: get_symbol(&libs, b"chesv_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chesv_aa_2stage_: get_symbol(&libs, b"chesv_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpevd_: get_symbol(&libs, b"chpevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpevd_: get_symbol(&libs, b"chpevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpprfs_: get_symbol(&libs, b"cpprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpprfs_: get_symbol(&libs, b"cpprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csysv_aa_2stage_: get_symbol(&libs, b"csysv_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csysv_aa_2stage_: get_symbol(&libs, b"csysv_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunbdb6_: get_symbol(&libs, b"cunbdb6$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunbdb6_: get_symbol(&libs, b"cunbdb6$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunbdb5_: get_symbol(&libs, b"cunbdb5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunbdb5_: get_symbol(&libs, b"cunbdb5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasd1_: get_symbol(&libs, b"dlasd1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasd1_: get_symbol(&libs, b"dlasd1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasq4_: get_symbol(&libs, b"dlasq4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasq4_: get_symbol(&libs, b"dlasq4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasq5_: get_symbol(&libs, b"dlasq5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasq5_: get_symbol(&libs, b"dlasq5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dbdsdc_: get_symbol(&libs, b"dbdsdc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dbdsdc_: get_symbol(&libs, b"dbdsdc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlahqr_: get_symbol(&libs, b"dlahqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlahqr_: get_symbol(&libs, b"dlahqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dormhr_: get_symbol(&libs, b"dormhr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dormhr_: get_symbol(&libs, b"dormhr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dhseqr_: get_symbol(&libs, b"dhseqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dhseqr_: get_symbol(&libs, b"dhseqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeev_: get_symbol(&libs, b"dgeev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeev_: get_symbol(&libs, b"dgeev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgghrd_: get_symbol(&libs, b"dgghrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgghrd_: get_symbol(&libs, b"dgghrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqps_: get_symbol(&libs, b"dlaqps$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqps_: get_symbol(&libs, b"dlaqps$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgesvj_: get_symbol(&libs, b"dgesvj$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgesvj_: get_symbol(&libs, b"dgesvj$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dormbr_: get_symbol(&libs, b"dormbr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dormbr_: get_symbol(&libs, b"dormbr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgelsd_: get_symbol(&libs, b"dgelsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgelsd_: get_symbol(&libs, b"dgelsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dormrz_: get_symbol(&libs, b"dormrz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dormrz_: get_symbol(&libs, b"dormrz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgemlqt_: get_symbol(&libs, b"dgemlqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgemlqt_: get_symbol(&libs, b"dgemlqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgemlq_: get_symbol(&libs, b"dgemlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgemlq_: get_symbol(&libs, b"dgemlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgemqrt_: get_symbol(&libs, b"dgemqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgemqrt_: get_symbol(&libs, b"dgemqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgemqr_: get_symbol(&libs, b"dgemqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgemqr_: get_symbol(&libs, b"dgemqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgesdd_: get_symbol(&libs, b"dgesdd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgesdd_: get_symbol(&libs, b"dgesdd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgesvd_: get_symbol(&libs, b"dgesvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgesvd_: get_symbol(&libs, b"dgesvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaed3_: get_symbol(&libs, b"dlaed3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaed3_: get_symbol(&libs, b"dlaed3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaeda_: get_symbol(&libs, b"dlaeda$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaeda_: get_symbol(&libs, b"dlaeda$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarrj_: get_symbol(&libs, b"dlarrj$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarrj_: get_symbol(&libs, b"dlarrj$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorbdb6_: get_symbol(&libs, b"dorbdb6$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorbdb6_: get_symbol(&libs, b"dorbdb6$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorbdb5_: get_symbol(&libs, b"dorbdb5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorbdb5_: get_symbol(&libs, b"dorbdb5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpprfs_: get_symbol(&libs, b"dpprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpprfs_: get_symbol(&libs, b"dpprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dptrfs_: get_symbol(&libs, b"dptrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dptrfs_: get_symbol(&libs, b"dptrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsytrd_sb2st_: get_symbol(&libs, b"dsytrd_sb2st$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsytrd_sb2st_: get_symbol(&libs, b"dsytrd_sb2st$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsbevd_: get_symbol(&libs, b"dsbevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsbevd_: get_symbol(&libs, b"dsbevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsbevd_2stage_: get_symbol(&libs, b"dsbevd_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsbevd_2stage_: get_symbol(&libs, b"dsbevd_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsbgv_: get_symbol(&libs, b"dsbgv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsbgv_: get_symbol(&libs, b"dsbgv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspgvd_: get_symbol(&libs, b"dspgvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspgvd_: get_symbol(&libs, b"dspgvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsygvd_: get_symbol(&libs, b"dsygvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsygvd_: get_symbol(&libs, b"dsygvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsysv_aa_2stage_: get_symbol(&libs, b"dsysv_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsysv_aa_2stage_: get_symbol(&libs, b"dsysv_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrevc_: get_symbol(&libs, b"dtrevc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrevc_: get_symbol(&libs, b"dtrevc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slahqr_: get_symbol(&libs, b"slahqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slahqr_: get_symbol(&libs, b"slahqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sormhr_: get_symbol(&libs, b"sormhr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sormhr_: get_symbol(&libs, b"sormhr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            shseqr_: get_symbol(&libs, b"shseqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            shseqr_: get_symbol(&libs, b"shseqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeev_: get_symbol(&libs, b"sgeev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeev_: get_symbol(&libs, b"sgeev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgghrd_: get_symbol(&libs, b"sgghrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgghrd_: get_symbol(&libs, b"sgghrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqps_: get_symbol(&libs, b"slaqps$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqps_: get_symbol(&libs, b"slaqps$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgesvj_: get_symbol(&libs, b"sgesvj$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgesvj_: get_symbol(&libs, b"sgesvj$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sormbr_: get_symbol(&libs, b"sormbr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sormbr_: get_symbol(&libs, b"sormbr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgelsd_: get_symbol(&libs, b"sgelsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgelsd_: get_symbol(&libs, b"sgelsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sormrz_: get_symbol(&libs, b"sormrz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sormrz_: get_symbol(&libs, b"sormrz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgemlqt_: get_symbol(&libs, b"sgemlqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgemlqt_: get_symbol(&libs, b"sgemlqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgemlq_: get_symbol(&libs, b"sgemlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgemlq_: get_symbol(&libs, b"sgemlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgemqrt_: get_symbol(&libs, b"sgemqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgemqrt_: get_symbol(&libs, b"sgemqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgemqr_: get_symbol(&libs, b"sgemqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgemqr_: get_symbol(&libs, b"sgemqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgesdd_: get_symbol(&libs, b"sgesdd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgesdd_: get_symbol(&libs, b"sgesdd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgesvd_: get_symbol(&libs, b"sgesvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgesvd_: get_symbol(&libs, b"sgesvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorbdb6_: get_symbol(&libs, b"sorbdb6$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorbdb6_: get_symbol(&libs, b"sorbdb6$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorbdb5_: get_symbol(&libs, b"sorbdb5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorbdb5_: get_symbol(&libs, b"sorbdb5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spprfs_: get_symbol(&libs, b"spprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spprfs_: get_symbol(&libs, b"spprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sptrfs_: get_symbol(&libs, b"sptrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sptrfs_: get_symbol(&libs, b"sptrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssytrd_sb2st_: get_symbol(&libs, b"ssytrd_sb2st$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssytrd_sb2st_: get_symbol(&libs, b"ssytrd_sb2st$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssbevd_: get_symbol(&libs, b"ssbevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssbevd_: get_symbol(&libs, b"ssbevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssbevd_2stage_: get_symbol(&libs, b"ssbevd_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssbevd_2stage_: get_symbol(&libs, b"ssbevd_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssbgv_: get_symbol(&libs, b"ssbgv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssbgv_: get_symbol(&libs, b"ssbgv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspgvd_: get_symbol(&libs, b"sspgvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspgvd_: get_symbol(&libs, b"sspgvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssygvd_: get_symbol(&libs, b"ssygvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssygvd_: get_symbol(&libs, b"ssygvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssysv_aa_2stage_: get_symbol(&libs, b"ssysv_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssysv_aa_2stage_: get_symbol(&libs, b"ssysv_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strevc_: get_symbol(&libs, b"strevc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strevc_: get_symbol(&libs, b"strevc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zcgesv_: get_symbol(&libs, b"zcgesv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zcgesv_: get_symbol(&libs, b"zcgesv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zcposv_: get_symbol(&libs, b"zcposv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zcposv_: get_symbol(&libs, b"zcposv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunmhr_: get_symbol(&libs, b"zunmhr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunmhr_: get_symbol(&libs, b"zunmhr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeev_: get_symbol(&libs, b"zgeev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeev_: get_symbol(&libs, b"zgeev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgghrd_: get_symbol(&libs, b"zgghrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgghrd_: get_symbol(&libs, b"zgghrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqps_: get_symbol(&libs, b"zlaqps$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqps_: get_symbol(&libs, b"zlaqps$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlalsd_: get_symbol(&libs, b"zlalsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlalsd_: get_symbol(&libs, b"zlalsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunmbr_: get_symbol(&libs, b"zunmbr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunmbr_: get_symbol(&libs, b"zunmbr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgelss_: get_symbol(&libs, b"zgelss$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgelss_: get_symbol(&libs, b"zgelss$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunmrz_: get_symbol(&libs, b"zunmrz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunmrz_: get_symbol(&libs, b"zunmrz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgelsy_: get_symbol(&libs, b"zgelsy$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgelsy_: get_symbol(&libs, b"zgelsy$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgemlqt_: get_symbol(&libs, b"zgemlqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgemlqt_: get_symbol(&libs, b"zgemlqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgemlq_: get_symbol(&libs, b"zgemlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgemlq_: get_symbol(&libs, b"zgemlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgemqrt_: get_symbol(&libs, b"zgemqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgemqrt_: get_symbol(&libs, b"zgemqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgemqr_: get_symbol(&libs, b"zgemqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgemqr_: get_symbol(&libs, b"zgemqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztgexc_: get_symbol(&libs, b"ztgexc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztgexc_: get_symbol(&libs, b"ztgexc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhetrd_hb2st_: get_symbol(&libs, b"zhetrd_hb2st$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhetrd_hb2st_: get_symbol(&libs, b"zhetrd_hb2st$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhbgst_: get_symbol(&libs, b"zhbgst$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhbgst_: get_symbol(&libs, b"zhbgst$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhesv_aa_2stage_: get_symbol(&libs, b"zhesv_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhesv_aa_2stage_: get_symbol(&libs, b"zhesv_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpevd_: get_symbol(&libs, b"zhpevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpevd_: get_symbol(&libs, b"zhpevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpprfs_: get_symbol(&libs, b"zpprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpprfs_: get_symbol(&libs, b"zpprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsysv_aa_2stage_: get_symbol(&libs, b"zsysv_aa_2stage$NEWLAPACK$ILP64\0")
                .map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsysv_aa_2stage_: get_symbol(&libs, b"zsysv_aa_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunbdb6_: get_symbol(&libs, b"zunbdb6$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunbdb6_: get_symbol(&libs, b"zunbdb6$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunbdb5_: get_symbol(&libs, b"zunbdb5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunbdb5_: get_symbol(&libs, b"zunbdb5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cla_gbrcond_c_: get_symbol(&libs, b"cla_gbrcond_c$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cla_gbrcond_c_: get_symbol(&libs, b"cla_gbrcond_c$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sla_gbrcond_: get_symbol(&libs, b"sla_gbrcond$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sla_gbrcond_: get_symbol(&libs, b"sla_gbrcond$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dla_gbrcond_: get_symbol(&libs, b"dla_gbrcond$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dla_gbrcond_: get_symbol(&libs, b"dla_gbrcond$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zla_gbrcond_c_: get_symbol(&libs, b"zla_gbrcond_c$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zla_gbrcond_c_: get_symbol(&libs, b"zla_gbrcond_c$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cbdsqr_: get_symbol(&libs, b"cbdsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cbdsqr_: get_symbol(&libs, b"cbdsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarfb_: get_symbol(&libs, b"clarfb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarfb_: get_symbol(&libs, b"clarfb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqr4_: get_symbol(&libs, b"claqr4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqr4_: get_symbol(&libs, b"claqr4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqr0_: get_symbol(&libs, b"claqr0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqr0_: get_symbol(&libs, b"claqr0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrsen_: get_symbol(&libs, b"ctrsen$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrsen_: get_symbol(&libs, b"ctrsen$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgees_: get_symbol(&libs, b"cgees$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgees_: get_symbol(&libs, b"cgees$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sbdsqr_: get_symbol(&libs, b"sbdsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sbdsqr_: get_symbol(&libs, b"sbdsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgelsd_: get_symbol(&libs, b"cgelsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgelsd_: get_symbol(&libs, b"cgelsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgesdd_: get_symbol(&libs, b"cgesdd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgesdd_: get_symbol(&libs, b"cgesdd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgesvd_: get_symbol(&libs, b"cgesvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgesvd_: get_symbol(&libs, b"cgesvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chb2st_kernels_: get_symbol(&libs, b"chb2st_kernels$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chb2st_kernels_: get_symbol(&libs, b"chb2st_kernels$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chbgv_: get_symbol(&libs, b"chbgv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chbgv_: get_symbol(&libs, b"chbgv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chprfs_: get_symbol(&libs, b"chprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chprfs_: get_symbol(&libs, b"chprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clatrs3_: get_symbol(&libs, b"clatrs3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clatrs3_: get_symbol(&libs, b"clatrs3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csprfs_: get_symbol(&libs, b"csprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csprfs_: get_symbol(&libs, b"csprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctprfs_: get_symbol(&libs, b"ctprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctprfs_: get_symbol(&libs, b"ctprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrevc_: get_symbol(&libs, b"ctrevc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrevc_: get_symbol(&libs, b"ctrevc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrsyl3_: get_symbol(&libs, b"ctrsyl3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrsyl3_: get_symbol(&libs, b"ctrsyl3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunbdb1_: get_symbol(&libs, b"cunbdb1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunbdb1_: get_symbol(&libs, b"cunbdb1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunbdb2_: get_symbol(&libs, b"cunbdb2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunbdb2_: get_symbol(&libs, b"cunbdb2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunbdb3_: get_symbol(&libs, b"cunbdb3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunbdb3_: get_symbol(&libs, b"cunbdb3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dbdsqr_: get_symbol(&libs, b"dbdsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dbdsqr_: get_symbol(&libs, b"dbdsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarfb_: get_symbol(&libs, b"dlarfb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarfb_: get_symbol(&libs, b"dlarfb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgees_: get_symbol(&libs, b"dgees$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgees_: get_symbol(&libs, b"dgees$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrevc3_: get_symbol(&libs, b"dtrevc3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrevc3_: get_symbol(&libs, b"dtrevc3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlatrs3_: get_symbol(&libs, b"dlatrs3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlatrs3_: get_symbol(&libs, b"dlatrs3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorbdb1_: get_symbol(&libs, b"dorbdb1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorbdb1_: get_symbol(&libs, b"dorbdb1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorbdb2_: get_symbol(&libs, b"dorbdb2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorbdb2_: get_symbol(&libs, b"dorbdb2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorbdb3_: get_symbol(&libs, b"dorbdb3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorbdb3_: get_symbol(&libs, b"dorbdb3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsb2st_kernels_: get_symbol(&libs, b"dsb2st_kernels$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsb2st_kernels_: get_symbol(&libs, b"dsb2st_kernels$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsprfs_: get_symbol(&libs, b"dsprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsprfs_: get_symbol(&libs, b"dsprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtprfs_: get_symbol(&libs, b"dtprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtprfs_: get_symbol(&libs, b"dtprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarfb_: get_symbol(&libs, b"slarfb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarfb_: get_symbol(&libs, b"slarfb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgees_: get_symbol(&libs, b"sgees$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgees_: get_symbol(&libs, b"sgees$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strevc3_: get_symbol(&libs, b"strevc3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strevc3_: get_symbol(&libs, b"strevc3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slatrs3_: get_symbol(&libs, b"slatrs3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slatrs3_: get_symbol(&libs, b"slatrs3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorbdb1_: get_symbol(&libs, b"sorbdb1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorbdb1_: get_symbol(&libs, b"sorbdb1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorbdb2_: get_symbol(&libs, b"sorbdb2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorbdb2_: get_symbol(&libs, b"sorbdb2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorbdb3_: get_symbol(&libs, b"sorbdb3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorbdb3_: get_symbol(&libs, b"sorbdb3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssb2st_kernels_: get_symbol(&libs, b"ssb2st_kernels$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssb2st_kernels_: get_symbol(&libs, b"ssb2st_kernels$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssprfs_: get_symbol(&libs, b"ssprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssprfs_: get_symbol(&libs, b"ssprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stprfs_: get_symbol(&libs, b"stprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stprfs_: get_symbol(&libs, b"stprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zbdsqr_: get_symbol(&libs, b"zbdsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zbdsqr_: get_symbol(&libs, b"zbdsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarfb_: get_symbol(&libs, b"zlarfb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarfb_: get_symbol(&libs, b"zlarfb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqr4_: get_symbol(&libs, b"zlaqr4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqr4_: get_symbol(&libs, b"zlaqr4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqr0_: get_symbol(&libs, b"zlaqr0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqr0_: get_symbol(&libs, b"zlaqr0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrsen_: get_symbol(&libs, b"ztrsen$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrsen_: get_symbol(&libs, b"ztrsen$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgees_: get_symbol(&libs, b"zgees$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgees_: get_symbol(&libs, b"zgees$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgelsd_: get_symbol(&libs, b"zgelsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgelsd_: get_symbol(&libs, b"zgelsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgesdd_: get_symbol(&libs, b"zgesdd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgesdd_: get_symbol(&libs, b"zgesdd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgesvd_: get_symbol(&libs, b"zgesvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgesvd_: get_symbol(&libs, b"zgesvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhb2st_kernels_: get_symbol(&libs, b"zhb2st_kernels$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhb2st_kernels_: get_symbol(&libs, b"zhb2st_kernels$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhbgv_: get_symbol(&libs, b"zhbgv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhbgv_: get_symbol(&libs, b"zhbgv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhprfs_: get_symbol(&libs, b"zhprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhprfs_: get_symbol(&libs, b"zhprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlatrs3_: get_symbol(&libs, b"zlatrs3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlatrs3_: get_symbol(&libs, b"zlatrs3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsprfs_: get_symbol(&libs, b"zsprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsprfs_: get_symbol(&libs, b"zsprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztprfs_: get_symbol(&libs, b"ztprfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztprfs_: get_symbol(&libs, b"ztprfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrevc_: get_symbol(&libs, b"ztrevc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrevc_: get_symbol(&libs, b"ztrevc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrsyl3_: get_symbol(&libs, b"ztrsyl3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrsyl3_: get_symbol(&libs, b"ztrsyl3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunbdb1_: get_symbol(&libs, b"zunbdb1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunbdb1_: get_symbol(&libs, b"zunbdb1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunbdb2_: get_symbol(&libs, b"zunbdb2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunbdb2_: get_symbol(&libs, b"zunbdb2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunbdb3_: get_symbol(&libs, b"zunbdb3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunbdb3_: get_symbol(&libs, b"zunbdb3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgesvj_: get_symbol(&libs, b"cgesvj$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgesvj_: get_symbol(&libs, b"cgesvj$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasdq_: get_symbol(&libs, b"slasdq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasdq_: get_symbol(&libs, b"slasdq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarzb_: get_symbol(&libs, b"clarzb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarzb_: get_symbol(&libs, b"clarzb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clamswlq_: get_symbol(&libs, b"clamswlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clamswlq_: get_symbol(&libs, b"clamswlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clamtsqr_: get_symbol(&libs, b"clamtsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clamtsqr_: get_symbol(&libs, b"clamtsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgghd3_: get_symbol(&libs, b"cgghd3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgghd3_: get_symbol(&libs, b"cgghd3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chbevd_: get_symbol(&libs, b"chbevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chbevd_: get_symbol(&libs, b"chbevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chbevd_2stage_: get_symbol(&libs, b"chbevd_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chbevd_2stage_: get_symbol(&libs, b"chbevd_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chegvd_: get_symbol(&libs, b"chegvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chegvd_: get_symbol(&libs, b"chegvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpgvd_: get_symbol(&libs, b"chpgvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpgvd_: get_symbol(&libs, b"chpgvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cporfs_: get_symbol(&libs, b"cporfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cporfs_: get_symbol(&libs, b"cporfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cptrfs_: get_symbol(&libs, b"cptrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cptrfs_: get_symbol(&libs, b"cptrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrrfs_: get_symbol(&libs, b"ctrrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrrfs_: get_symbol(&libs, b"ctrrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunbdb4_: get_symbol(&libs, b"cunbdb4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunbdb4_: get_symbol(&libs, b"cunbdb4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasdq_: get_symbol(&libs, b"dlasdq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasdq_: get_symbol(&libs, b"dlasdq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasy2_: get_symbol(&libs, b"dlasy2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasy2_: get_symbol(&libs, b"dlasy2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqr4_: get_symbol(&libs, b"dlaqr4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqr4_: get_symbol(&libs, b"dlaqr4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqr0_: get_symbol(&libs, b"dlaqr0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqr0_: get_symbol(&libs, b"dlaqr0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtgevc_: get_symbol(&libs, b"dtgevc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtgevc_: get_symbol(&libs, b"dtgevc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarzb_: get_symbol(&libs, b"dlarzb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarzb_: get_symbol(&libs, b"dlarzb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlamswlq_: get_symbol(&libs, b"dlamswlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlamswlq_: get_symbol(&libs, b"dlamswlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlamtsqr_: get_symbol(&libs, b"dlamtsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlamtsqr_: get_symbol(&libs, b"dlamtsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtgexc_: get_symbol(&libs, b"dtgexc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtgexc_: get_symbol(&libs, b"dtgexc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgghd3_: get_symbol(&libs, b"dgghd3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgghd3_: get_symbol(&libs, b"dgghd3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaein_: get_symbol(&libs, b"dlaein$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaein_: get_symbol(&libs, b"dlaein$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorbdb4_: get_symbol(&libs, b"dorbdb4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorbdb4_: get_symbol(&libs, b"dorbdb4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dporfs_: get_symbol(&libs, b"dporfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dporfs_: get_symbol(&libs, b"dporfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dptsvx_: get_symbol(&libs, b"dptsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dptsvx_: get_symbol(&libs, b"dptsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrrfs_: get_symbol(&libs, b"dtrrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrrfs_: get_symbol(&libs, b"dtrrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasy2_: get_symbol(&libs, b"slasy2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasy2_: get_symbol(&libs, b"slasy2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqr4_: get_symbol(&libs, b"slaqr4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqr4_: get_symbol(&libs, b"slaqr4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqr0_: get_symbol(&libs, b"slaqr0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqr0_: get_symbol(&libs, b"slaqr0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stgevc_: get_symbol(&libs, b"stgevc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stgevc_: get_symbol(&libs, b"stgevc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarzb_: get_symbol(&libs, b"slarzb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarzb_: get_symbol(&libs, b"slarzb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slamswlq_: get_symbol(&libs, b"slamswlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slamswlq_: get_symbol(&libs, b"slamswlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slamtsqr_: get_symbol(&libs, b"slamtsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slamtsqr_: get_symbol(&libs, b"slamtsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stgexc_: get_symbol(&libs, b"stgexc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stgexc_: get_symbol(&libs, b"stgexc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgghd3_: get_symbol(&libs, b"sgghd3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgghd3_: get_symbol(&libs, b"sgghd3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaein_: get_symbol(&libs, b"slaein$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaein_: get_symbol(&libs, b"slaein$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorbdb4_: get_symbol(&libs, b"sorbdb4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorbdb4_: get_symbol(&libs, b"sorbdb4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sporfs_: get_symbol(&libs, b"sporfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sporfs_: get_symbol(&libs, b"sporfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sptsvx_: get_symbol(&libs, b"sptsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sptsvx_: get_symbol(&libs, b"sptsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strrfs_: get_symbol(&libs, b"strrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strrfs_: get_symbol(&libs, b"strrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgesvj_: get_symbol(&libs, b"zgesvj$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgesvj_: get_symbol(&libs, b"zgesvj$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarzb_: get_symbol(&libs, b"zlarzb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarzb_: get_symbol(&libs, b"zlarzb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlamswlq_: get_symbol(&libs, b"zlamswlq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlamswlq_: get_symbol(&libs, b"zlamswlq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlamtsqr_: get_symbol(&libs, b"zlamtsqr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlamtsqr_: get_symbol(&libs, b"zlamtsqr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgghd3_: get_symbol(&libs, b"zgghd3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgghd3_: get_symbol(&libs, b"zgghd3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhbevd_: get_symbol(&libs, b"zhbevd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhbevd_: get_symbol(&libs, b"zhbevd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhbevd_2stage_: get_symbol(&libs, b"zhbevd_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhbevd_2stage_: get_symbol(&libs, b"zhbevd_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhegvd_: get_symbol(&libs, b"zhegvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhegvd_: get_symbol(&libs, b"zhegvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpgvd_: get_symbol(&libs, b"zhpgvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpgvd_: get_symbol(&libs, b"zhpgvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zporfs_: get_symbol(&libs, b"zporfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zporfs_: get_symbol(&libs, b"zporfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zptrfs_: get_symbol(&libs, b"zptrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zptrfs_: get_symbol(&libs, b"zptrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrrfs_: get_symbol(&libs, b"ztrrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrrfs_: get_symbol(&libs, b"ztrrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunbdb4_: get_symbol(&libs, b"zunbdb4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunbdb4_: get_symbol(&libs, b"zunbdb4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrevc3_: get_symbol(&libs, b"ctrevc3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrevc3_: get_symbol(&libs, b"ctrevc3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgegs_: get_symbol(&libs, b"cgegs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgegs_: get_symbol(&libs, b"cgegs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctgevc_: get_symbol(&libs, b"ctgevc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctgevc_: get_symbol(&libs, b"ctgevc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgegv_: get_symbol(&libs, b"cgegv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgegv_: get_symbol(&libs, b"cgegv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgsvj0_: get_symbol(&libs, b"cgsvj0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgsvj0_: get_symbol(&libs, b"cgsvj0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctpmlqt_: get_symbol(&libs, b"ctpmlqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctpmlqt_: get_symbol(&libs, b"ctpmlqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctpmqrt_: get_symbol(&libs, b"ctpmqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctpmqrt_: get_symbol(&libs, b"ctpmqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgerfs_: get_symbol(&libs, b"cgerfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgerfs_: get_symbol(&libs, b"cgerfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sbdsvdx_: get_symbol(&libs, b"sbdsvdx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sbdsvdx_: get_symbol(&libs, b"sbdsvdx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggev_: get_symbol(&libs, b"cggev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggev_: get_symbol(&libs, b"cggev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggev3_: get_symbol(&libs, b"cggev3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggev3_: get_symbol(&libs, b"cggev3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaed2_: get_symbol(&libs, b"slaed2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaed2_: get_symbol(&libs, b"slaed2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarrb_: get_symbol(&libs, b"slarrb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarrb_: get_symbol(&libs, b"slarrb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cherfs_: get_symbol(&libs, b"cherfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cherfs_: get_symbol(&libs, b"cherfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpsvx_: get_symbol(&libs, b"chpsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpsvx_: get_symbol(&libs, b"chpsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpbrfs_: get_symbol(&libs, b"cpbrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpbrfs_: get_symbol(&libs, b"cpbrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cptsvx_: get_symbol(&libs, b"cptsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cptsvx_: get_symbol(&libs, b"cptsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cspsvx_: get_symbol(&libs, b"cspsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cspsvx_: get_symbol(&libs, b"cspsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csyrfs_: get_symbol(&libs, b"csyrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csyrfs_: get_symbol(&libs, b"csyrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctbrfs_: get_symbol(&libs, b"ctbrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctbrfs_: get_symbol(&libs, b"ctbrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dbdsvdx_: get_symbol(&libs, b"dbdsvdx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dbdsvdx_: get_symbol(&libs, b"dbdsvdx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgegs_: get_symbol(&libs, b"dgegs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgegs_: get_symbol(&libs, b"dgegs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgegv_: get_symbol(&libs, b"dgegv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgegv_: get_symbol(&libs, b"dgegv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgsvj0_: get_symbol(&libs, b"dgsvj0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgsvj0_: get_symbol(&libs, b"dgsvj0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtpmlqt_: get_symbol(&libs, b"dtpmlqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtpmlqt_: get_symbol(&libs, b"dtpmlqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtpmqrt_: get_symbol(&libs, b"dtpmqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtpmqrt_: get_symbol(&libs, b"dtpmqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgerfs_: get_symbol(&libs, b"dgerfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgerfs_: get_symbol(&libs, b"dgerfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtgex2_: get_symbol(&libs, b"dtgex2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtgex2_: get_symbol(&libs, b"dtgex2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggev_: get_symbol(&libs, b"dggev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggev_: get_symbol(&libs, b"dggev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggev3_: get_symbol(&libs, b"dggev3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggev3_: get_symbol(&libs, b"dggev3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaed2_: get_symbol(&libs, b"dlaed2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaed2_: get_symbol(&libs, b"dlaed2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarrb_: get_symbol(&libs, b"dlarrb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarrb_: get_symbol(&libs, b"dlarrb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpbrfs_: get_symbol(&libs, b"dpbrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpbrfs_: get_symbol(&libs, b"dpbrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsbgvd_: get_symbol(&libs, b"dsbgvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsbgvd_: get_symbol(&libs, b"dsbgvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspsvx_: get_symbol(&libs, b"dspsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspsvx_: get_symbol(&libs, b"dspsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyrfs_: get_symbol(&libs, b"dsyrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyrfs_: get_symbol(&libs, b"dsyrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtbrfs_: get_symbol(&libs, b"dtbrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtbrfs_: get_symbol(&libs, b"dtbrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrsyl3_: get_symbol(&libs, b"dtrsyl3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrsyl3_: get_symbol(&libs, b"dtrsyl3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgegs_: get_symbol(&libs, b"sgegs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgegs_: get_symbol(&libs, b"sgegs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgegv_: get_symbol(&libs, b"sgegv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgegv_: get_symbol(&libs, b"sgegv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgsvj0_: get_symbol(&libs, b"sgsvj0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgsvj0_: get_symbol(&libs, b"sgsvj0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stpmlqt_: get_symbol(&libs, b"stpmlqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stpmlqt_: get_symbol(&libs, b"stpmlqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stpmqrt_: get_symbol(&libs, b"stpmqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stpmqrt_: get_symbol(&libs, b"stpmqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgerfs_: get_symbol(&libs, b"sgerfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgerfs_: get_symbol(&libs, b"sgerfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stgex2_: get_symbol(&libs, b"stgex2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stgex2_: get_symbol(&libs, b"stgex2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggev_: get_symbol(&libs, b"sggev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggev_: get_symbol(&libs, b"sggev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggev3_: get_symbol(&libs, b"sggev3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggev3_: get_symbol(&libs, b"sggev3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spbrfs_: get_symbol(&libs, b"spbrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spbrfs_: get_symbol(&libs, b"spbrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssbgvd_: get_symbol(&libs, b"ssbgvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssbgvd_: get_symbol(&libs, b"ssbgvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspsvx_: get_symbol(&libs, b"sspsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspsvx_: get_symbol(&libs, b"sspsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyrfs_: get_symbol(&libs, b"ssyrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyrfs_: get_symbol(&libs, b"ssyrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stbrfs_: get_symbol(&libs, b"stbrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stbrfs_: get_symbol(&libs, b"stbrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strsyl3_: get_symbol(&libs, b"strsyl3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strsyl3_: get_symbol(&libs, b"strsyl3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrevc3_: get_symbol(&libs, b"ztrevc3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrevc3_: get_symbol(&libs, b"ztrevc3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgegs_: get_symbol(&libs, b"zgegs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgegs_: get_symbol(&libs, b"zgegs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztgevc_: get_symbol(&libs, b"ztgevc$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztgevc_: get_symbol(&libs, b"ztgevc$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgegv_: get_symbol(&libs, b"zgegv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgegv_: get_symbol(&libs, b"zgegv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgsvj0_: get_symbol(&libs, b"zgsvj0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgsvj0_: get_symbol(&libs, b"zgsvj0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztpmlqt_: get_symbol(&libs, b"ztpmlqt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztpmlqt_: get_symbol(&libs, b"ztpmlqt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztpmqrt_: get_symbol(&libs, b"ztpmqrt$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztpmqrt_: get_symbol(&libs, b"ztpmqrt$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgerfs_: get_symbol(&libs, b"zgerfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgerfs_: get_symbol(&libs, b"zgerfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggev_: get_symbol(&libs, b"zggev$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggev_: get_symbol(&libs, b"zggev$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggev3_: get_symbol(&libs, b"zggev3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggev3_: get_symbol(&libs, b"zggev3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zherfs_: get_symbol(&libs, b"zherfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zherfs_: get_symbol(&libs, b"zherfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpsvx_: get_symbol(&libs, b"zhpsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpsvx_: get_symbol(&libs, b"zhpsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpbrfs_: get_symbol(&libs, b"zpbrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpbrfs_: get_symbol(&libs, b"zpbrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zptsvx_: get_symbol(&libs, b"zptsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zptsvx_: get_symbol(&libs, b"zptsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zspsvx_: get_symbol(&libs, b"zspsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zspsvx_: get_symbol(&libs, b"zspsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsyrfs_: get_symbol(&libs, b"zsyrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsyrfs_: get_symbol(&libs, b"zsyrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztbrfs_: get_symbol(&libs, b"ztbrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztbrfs_: get_symbol(&libs, b"ztbrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeesx_: get_symbol(&libs, b"cgeesx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeesx_: get_symbol(&libs, b"cgeesx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctrsna_: get_symbol(&libs, b"ctrsna$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctrsna_: get_symbol(&libs, b"ctrsna$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgsvj1_: get_symbol(&libs, b"cgsvj1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgsvj1_: get_symbol(&libs, b"cgsvj1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctprfb_: get_symbol(&libs, b"ctprfb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctprfb_: get_symbol(&libs, b"ctprfb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sstebz_: get_symbol(&libs, b"sstebz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sstebz_: get_symbol(&libs, b"sstebz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sstevx_: get_symbol(&libs, b"sstevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sstevx_: get_symbol(&libs, b"sstevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqz1_: get_symbol(&libs, b"claqz1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqz1_: get_symbol(&libs, b"claqz1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarrf_: get_symbol(&libs, b"slarrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarrf_: get_symbol(&libs, b"slarrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cppsvx_: get_symbol(&libs, b"cppsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cppsvx_: get_symbol(&libs, b"cppsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dstebz_: get_symbol(&libs, b"dstebz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dstebz_: get_symbol(&libs, b"dstebz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dstevx_: get_symbol(&libs, b"dstevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dstevx_: get_symbol(&libs, b"dstevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgbbrd_: get_symbol(&libs, b"dgbbrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgbbrd_: get_symbol(&libs, b"dgbbrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaln2_: get_symbol(&libs, b"dlaln2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaln2_: get_symbol(&libs, b"dlaln2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrsen_: get_symbol(&libs, b"dtrsen$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrsen_: get_symbol(&libs, b"dtrsen$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtrsna_: get_symbol(&libs, b"dtrsna$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtrsna_: get_symbol(&libs, b"dtrsna$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgsvj1_: get_symbol(&libs, b"dgsvj1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgsvj1_: get_symbol(&libs, b"dgsvj1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtprfb_: get_symbol(&libs, b"dtprfb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtprfb_: get_symbol(&libs, b"dtprfb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqz2_: get_symbol(&libs, b"dlaqz2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqz2_: get_symbol(&libs, b"dlaqz2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarrf_: get_symbol(&libs, b"dlarrf$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarrf_: get_symbol(&libs, b"dlarrf$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dppsvx_: get_symbol(&libs, b"dppsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dppsvx_: get_symbol(&libs, b"dppsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspevx_: get_symbol(&libs, b"dspevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspevx_: get_symbol(&libs, b"dspevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgbbrd_: get_symbol(&libs, b"sgbbrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgbbrd_: get_symbol(&libs, b"sgbbrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaln2_: get_symbol(&libs, b"slaln2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaln2_: get_symbol(&libs, b"slaln2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strsen_: get_symbol(&libs, b"strsen$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strsen_: get_symbol(&libs, b"strsen$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            strsna_: get_symbol(&libs, b"strsna$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            strsna_: get_symbol(&libs, b"strsna$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgsvj1_: get_symbol(&libs, b"sgsvj1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgsvj1_: get_symbol(&libs, b"sgsvj1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stprfb_: get_symbol(&libs, b"stprfb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stprfb_: get_symbol(&libs, b"stprfb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqz2_: get_symbol(&libs, b"slaqz2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqz2_: get_symbol(&libs, b"slaqz2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sppsvx_: get_symbol(&libs, b"sppsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sppsvx_: get_symbol(&libs, b"sppsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspevx_: get_symbol(&libs, b"sspevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspevx_: get_symbol(&libs, b"sspevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeesx_: get_symbol(&libs, b"zgeesx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeesx_: get_symbol(&libs, b"zgeesx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztrsna_: get_symbol(&libs, b"ztrsna$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztrsna_: get_symbol(&libs, b"ztrsna$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgsvj1_: get_symbol(&libs, b"zgsvj1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgsvj1_: get_symbol(&libs, b"zgsvj1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztprfb_: get_symbol(&libs, b"ztprfb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztprfb_: get_symbol(&libs, b"ztprfb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqz1_: get_symbol(&libs, b"zlaqz1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqz1_: get_symbol(&libs, b"zlaqz1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zppsvx_: get_symbol(&libs, b"zppsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zppsvx_: get_symbol(&libs, b"zppsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgbbrd_: get_symbol(&libs, b"cgbbrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgbbrd_: get_symbol(&libs, b"cgbbrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgbrfs_: get_symbol(&libs, b"cgbrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgbrfs_: get_symbol(&libs, b"cgbrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chbgvd_: get_symbol(&libs, b"chbgvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chbgvd_: get_symbol(&libs, b"chbgvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpevx_: get_symbol(&libs, b"chpevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpevx_: get_symbol(&libs, b"chpevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chsein_: get_symbol(&libs, b"chsein$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chsein_: get_symbol(&libs, b"chsein$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgbrfs_: get_symbol(&libs, b"dgbrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgbrfs_: get_symbol(&libs, b"dgbrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgejsv_: get_symbol(&libs, b"dgejsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgejsv_: get_symbol(&libs, b"dgejsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dhsein_: get_symbol(&libs, b"dhsein$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dhsein_: get_symbol(&libs, b"dhsein$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgbrfs_: get_symbol(&libs, b"sgbrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgbrfs_: get_symbol(&libs, b"sgbrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgejsv_: get_symbol(&libs, b"sgejsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgejsv_: get_symbol(&libs, b"sgejsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            shsein_: get_symbol(&libs, b"shsein$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            shsein_: get_symbol(&libs, b"shsein$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgbbrd_: get_symbol(&libs, b"zgbbrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgbbrd_: get_symbol(&libs, b"zgbbrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgbrfs_: get_symbol(&libs, b"zgbrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgbrfs_: get_symbol(&libs, b"zgbrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhbgvd_: get_symbol(&libs, b"zhbgvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhbgvd_: get_symbol(&libs, b"zhbgvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpevx_: get_symbol(&libs, b"zhpevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpevx_: get_symbol(&libs, b"zhpevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhsein_: get_symbol(&libs, b"zhsein$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhsein_: get_symbol(&libs, b"zhsein$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasq3_: get_symbol(&libs, b"slasq3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasq3_: get_symbol(&libs, b"slasq3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chgeqz_: get_symbol(&libs, b"chgeqz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chgeqz_: get_symbol(&libs, b"chgeqz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasd3_: get_symbol(&libs, b"slasd3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasd3_: get_symbol(&libs, b"slasd3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaebz_: get_symbol(&libs, b"slaebz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaebz_: get_symbol(&libs, b"slaebz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctgsy2_: get_symbol(&libs, b"ctgsy2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctgsy2_: get_symbol(&libs, b"ctgsy2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctgsna_: get_symbol(&libs, b"ctgsna$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctgsna_: get_symbol(&libs, b"ctgsna$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgtrfs_: get_symbol(&libs, b"cgtrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgtrfs_: get_symbol(&libs, b"cgtrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chesvx_: get_symbol(&libs, b"chesvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chesvx_: get_symbol(&libs, b"chesvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cposvx_: get_symbol(&libs, b"cposvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cposvx_: get_symbol(&libs, b"cposvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cstegr_: get_symbol(&libs, b"cstegr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cstegr_: get_symbol(&libs, b"cstegr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            csysvx_: get_symbol(&libs, b"csysvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            csysvx_: get_symbol(&libs, b"csysvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasd3_: get_symbol(&libs, b"dlasd3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasd3_: get_symbol(&libs, b"dlasd3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasq3_: get_symbol(&libs, b"dlasq3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasq3_: get_symbol(&libs, b"dlasq3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaebz_: get_symbol(&libs, b"dlaebz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaebz_: get_symbol(&libs, b"dlaebz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeesx_: get_symbol(&libs, b"dgeesx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeesx_: get_symbol(&libs, b"dgeesx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dhgeqz_: get_symbol(&libs, b"dhgeqz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dhgeqz_: get_symbol(&libs, b"dhgeqz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtgsna_: get_symbol(&libs, b"dtgsna$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtgsna_: get_symbol(&libs, b"dtgsna$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgtrfs_: get_symbol(&libs, b"dgtrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgtrfs_: get_symbol(&libs, b"dgtrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dposvx_: get_symbol(&libs, b"dposvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dposvx_: get_symbol(&libs, b"dposvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dspgvx_: get_symbol(&libs, b"dspgvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dspgvx_: get_symbol(&libs, b"dspgvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dstegr_: get_symbol(&libs, b"dstegr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dstegr_: get_symbol(&libs, b"dstegr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dstevr_: get_symbol(&libs, b"dstevr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dstevr_: get_symbol(&libs, b"dstevr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyevx_: get_symbol(&libs, b"dsyevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyevx_: get_symbol(&libs, b"dsyevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyevx_2stage_: get_symbol(&libs, b"dsyevx_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyevx_2stage_: get_symbol(&libs, b"dsyevx_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsysvx_: get_symbol(&libs, b"dsysvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsysvx_: get_symbol(&libs, b"dsysvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeesx_: get_symbol(&libs, b"sgeesx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeesx_: get_symbol(&libs, b"sgeesx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            shgeqz_: get_symbol(&libs, b"shgeqz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            shgeqz_: get_symbol(&libs, b"shgeqz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stgsna_: get_symbol(&libs, b"stgsna$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stgsna_: get_symbol(&libs, b"stgsna$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgtrfs_: get_symbol(&libs, b"sgtrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgtrfs_: get_symbol(&libs, b"sgtrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sposvx_: get_symbol(&libs, b"sposvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sposvx_: get_symbol(&libs, b"sposvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sspgvx_: get_symbol(&libs, b"sspgvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sspgvx_: get_symbol(&libs, b"sspgvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sstegr_: get_symbol(&libs, b"sstegr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sstegr_: get_symbol(&libs, b"sstegr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sstevr_: get_symbol(&libs, b"sstevr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sstevr_: get_symbol(&libs, b"sstevr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyevx_: get_symbol(&libs, b"ssyevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyevx_: get_symbol(&libs, b"ssyevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyevx_2stage_: get_symbol(&libs, b"ssyevx_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyevx_2stage_: get_symbol(&libs, b"ssyevx_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssysvx_: get_symbol(&libs, b"ssysvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssysvx_: get_symbol(&libs, b"ssysvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhgeqz_: get_symbol(&libs, b"zhgeqz$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhgeqz_: get_symbol(&libs, b"zhgeqz$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztgsy2_: get_symbol(&libs, b"ztgsy2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztgsy2_: get_symbol(&libs, b"ztgsy2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztgsna_: get_symbol(&libs, b"ztgsna$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztgsna_: get_symbol(&libs, b"ztgsna$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgtrfs_: get_symbol(&libs, b"zgtrfs$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgtrfs_: get_symbol(&libs, b"zgtrfs$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhesvx_: get_symbol(&libs, b"zhesvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhesvx_: get_symbol(&libs, b"zhesvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zposvx_: get_symbol(&libs, b"zposvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zposvx_: get_symbol(&libs, b"zposvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zstegr_: get_symbol(&libs, b"zstegr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zstegr_: get_symbol(&libs, b"zstegr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zsysvx_: get_symbol(&libs, b"zsysvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zsysvx_: get_symbol(&libs, b"zsysvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgejsv_: get_symbol(&libs, b"cgejsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgejsv_: get_symbol(&libs, b"cgejsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgges_: get_symbol(&libs, b"cgges$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgges_: get_symbol(&libs, b"cgges$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqz0_: get_symbol(&libs, b"claqz0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqz0_: get_symbol(&libs, b"claqz0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgges3_: get_symbol(&libs, b"cgges3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgges3_: get_symbol(&libs, b"cgges3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claed8_: get_symbol(&libs, b"claed8$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claed8_: get_symbol(&libs, b"claed8$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clar1v_: get_symbol(&libs, b"clar1v$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clar1v_: get_symbol(&libs, b"clar1v$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cstemr_: get_symbol(&libs, b"cstemr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cstemr_: get_symbol(&libs, b"cstemr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cheevx_: get_symbol(&libs, b"cheevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cheevx_: get_symbol(&libs, b"cheevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cheevx_2stage_: get_symbol(&libs, b"cheevx_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cheevx_2stage_: get_symbol(&libs, b"cheevx_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chpgvx_: get_symbol(&libs, b"chpgvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chpgvx_: get_symbol(&libs, b"chpgvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cpbsvx_: get_symbol(&libs, b"cpbsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cpbsvx_: get_symbol(&libs, b"cpbsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgesvdx_: get_symbol(&libs, b"dgesvdx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgesvdx_: get_symbol(&libs, b"dgesvdx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgges_: get_symbol(&libs, b"dgges$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgges_: get_symbol(&libs, b"dgges$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqz0_: get_symbol(&libs, b"dlaqz0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqz0_: get_symbol(&libs, b"dlaqz0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgges3_: get_symbol(&libs, b"dgges3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgges3_: get_symbol(&libs, b"dgges3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlar1v_: get_symbol(&libs, b"dlar1v$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlar1v_: get_symbol(&libs, b"dlar1v$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorcsd2by1_: get_symbol(&libs, b"dorcsd2by1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorcsd2by1_: get_symbol(&libs, b"dorcsd2by1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dpbsvx_: get_symbol(&libs, b"dpbsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dpbsvx_: get_symbol(&libs, b"dpbsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dstemr_: get_symbol(&libs, b"dstemr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dstemr_: get_symbol(&libs, b"dstemr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyevr_: get_symbol(&libs, b"dsyevr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyevr_: get_symbol(&libs, b"dsyevr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsyevr_2stage_: get_symbol(&libs, b"dsyevr_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsyevr_2stage_: get_symbol(&libs, b"dsyevr_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgesvdx_: get_symbol(&libs, b"sgesvdx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgesvdx_: get_symbol(&libs, b"sgesvdx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgges_: get_symbol(&libs, b"sgges$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgges_: get_symbol(&libs, b"sgges$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqz0_: get_symbol(&libs, b"slaqz0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqz0_: get_symbol(&libs, b"slaqz0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgges3_: get_symbol(&libs, b"sgges3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgges3_: get_symbol(&libs, b"sgges3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slar1v_: get_symbol(&libs, b"slar1v$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slar1v_: get_symbol(&libs, b"slar1v$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorcsd2by1_: get_symbol(&libs, b"sorcsd2by1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorcsd2by1_: get_symbol(&libs, b"sorcsd2by1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            spbsvx_: get_symbol(&libs, b"spbsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            spbsvx_: get_symbol(&libs, b"spbsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sstemr_: get_symbol(&libs, b"sstemr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sstemr_: get_symbol(&libs, b"sstemr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyevr_: get_symbol(&libs, b"ssyevr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyevr_: get_symbol(&libs, b"ssyevr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssyevr_2stage_: get_symbol(&libs, b"ssyevr_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssyevr_2stage_: get_symbol(&libs, b"ssyevr_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgejsv_: get_symbol(&libs, b"zgejsv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgejsv_: get_symbol(&libs, b"zgejsv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgges_: get_symbol(&libs, b"zgges$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgges_: get_symbol(&libs, b"zgges$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqz0_: get_symbol(&libs, b"zlaqz0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqz0_: get_symbol(&libs, b"zlaqz0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgges3_: get_symbol(&libs, b"zgges3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgges3_: get_symbol(&libs, b"zgges3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaed8_: get_symbol(&libs, b"zlaed8$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaed8_: get_symbol(&libs, b"zlaed8$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlar1v_: get_symbol(&libs, b"zlar1v$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlar1v_: get_symbol(&libs, b"zlar1v$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zstemr_: get_symbol(&libs, b"zstemr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zstemr_: get_symbol(&libs, b"zstemr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zheevx_: get_symbol(&libs, b"zheevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zheevx_: get_symbol(&libs, b"zheevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zheevx_2stage_: get_symbol(&libs, b"zheevx_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zheevx_2stage_: get_symbol(&libs, b"zheevx_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhpgvx_: get_symbol(&libs, b"zhpgvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhpgvx_: get_symbol(&libs, b"zhpgvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zpbsvx_: get_symbol(&libs, b"zpbsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zpbsvx_: get_symbol(&libs, b"zpbsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeevx_: get_symbol(&libs, b"cgeevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeevx_: get_symbol(&libs, b"cgeevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgesvdq_: get_symbol(&libs, b"cgesvdq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgesvdq_: get_symbol(&libs, b"cgesvdq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgesvdx_: get_symbol(&libs, b"cgesvdx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgesvdx_: get_symbol(&libs, b"cgesvdx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgesvx_: get_symbol(&libs, b"cgesvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgesvx_: get_symbol(&libs, b"cgesvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctgsyl_: get_symbol(&libs, b"ctgsyl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctgsyl_: get_symbol(&libs, b"ctgsyl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgtsvx_: get_symbol(&libs, b"cgtsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgtsvx_: get_symbol(&libs, b"cgtsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claed7_: get_symbol(&libs, b"claed7$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claed7_: get_symbol(&libs, b"claed7$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaed8_: get_symbol(&libs, b"slaed8$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaed8_: get_symbol(&libs, b"slaed8$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaed7_: get_symbol(&libs, b"slaed7$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaed7_: get_symbol(&libs, b"slaed7$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cunbdb_: get_symbol(&libs, b"cunbdb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cunbdb_: get_symbol(&libs, b"cunbdb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgesvdq_: get_symbol(&libs, b"dgesvdq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgesvdq_: get_symbol(&libs, b"dgesvdq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgesvx_: get_symbol(&libs, b"dgesvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgesvx_: get_symbol(&libs, b"dgesvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtgsy2_: get_symbol(&libs, b"dtgsy2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtgsy2_: get_symbol(&libs, b"dtgsy2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtgsyl_: get_symbol(&libs, b"dtgsyl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtgsyl_: get_symbol(&libs, b"dtgsyl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgtsvx_: get_symbol(&libs, b"dgtsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgtsvx_: get_symbol(&libs, b"dgtsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaed8_: get_symbol(&libs, b"dlaed8$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaed8_: get_symbol(&libs, b"dlaed8$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaed7_: get_symbol(&libs, b"dlaed7$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaed7_: get_symbol(&libs, b"dlaed7$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorbdb_: get_symbol(&libs, b"dorbdb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorbdb_: get_symbol(&libs, b"dorbdb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsbevx_: get_symbol(&libs, b"dsbevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsbevx_: get_symbol(&libs, b"dsbevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgesvdq_: get_symbol(&libs, b"sgesvdq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgesvdq_: get_symbol(&libs, b"sgesvdq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgesvx_: get_symbol(&libs, b"sgesvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgesvx_: get_symbol(&libs, b"sgesvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stgsy2_: get_symbol(&libs, b"stgsy2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stgsy2_: get_symbol(&libs, b"stgsy2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stgsyl_: get_symbol(&libs, b"stgsyl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stgsyl_: get_symbol(&libs, b"stgsyl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgtsvx_: get_symbol(&libs, b"sgtsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgtsvx_: get_symbol(&libs, b"sgtsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorbdb_: get_symbol(&libs, b"sorbdb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorbdb_: get_symbol(&libs, b"sorbdb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssbevx_: get_symbol(&libs, b"ssbevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssbevx_: get_symbol(&libs, b"ssbevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeevx_: get_symbol(&libs, b"zgeevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeevx_: get_symbol(&libs, b"zgeevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgesvdq_: get_symbol(&libs, b"zgesvdq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgesvdq_: get_symbol(&libs, b"zgesvdq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgesvdx_: get_symbol(&libs, b"zgesvdx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgesvdx_: get_symbol(&libs, b"zgesvdx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgesvx_: get_symbol(&libs, b"zgesvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgesvx_: get_symbol(&libs, b"zgesvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztgsyl_: get_symbol(&libs, b"ztgsyl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztgsyl_: get_symbol(&libs, b"ztgsyl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgtsvx_: get_symbol(&libs, b"zgtsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgtsvx_: get_symbol(&libs, b"zgtsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaed7_: get_symbol(&libs, b"zlaed7$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaed7_: get_symbol(&libs, b"zlaed7$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zunbdb_: get_symbol(&libs, b"zunbdb$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zunbdb_: get_symbol(&libs, b"zunbdb$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasd2_: get_symbol(&libs, b"slasd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasd2_: get_symbol(&libs, b"slasd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chbevx_: get_symbol(&libs, b"chbevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chbevx_: get_symbol(&libs, b"chbevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cheevr_: get_symbol(&libs, b"cheevr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cheevr_: get_symbol(&libs, b"cheevr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cheevr_2stage_: get_symbol(&libs, b"cheevr_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cheevr_2stage_: get_symbol(&libs, b"cheevr_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cuncsd2by1_: get_symbol(&libs, b"cuncsd2by1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cuncsd2by1_: get_symbol(&libs, b"cuncsd2by1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasd2_: get_symbol(&libs, b"dlasd2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasd2_: get_symbol(&libs, b"dlasd2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeevx_: get_symbol(&libs, b"dgeevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeevx_: get_symbol(&libs, b"dgeevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggsvd_: get_symbol(&libs, b"dggsvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggsvd_: get_symbol(&libs, b"dggsvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsbevx_2stage_: get_symbol(&libs, b"dsbevx_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsbevx_2stage_: get_symbol(&libs, b"dsbevx_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsygvx_: get_symbol(&libs, b"dsygvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsygvx_: get_symbol(&libs, b"dsygvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeevx_: get_symbol(&libs, b"sgeevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeevx_: get_symbol(&libs, b"sgeevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggsvd_: get_symbol(&libs, b"sggsvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggsvd_: get_symbol(&libs, b"sggsvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssbevx_2stage_: get_symbol(&libs, b"ssbevx_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssbevx_2stage_: get_symbol(&libs, b"ssbevx_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssygvx_: get_symbol(&libs, b"ssygvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssygvx_: get_symbol(&libs, b"ssygvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhbevx_: get_symbol(&libs, b"zhbevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhbevx_: get_symbol(&libs, b"zhbevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zheevr_: get_symbol(&libs, b"zheevr$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zheevr_: get_symbol(&libs, b"zheevr$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zheevr_2stage_: get_symbol(&libs, b"zheevr_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zheevr_2stage_: get_symbol(&libs, b"zheevr_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zuncsd2by1_: get_symbol(&libs, b"zuncsd2by1$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zuncsd2by1_: get_symbol(&libs, b"zuncsd2by1$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgbsvx_: get_symbol(&libs, b"cgbsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgbsvx_: get_symbol(&libs, b"cgbsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqr5_: get_symbol(&libs, b"claqr5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqr5_: get_symbol(&libs, b"claqr5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clals0_: get_symbol(&libs, b"clals0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clals0_: get_symbol(&libs, b"clals0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasda_: get_symbol(&libs, b"slasda$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasda_: get_symbol(&libs, b"slasda$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctgsen_: get_symbol(&libs, b"ctgsen$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctgsen_: get_symbol(&libs, b"ctgsen$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggsvd_: get_symbol(&libs, b"cggsvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggsvd_: get_symbol(&libs, b"cggsvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chbevx_2stage_: get_symbol(&libs, b"chbevx_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chbevx_2stage_: get_symbol(&libs, b"chbevx_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chegvx_: get_symbol(&libs, b"chegvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chegvx_: get_symbol(&libs, b"chegvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasda_: get_symbol(&libs, b"dlasda$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasda_: get_symbol(&libs, b"dlasda$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgbsvx_: get_symbol(&libs, b"dgbsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgbsvx_: get_symbol(&libs, b"dgbsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlals0_: get_symbol(&libs, b"dlals0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlals0_: get_symbol(&libs, b"dlals0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggsvp_: get_symbol(&libs, b"dggsvp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggsvp_: get_symbol(&libs, b"dggsvp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggsvd3_: get_symbol(&libs, b"dggsvd3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggsvd3_: get_symbol(&libs, b"dggsvd3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgbsvx_: get_symbol(&libs, b"sgbsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgbsvx_: get_symbol(&libs, b"sgbsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slals0_: get_symbol(&libs, b"slals0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slals0_: get_symbol(&libs, b"slals0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggsvp_: get_symbol(&libs, b"sggsvp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggsvp_: get_symbol(&libs, b"sggsvp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggsvd3_: get_symbol(&libs, b"sggsvd3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggsvd3_: get_symbol(&libs, b"sggsvd3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgbsvx_: get_symbol(&libs, b"zgbsvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgbsvx_: get_symbol(&libs, b"zgbsvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqr5_: get_symbol(&libs, b"zlaqr5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqr5_: get_symbol(&libs, b"zlaqr5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlals0_: get_symbol(&libs, b"zlals0$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlals0_: get_symbol(&libs, b"zlals0$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztgsen_: get_symbol(&libs, b"ztgsen$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztgsen_: get_symbol(&libs, b"ztgsen$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggsvd_: get_symbol(&libs, b"zggsvd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggsvd_: get_symbol(&libs, b"zggsvd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhbevx_2stage_: get_symbol(&libs, b"zhbevx_2stage$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhbevx_2stage_: get_symbol(&libs, b"zhbevx_2stage$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhegvx_: get_symbol(&libs, b"zhegvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhegvx_: get_symbol(&libs, b"zhegvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqr2_: get_symbol(&libs, b"claqr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqr2_: get_symbol(&libs, b"claqr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqr3_: get_symbol(&libs, b"claqr3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqr3_: get_symbol(&libs, b"claqr3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqz3_: get_symbol(&libs, b"claqz3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqz3_: get_symbol(&libs, b"claqz3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggsvp_: get_symbol(&libs, b"cggsvp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggsvp_: get_symbol(&libs, b"cggsvp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ctgsja_: get_symbol(&libs, b"ctgsja$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ctgsja_: get_symbol(&libs, b"ctgsja$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggsvd3_: get_symbol(&libs, b"cggsvd3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggsvd3_: get_symbol(&libs, b"cggsvd3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clarrv_: get_symbol(&libs, b"clarrv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clarrv_: get_symbol(&libs, b"clarrv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarrd_: get_symbol(&libs, b"slarrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarrd_: get_symbol(&libs, b"slarrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarre_: get_symbol(&libs, b"slarre$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarre_: get_symbol(&libs, b"slarre$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqr5_: get_symbol(&libs, b"dlaqr5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqr5_: get_symbol(&libs, b"dlaqr5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtgsen_: get_symbol(&libs, b"dtgsen$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtgsen_: get_symbol(&libs, b"dtgsen$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dtgsja_: get_symbol(&libs, b"dtgsja$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dtgsja_: get_symbol(&libs, b"dtgsja$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggsvp3_: get_symbol(&libs, b"dggsvp3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggsvp3_: get_symbol(&libs, b"dggsvp3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarrd_: get_symbol(&libs, b"dlarrd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarrd_: get_symbol(&libs, b"dlarrd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarre_: get_symbol(&libs, b"dlarre$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarre_: get_symbol(&libs, b"dlarre$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlarrv_: get_symbol(&libs, b"dlarrv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlarrv_: get_symbol(&libs, b"dlarrv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dsbgvx_: get_symbol(&libs, b"dsbgvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dsbgvx_: get_symbol(&libs, b"dsbgvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqr5_: get_symbol(&libs, b"slaqr5$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqr5_: get_symbol(&libs, b"slaqr5$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stgsen_: get_symbol(&libs, b"stgsen$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stgsen_: get_symbol(&libs, b"stgsen$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            stgsja_: get_symbol(&libs, b"stgsja$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            stgsja_: get_symbol(&libs, b"stgsja$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggsvp3_: get_symbol(&libs, b"sggsvp3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggsvp3_: get_symbol(&libs, b"sggsvp3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slarrv_: get_symbol(&libs, b"slarrv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slarrv_: get_symbol(&libs, b"slarrv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ssbgvx_: get_symbol(&libs, b"ssbgvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ssbgvx_: get_symbol(&libs, b"ssbgvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqr2_: get_symbol(&libs, b"zlaqr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqr2_: get_symbol(&libs, b"zlaqr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqr3_: get_symbol(&libs, b"zlaqr3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqr3_: get_symbol(&libs, b"zlaqr3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqz3_: get_symbol(&libs, b"zlaqz3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqz3_: get_symbol(&libs, b"zlaqz3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggsvp_: get_symbol(&libs, b"zggsvp$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggsvp_: get_symbol(&libs, b"zggsvp$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            ztgsja_: get_symbol(&libs, b"ztgsja$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            ztgsja_: get_symbol(&libs, b"ztgsja$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggsvd3_: get_symbol(&libs, b"zggsvd3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggsvd3_: get_symbol(&libs, b"zggsvd3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlarrv_: get_symbol(&libs, b"zlarrv$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlarrv_: get_symbol(&libs, b"zlarrv$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            clalsa_: get_symbol(&libs, b"clalsa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            clalsa_: get_symbol(&libs, b"clalsa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasd6_: get_symbol(&libs, b"slasd6$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasd6_: get_symbol(&libs, b"slasd6$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggesx_: get_symbol(&libs, b"cggesx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggesx_: get_symbol(&libs, b"cggesx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggsvp3_: get_symbol(&libs, b"cggsvp3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggsvp3_: get_symbol(&libs, b"cggsvp3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            chbgvx_: get_symbol(&libs, b"chbgvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            chbgvx_: get_symbol(&libs, b"chbgvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasd6_: get_symbol(&libs, b"dlasd6$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasd6_: get_symbol(&libs, b"dlasd6$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqr2_: get_symbol(&libs, b"dlaqr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqr2_: get_symbol(&libs, b"dlaqr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqr3_: get_symbol(&libs, b"dlaqr3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqr3_: get_symbol(&libs, b"dlaqr3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlalsa_: get_symbol(&libs, b"dlalsa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlalsa_: get_symbol(&libs, b"dlalsa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqz4_: get_symbol(&libs, b"dlaqz4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqz4_: get_symbol(&libs, b"dlaqz4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggesx_: get_symbol(&libs, b"dggesx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggesx_: get_symbol(&libs, b"dggesx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqr2_: get_symbol(&libs, b"slaqr2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqr2_: get_symbol(&libs, b"slaqr2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqr3_: get_symbol(&libs, b"slaqr3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqr3_: get_symbol(&libs, b"slaqr3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slalsa_: get_symbol(&libs, b"slalsa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slalsa_: get_symbol(&libs, b"slalsa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqz4_: get_symbol(&libs, b"slaqz4$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqz4_: get_symbol(&libs, b"slaqz4$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggesx_: get_symbol(&libs, b"sggesx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggesx_: get_symbol(&libs, b"sggesx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlalsa_: get_symbol(&libs, b"zlalsa$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlalsa_: get_symbol(&libs, b"zlalsa$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggesx_: get_symbol(&libs, b"zggesx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggesx_: get_symbol(&libs, b"zggesx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggsvp3_: get_symbol(&libs, b"zggsvp3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggsvp3_: get_symbol(&libs, b"zggsvp3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zhbgvx_: get_symbol(&libs, b"zhbgvx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zhbgvx_: get_symbol(&libs, b"zhbgvx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slasd7_: get_symbol(&libs, b"slasd7$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slasd7_: get_symbol(&libs, b"slasd7$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlasd7_: get_symbol(&libs, b"dlasd7$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlasd7_: get_symbol(&libs, b"dlasd7$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqz2_: get_symbol(&libs, b"claqz2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqz2_: get_symbol(&libs, b"claqz2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqz3_: get_symbol(&libs, b"dlaqz3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqz3_: get_symbol(&libs, b"dlaqz3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqz3_: get_symbol(&libs, b"slaqz3$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqz3_: get_symbol(&libs, b"slaqz3$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqz2_: get_symbol(&libs, b"zlaqz2$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqz2_: get_symbol(&libs, b"zlaqz2$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cbbcsd_: get_symbol(&libs, b"cbbcsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cbbcsd_: get_symbol(&libs, b"cbbcsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cggevx_: get_symbol(&libs, b"cggevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cggevx_: get_symbol(&libs, b"cggevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dbbcsd_: get_symbol(&libs, b"dbbcsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dbbcsd_: get_symbol(&libs, b"dbbcsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dggevx_: get_symbol(&libs, b"dggevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dggevx_: get_symbol(&libs, b"dggevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sbbcsd_: get_symbol(&libs, b"sbbcsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sbbcsd_: get_symbol(&libs, b"sbbcsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sggevx_: get_symbol(&libs, b"sggevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sggevx_: get_symbol(&libs, b"sggevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zbbcsd_: get_symbol(&libs, b"zbbcsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zbbcsd_: get_symbol(&libs, b"zbbcsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zggevx_: get_symbol(&libs, b"zggevx$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zggevx_: get_symbol(&libs, b"zggevx$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dorcsd_: get_symbol(&libs, b"dorcsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dorcsd_: get_symbol(&libs, b"dorcsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sorcsd_: get_symbol(&libs, b"sorcsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sorcsd_: get_symbol(&libs, b"sorcsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cuncsd_: get_symbol(&libs, b"cuncsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cuncsd_: get_symbol(&libs, b"cuncsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zuncsd_: get_symbol(&libs, b"zuncsd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zuncsd_: get_symbol(&libs, b"zuncsd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgedmd_: get_symbol(&libs, b"cgedmd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgedmd_: get_symbol(&libs, b"cgedmd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgedmd_: get_symbol(&libs, b"zgedmd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgedmd_: get_symbol(&libs, b"zgedmd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgedmd_: get_symbol(&libs, b"dgedmd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgedmd_: get_symbol(&libs, b"dgedmd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgedmd_: get_symbol(&libs, b"sgedmd$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgedmd_: get_symbol(&libs, b"sgedmd$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgedmdq_: get_symbol(&libs, b"dgedmdq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgedmdq_: get_symbol(&libs, b"dgedmdq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgedmdq_: get_symbol(&libs, b"sgedmdq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgedmdq_: get_symbol(&libs, b"sgedmdq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgedmdq_: get_symbol(&libs, b"cgedmdq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgedmdq_: get_symbol(&libs, b"cgedmdq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgedmdq_: get_symbol(&libs, b"zgedmdq$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgedmdq_: get_symbol(&libs, b"zgedmdq$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqp2rk_: get_symbol(&libs, b"claqp2rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqp2rk_: get_symbol(&libs, b"claqp2rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqp2rk_: get_symbol(&libs, b"slaqp2rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqp2rk_: get_symbol(&libs, b"slaqp2rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqp2rk_: get_symbol(&libs, b"dlaqp2rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqp2rk_: get_symbol(&libs, b"dlaqp2rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqp2rk_: get_symbol(&libs, b"zlaqp2rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqp2rk_: get_symbol(&libs, b"zlaqp2rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            slaqp3rk_: get_symbol(&libs, b"slaqp3rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            slaqp3rk_: get_symbol(&libs, b"slaqp3rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dlaqp3rk_: get_symbol(&libs, b"dlaqp3rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dlaqp3rk_: get_symbol(&libs, b"dlaqp3rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            claqp3rk_: get_symbol(&libs, b"claqp3rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            claqp3rk_: get_symbol(&libs, b"claqp3rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zlaqp3rk_: get_symbol(&libs, b"zlaqp3rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zlaqp3rk_: get_symbol(&libs, b"zlaqp3rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            cgeqp3rk_: get_symbol(&libs, b"cgeqp3rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            cgeqp3rk_: get_symbol(&libs, b"cgeqp3rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            sgeqp3rk_: get_symbol(&libs, b"sgeqp3rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            sgeqp3rk_: get_symbol(&libs, b"sgeqp3rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            dgeqp3rk_: get_symbol(&libs, b"dgeqp3rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            dgeqp3rk_: get_symbol(&libs, b"dgeqp3rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zgeqp3rk_: get_symbol(&libs, b"zgeqp3rk$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zgeqp3rk_: get_symbol(&libs, b"zgeqp3rk$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            crscl_: get_symbol(&libs, b"crscl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            crscl_: get_symbol(&libs, b"crscl$NEWLAPACK\0").map(|sym| *sym),
            #[cfg(feature = "ilp64")]
            zrscl_: get_symbol(&libs, b"zrscl$NEWLAPACK$ILP64\0").map(|sym| *sym),
            #[cfg(not(feature = "ilp64"))]
            zrscl_: get_symbol(&libs, b"zrscl$NEWLAPACK\0").map(|sym| *sym),
        };
        result.__libraries = libs;
        result.__libraries_path = libs_path;
        result
    }
}
