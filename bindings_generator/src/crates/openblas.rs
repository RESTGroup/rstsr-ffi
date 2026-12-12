use crate::ast_ops::{
    add_attr_to_named_items_exact, assert_no_ident_anywhere, assert_no_top_level_item,
    remove_enums, remove_self_use_rename, remove_type_alias, rename_ident_required,
    strip_core_prefixes,
};
use crate::bindgen_run::{replace_required, reset_scratch_from_headers, run_bindgen, BindgenSpec};
use crate::crates::RunCtx;
use crate::dyload::{
    finalize_crate_modules, write_owned_module, write_shared_module, FfiContentInput, LoaderConfig,
    Probes,
};
use anyhow::{ensure, Result};
use regex::Regex;
use std::collections::BTreeMap;
use std::fs;
use syn::parse_quote;

const PREAMBLE_BASE: &str = "pub(crate) use core::ffi::*;\npub use rstsr_cblas_base::*;";

const XDOUBLE_DEFS: &str = r#"pub(crate) use core::ffi::*;
pub use rstsr_cblas_base::*;

#[cfg(all(feature = "quad_precision", not(feature = "ex_precision")))]
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct xdouble {
    pub x: [c_ulong; 2usize],
}
#[cfg(all(feature = "ex_precision", not(feature = "quad_precision")))]
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct xdouble {
    pub x: u128,
}
#[cfg(all(not(feature = "quad_precision"), not(feature = "ex_precision")))]
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct xdouble {
    pub x: f64,
}
// This is a workaround for cargo feature conflict
#[cfg(all(feature = "quad_precision", feature = "ex_precision"))]
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct xdouble {
    pub _phantom: (),
}"#;

const OMP_EXTRA: &str = r#"
extern "C" {
    pub fn omp_set_num_threads(arg1: c_int);
    pub fn omp_get_max_threads() -> c_int;
}
"#;

// Parse-only shim: macOS's <sched.h> has no glibc `cpu_set_t`; mirror its
// 64-bit layout so the Linux affinity declarations parse identically.
const LINUX_SCHED_PARSE_BLOCK: &str = r#"#if defined(__APPLE__)
typedef unsigned long __cpu_mask;
typedef struct { __cpu_mask __bits[1024 / (8 * sizeof(__cpu_mask))]; } cpu_set_t;
#else
#include <sched.h>
#endif"#;

const fn openblas_loader(probe: &'static [&'static str]) -> LoaderConfig {
    LoaderConfig {
        lib_name: "OPENBLAS",
        show: "OpenBLAS",
        link: "openblas",
        variants: &["openblas"],
        probes: Probes::Unconditional(probe),
        env: &[],
        hints: &[],
        keep_all: false,
        plain: false,
        versioned: true,
        extra_candidates: None,
    }
}

const LOADER_BLAS: LoaderConfig = openblas_loader(&["dgemm_"]);
const LOADER_CBLAS: LoaderConfig = openblas_loader(&["openblas_get_config"]);
const LOADER_LAPACK: LoaderConfig = openblas_loader(&["dsyevd_"]);
const LOADER_LAPACKE: LoaderConfig = openblas_loader(&["LAPACKE_dsyevd"]);

