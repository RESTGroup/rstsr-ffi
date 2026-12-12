use crate::ast_ops::{
    assert_no_top_level_item, remove_consts_matching, remove_enums, remove_type_alias,
    strip_core_prefixes,
};
use crate::bindgen_run::{reset_scratch_from_headers, run_bindgen, BindgenSpec};
use crate::crates::RunCtx;
use crate::dyload::{
    finalize_crate_modules, write_owned_module, write_shared_module, FfiContentInput, LoaderConfig,
    Probes,
};
use anyhow::{ensure, Result};
use std::collections::BTreeMap;
use std::fs;

const AOCL_FLAME_HINTS: &[&str] = &[
    "- if your AOCL's `libflame.so` depends on `libaoclutils.so` (5.3 and later ship it), the directory holding it (e.g. `gcc/MT/lib_LP64`) must be on the loader path (`LD_LIBRARY_PATH`), even when `RSTSR_DYLOAD_AOCL_FLAME` points directly to `libflame.so`.",
];

const LOADER_BLIS: LoaderConfig = LoaderConfig {
    lib_name: "AOCL_BLIS",
    show: "AOCL Multi-threaded BLIS",
    link: "blis-mt",
    variants: &[],
    probes: Probes::Unconditional(&["bli_thread_set_num_threads", "dgemm_", "cblas_dgemm"]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: true,
    versioned: false,
    extra_candidates: None,
};

const LOADER_FLAME: LoaderConfig = LoaderConfig {
    lib_name: "AOCL_FLAME",
    show: "AOCL FLAME",
    link: "flame",
    variants: &[],
    probes: Probes::Unconditional(&["FLA_Check_num_threads", "dsyevd_"]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: true,
    versioned: false,
    extra_candidates: None,
};

const LOADER_LAPACK: LoaderConfig = LoaderConfig {
    lib_name: "AOCL_FLAME",
    show: "AOCL FLAME (lapack)",
    link: "flame",
    variants: &[],
    probes: Probes::Unconditional(&["dsyevd_"]),
    env: &[],
    hints: AOCL_FLAME_HINTS,
    keep_all: true,
    plain: true,
    versioned: false,
    extra_candidates: None,
};

const LOADER_LAPACKE: LoaderConfig = LoaderConfig {
    lib_name: "AOCL_FLAME",
    show: "AOCL FLAME (lapacke)",
    link: "flame",
    variants: &[],
    probes: Probes::Unconditional(&["LAPACKE_dsyevd"]),
    env: &[],
    hints: AOCL_FLAME_HINTS,
    keep_all: true,
    plain: true,
    versioned: false,
    extra_candidates: None,
};

pub fn run(ctx: &RunCtx<'_>) -> Result<()> {
    let crate_dir = ctx.repo_root.join("rstsr-aocl-ffi");
    let header_dir = crate_dir.join("header");
    let scratch = ctx.scratch_base.join("rstsr-aocl-ffi");

    reset_scratch_from_headers(&header_dir, &scratch)?;

    // 1. BLIS
    {
        let h = fs::read_to_string(scratch.join("blis.h"))?.replace("#include <omp.h>", "");
        let parse_h = scratch.join("blis_rstsr.h");
        fs::write(&parse_h, h)?;

        let mut raw = run_bindgen(&BindgenSpec {
            header: &parse_h,
            allowlist_file: "blis_rstsr.h",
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
            "blis",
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

    // 2. FLAME
    {
        let h = fs::read_to_string(scratch.join("FLAME.h"))?
            .replace("#include <omp.h>", "#include \"omp.h\"")
            .replace("#include <immintrin.h>", "");
        ensure!(!h.contains("#include <immintrin.h>"), "immintrin.h still present");
        let parse_h = scratch.join("FLAME_rstsr.h");
        fs::write(&parse_h, h)?;

        let mut raw = run_bindgen(&BindgenSpec {
            header: &parse_h,
            allowlist_file: "FLAME_rstsr.h",
            rust_enums: true,
            clang_args: &[],
        })?;
        strip_core_prefixes(&mut raw.ast);
        remove_type_alias(&mut raw.ast, "integer", false)?;
        remove_type_alias(&mut raw.ast, "uinteger", false)?;
        assert_no_top_level_item(&raw.ast, "local integer/uinteger alias", |n| {
            n == "integer" || n == "uinteger"
        })?;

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

    // 3. Shared LAPACK / LAPACKE
    write_shared_module(&scratch, "lapack", &LOADER_LAPACK)?;
    write_shared_module(&scratch, "lapacke", &LOADER_LAPACKE)?;

    let modules = ["blis", "flame", "lapack", "lapacke"];
    let mut shared = BTreeMap::new();
    shared.insert("lapack", "../../../rstsr-lapack-ffi/src/lapack/ffi_content.rs".to_string());
    shared.insert("lapacke", "../../../rstsr-lapack-ffi/src/lapacke/ffi_content.rs".to_string());

    finalize_crate_modules(ctx, "rstsr-aocl-ffi", &scratch, &modules, &shared)
}
