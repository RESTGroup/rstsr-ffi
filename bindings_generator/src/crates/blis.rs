use crate::ast_ops::{
    remove_consts_matching, remove_enums, remove_type_alias, strip_core_prefixes,
};
use crate::bindgen_run::{reset_scratch_from_headers, run_bindgen, BindgenSpec};
use crate::crates::RunCtx;
use crate::dyload::{
    finalize_crate_modules, write_owned_module, write_shared_module, FfiContentInput, LoaderConfig,
    Probes,
};
use anyhow::Result;
use std::collections::BTreeMap;

const BLIS_EXTRA: &str = "\
        // AOCL-BLIS convention; loading an AOCL BLIS through this crate is
        // allowed but unsupported, as AOCL is not BLIS.
        candidates.extend([
            format!(\"{DLL_PREFIX}blis-mt{DLL_SUFFIX}\"),
            format!(\"{DLL_PREFIX}blis_mt{DLL_SUFFIX}\"),
        ]);";

const LOADER_BLIS: LoaderConfig = LoaderConfig {
    lib_name: "BLIS",
    show: "BLIS",
    link: "blis",
    variants: &["blis"],
    probes: Probes::Unconditional(&["bli_thread_set_num_threads", "dgemm_", "cblas_dgemm"]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: false,
    versioned: false,
    extra_candidates: Some(BLIS_EXTRA),
};

const LOADER_FLAME: LoaderConfig = LoaderConfig {
    lib_name: "FLAME",
    show: "FLAME",
    link: "flame",
    variants: &["flame"],
    probes: Probes::Unconditional(&["FLA_Check_num_threads"]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: false,
    versioned: false,
    extra_candidates: None,
};

const LOADER_LAPACK: LoaderConfig = LoaderConfig {
    lib_name: "FLAME",
    show: "FLAME",
    link: "flame",
    variants: &["flame"],
    probes: Probes::Unconditional(&["dsyevd_"]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: false,
    versioned: false,
    extra_candidates: None,
};

pub fn run(ctx: &RunCtx<'_>) -> Result<()> {
    let crate_dir = ctx.repo_root.join("rstsr-blis-ffi");
    let header_dir = crate_dir.join("header");
    let scratch = ctx.scratch_base.join("rstsr-blis-ffi");

    reset_scratch_from_headers(&header_dir, &scratch)?;

    // 1. blis_x86_64
    {
        let mut raw = run_bindgen(&BindgenSpec {
            header: &scratch.join("blis.h"),
            allowlist_file: "blis.h",
            rust_enums: true,
            clang_args: &[],
        })?;
        remove_consts_matching(&mut raw.ast, |n| {
            n.contains("BLIS_INT_TYPE_SIZE") || n.contains("BLIS_BLAS_INT_TYPE_SIZE")
        });
        remove_type_alias(&mut raw.ast, "f77_int", false)?;
        strip_core_prefixes(&mut raw.ast);
        remove_enums(
            &mut raw.ast,
            &[
                "CBLAS_LAYOUT",
                "CBLAS_TRANSPOSE",
                "CBLAS_UPLO",
                "CBLAS_DIAG",
                "CBLAS_SIDE",
                "CBLAS_ORDER",
            ],
            false,
        )?;

        write_owned_module(
            &scratch,
            "blis_x86_64",
            &FfiContentInput {
                preamble: "pub use crate::blis_types::*;".to_string(),
                provenance_comment: raw.provenance_comment,
                ast: raw.ast,
                extra_ast: None,
                epilogue: String::new(),
                trailing_ast: None,
            },
            &LOADER_BLIS,
        )?;
    }

    // 2. flame
    {
        let mut raw = run_bindgen(&BindgenSpec {
            header: &scratch.join("FLAME.h"),
            allowlist_file: "FLAME.h",
            rust_enums: true,
            clang_args: &[],
        })?;
        strip_core_prefixes(&mut raw.ast);

        write_owned_module(
            &scratch,
            "flame",
            &FfiContentInput {
                preamble: "pub(crate) use crate::blis_types::*;".to_string(),
                provenance_comment: raw.provenance_comment,
                ast: raw.ast,
                extra_ast: None,
                epilogue: String::new(),
                trailing_ast: None,
            },
            &LOADER_FLAME,
        )?;
    }

    // 3. Shared lapack
    write_shared_module(&scratch, "lapack", &LOADER_LAPACK)?;

    let modules = ["blis_x86_64", "flame", "lapack"];
    let mut shared = BTreeMap::new();
    shared.insert("lapack", "../../../rstsr-lapack-ffi/src/lapack/ffi_content.rs".to_string());

    finalize_crate_modules(ctx, "rstsr-blis-ffi", &scratch, &modules, &shared)
}