pub fn run(ctx: &RunCtx<'_>) -> Result<()> {
    let crate_dir = ctx.repo_root.join("rstsr-openblas-ffi");
    let header_dir = crate_dir.join("header");
    let scratch = ctx.scratch_base.join("rstsr-openblas-ffi");

    reset_scratch_from_headers(&header_dir, &scratch)?;

    // Preprocess openblas_config_template.h -> common_parse.h
    {
        let h = fs::read_to_string(scratch.join("openblas_config_template.h"))?;
        let h = replace_required(&h, "#define xdouble double", "typedef double xdouble;")?;
        let h = replace_required(&h, "#include <sched.h>", LINUX_SCHED_PARSE_BLOCK)?;
        let h = format!("#define OPENBLAS_NEEDBUNDERSCORE\n{h}");
        fs::write(scratch.join("common_parse.h"), h)?;
    }

    // 1. BLAS (common_interface.h)
    {
        let h = fs::read_to_string(scratch.join("common_interface.h"))?;
        let parse_h = scratch.join("common_interface_parse.h");
        fs::write(&parse_h, format!("\n#include \"common_parse.h\"\n{h}"))?;

        let mut raw = run_bindgen(&BindgenSpec {
            header: &parse_h,
            allowlist_file: "common_interface_parse.h",
            rust_enums: true,
            clang_args: &["-DFORCE_OPENBLAS_COMPLEX_STRUCT=1"],
        })?;
        rename_ident_required(&mut raw.ast, "blasint", "blas_int")?;
        remove_type_alias(&mut raw.ast, "xdouble", true)?;
        assert_no_top_level_item(&raw.ast, "local xdouble type alias", |n| n == "xdouble")?;
        remove_type_alias(&mut raw.ast, "blas_int", true)?;
        assert_no_top_level_item(&raw.ast, "local blas_int type alias", |n| {
            n == "blas_int" || n == "F77_INT"
        })?;
        strip_core_prefixes(&mut raw.ast);

        write_owned_module(
            &scratch,
            "blas",
            &FfiContentInput {
                preamble: XDOUBLE_DEFS.to_string(),
                provenance_comment: raw.provenance_comment,
                ast: raw.ast,
                extra_ast: None,
                epilogue: String::new(),
                trailing_ast: None,
            },
            &LOADER_BLAS,
        )?;
    }

    // 2. CBLAS
    {
        let h = fs::read_to_string(scratch.join("cblas.h"))?;
        let h = replace_required(&h, "#include \"common.h\"", "#include \"common_parse.h\"")?;
        let re = Regex::new(r"#ifdef\s+OPENBLAS_OS_LINUX\b")?;
        ensure!(re.is_match(&h), "OPENBLAS_OS_LINUX block not found in cblas.h");
        let parse_h = scratch.join("cblas_parse.h");
        fs::write(&parse_h, format!("#define OPENBLAS_OS_LINUX\n{h}"))?;

        let mut raw = run_bindgen(&BindgenSpec {
            header: &parse_h,
            allowlist_file: "cblas_parse.h",
            rust_enums: true,
            clang_args: &["-DFORCE_OPENBLAS_COMPLEX_STRUCT=1"],
        })?;
        rename_ident_required(&mut raw.ast, "blasint", "blas_int")?;
        assert_no_ident_anywhere(&mut raw.ast, "injected OPENBLAS_OS_LINUX macro leak", |n| {
            n.contains("OPENBLAS_OS_LINUX")
        })?;
        remove_type_alias(&mut raw.ast, "blas_int", true)?;
        assert_no_top_level_item(&raw.ast, "local blas_int type alias", |n| {
            n == "blas_int" || n == "CBLAS_INT"
        })?;
        remove_self_use_rename(&mut raw.ast, "CBLAS_ORDER", "CBLAS_LAYOUT", true)?;
        remove_enums(
            &mut raw.ast,
            &["CBLAS_TRANSPOSE", "CBLAS_UPLO", "CBLAS_DIAG", "CBLAS_SIDE", "CBLAS_ORDER"],
            true,
        )?;
        assert_no_top_level_item(&raw.ast, "local CBLAS enum definition", |n| {
            matches!(
                n,
                "CBLAS_LAYOUT"
                    | "CBLAS_TRANSPOSE"
                    | "CBLAS_UPLO"
                    | "CBLAS_DIAG"
                    | "CBLAS_SIDE"
                    | "CBLAS_ORDER"
            )
        })?;
        assert_no_ident_anywhere(&mut raw.ast, "CBLAS_LAYOUT alias", |n| n == "CBLAS_LAYOUT")?;

        add_attr_to_named_items_exact(
            &mut raw.ast,
            &["openblas_setaffinity", "openblas_getaffinity", "cpu_set_t", "__cpu_mask"],
            parse_quote!(#[cfg(target_os = "linux")]),
        )?;
        strip_core_prefixes(&mut raw.ast);

        let extra_ast = syn::parse_file(OMP_EXTRA)?;
        write_owned_module(
            &scratch,
            "cblas",
            &FfiContentInput {
                preamble: PREAMBLE_BASE.to_string(),
                provenance_comment: raw.provenance_comment,
                ast: raw.ast,
                extra_ast: Some(extra_ast),
                epilogue: String::new(),
                trailing_ast: None,
            },
            &LOADER_CBLAS,
        )?;
    }

    // 3. Shared LAPACK / LAPACKE
    write_shared_module(&scratch, "lapack", &LOADER_LAPACK)?;
    write_shared_module(&scratch, "lapacke", &LOADER_LAPACKE)?;

    let modules = ["blas", "cblas", "lapack", "lapacke"];
    let mut shared = BTreeMap::new();
    shared.insert("lapack", "../../../rstsr-lapack-ffi/src/lapack/ffi_content.rs".to_string());
    shared.insert("lapacke", "../../../rstsr-lapack-ffi/src/lapacke/ffi_content.rs".to_string());

    finalize_crate_modules(ctx, "rstsr-openblas-ffi", &scratch, &modules, &shared)
}
