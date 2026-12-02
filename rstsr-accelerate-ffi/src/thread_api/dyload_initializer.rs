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
            BLASSetThreading: get_symbol(&libs, b"BLASSetThreading\0").map(|sym| *sym),
            BLASGetThreading: get_symbol(&libs, b"BLASGetThreading\0").map(|sym| *sym),
        };
        result.__libraries = libs;
        result.__libraries_path = libs_path;
        result
    }
}
