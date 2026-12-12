use crate::ast_ops::{
    remove_enums, remove_self_use_rename, remove_type_alias, rename_ident_required,
    rewrite_bindgen_complex_and_f16, strip_core_prefixes,
};
use crate::bindgen_run::{reset_scratch_from_headers, run_bindgen, BindgenSpec};
use crate::crates::RunCtx;
use crate::dyload::{
    finalize_crate_modules, write_owned_module, write_shared_module, FfiContentInput, LoaderConfig,
    Probes,
};
use anyhow::Result;
use std::collections::BTreeMap;
use std::fs;

const KBLAS_EXTRA: &str = r#"        candidates.push(format!("{DLL_PREFIX}kblas{DLL_SUFFIX}"));"#;
const KSERVICE_EXTRA: &str =
    r#"        candidates.push(format!("{DLL_PREFIX}kservice{DLL_SUFFIX}"));"#;

const LOADER_BLAS: LoaderConfig = LoaderConfig {
    lib_name: "KML_BLAS",
    show: "KML BLAS (either in kblas or klapack_full)",
    link: "klapack_full",
    variants: &[],
    probes: Probes::Unconditional(&["dgemm_"]),
    env: &["RSTSR_DYLOAD_KML"],
    hints: &[],
    keep_all: true,
    plain: true,
    versioned: false,
    extra_candidates: Some(KBLAS_EXTRA),
};

const LOADER_LAPACK: LoaderConfig = LoaderConfig {
    lib_name: "KML_LAPACK",
    show: "KML LAPACK (should be built to klapack_full)",
    link: "klapack_full",
    variants: &[],
    probes: Probes::Unconditional(&["dsyevd_", "dsygvd_"]),
    env: &["RSTSR_DYLOAD_KML"],
    hints: &[],
    keep_all: true,
    plain: true,
    versioned: false,
    extra_candidates: None,
};

const LOADER_KBLAS: LoaderConfig = LoaderConfig {
    lib_name: "KML_KBLAS",
    show: "KML KBLAS (CBLAS within)",
    link: "klapack_full",
    variants: &[],
    probes: Probes::Unconditional(&["BlasSetNumThreads", "cblas_dgemm"]),
    env: &["RSTSR_DYLOAD_KML"],
    hints: &[],
    keep_all: true,
    plain: true,
    versioned: false,
    extra_candidates: Some(KBLAS_EXTRA),
};

const LOADER_SERVICE: LoaderConfig = LoaderConfig {
    lib_name: "KML_SERVICE",
    show: "KML service",
    link: "klapack_full",
    variants: &[],
    probes: Probes::Unconditional(&["KmlSetNumThreads"]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: true,
    versioned: false,
    extra_candidates: Some(KSERVICE_EXTRA),
};

pub fn run(ctx: &RunCtx<'_>) -> Result<()> {
    let crate_dir = ctx.repo_root.join("rstsr-kml-ffi");
    let header_dir = crate_dir.join("header");
    let scratch = ctx.scratch_base.join("rstsr-kml-ffi");

    reset_scratch_from_headers(&header_dir, &scratch)?;

    // 1. KBLAS
    {
        let h = fs::read_to_string(scratch.join("kblas.h"))?.replace("__fp16", "_Float16");
        let parse_h = scratch.join("kblas_rstsr.h");
        fs::write(&parse_h, h)?;

        let mut raw = run_bindgen(&BindgenSpec {
            header: &parse_h,
            allowlist_file: "kblas_rstsr.h",
            rust_enums: true,
            clang_args: &[],
        })?;
        strip_core_prefixes(&mut raw.ast);
        rewrite_bindgen_complex_and_f16(&mut raw.ast)?;
        remove_self_use_rename(&mut raw.ast, "CBLAS_LAYOUT", "CBLAS_ORDER", false)?;
        remove_self_use_rename(&mut raw.ast, "CBLAS_ORDER", "CBLAS_LAYOUT", false)?;
        remove_enums(
            &mut raw.ast,
            &[
                "CBLAS_LAYOUT",
                "CBLAS_ORDER",
                "CBLAS_TRANSPOSE",
                "CBLAS_UPLO",
                "CBLAS_DIAG",
                "CBLAS_SIDE",
            ],
            false,
        )?;
        remove_type_alias(&mut raw.ast, "BLASINT", false)?;
        rename_ident_required(&mut raw.ast, "BLASINT", "blas_int")?;

        write_owned_module(
            &scratch,
            "kblas",
            &FfiContentInput {
                preamble: "pub use crate::kml_types::*;".to_string(),
                provenance_comment: raw.provenance_comment,
                ast: raw.ast,
                extra_ast: None,
                epilogue: String::new(),
                trailing_ast: None,
            },
            &LOADER_KBLAS,
        )?;
    }

    // 2. SERVICE (intentionally keeps `::core::ffi::` as in the committed
    //    output)
    {
        let raw = run_bindgen(&BindgenSpec {
            header: &scratch.join("kml_service.h"),
            allowlist_file: "kml_service.h",
            rust_enums: true,
            clang_args: &[],
        })?;

        write_owned_module(
            &scratch,
            "service",
            &FfiContentInput {
                preamble: String::new(),
                provenance_comment: raw.provenance_comment,
                ast: raw.ast,
                extra_ast: None,
                epilogue: String::new(),
                trailing_ast: None,
            },
            &LOADER_SERVICE,
        )?;
    }

    // 3. Shared BLAS / LAPACK
    write_shared_module(&scratch, "blas", &LOADER_BLAS)?;
    write_shared_module(&scratch, "lapack", &LOADER_LAPACK)?;

    let modules = ["blas", "lapack", "kblas", "service"];
    let mut shared = BTreeMap::new();
    shared.insert("blas", "../../../rstsr-lapack-ffi/src/blas/ffi_content.rs".to_string());
    shared.insert("lapack", "../../../rstsr-lapack-ffi/src/lapack/ffi_content.rs".to_string());

    finalize_crate_modules(ctx, "rstsr-kml-ffi", &scratch, &modules, &shared)
}
