use crate::ast_ops::{
    assert_accelerate_counts, assert_no_ident_anywhere, assert_no_top_level_item, remove_enums,
    remove_type_alias, rename_ident_required, rewrite_accelerate_ilp64_link_names,
    strip_core_prefixes,
};
use crate::bindgen_run::{reset_scratch_from_headers, run_bindgen, BindgenSpec};
use crate::crates::RunCtx;
use crate::dyload::{
    finalize_crate_modules, write_owned_module, FfiContentInput, LoaderConfig, Probes,
};
use anyhow::{bail, ensure, Context, Result};
use std::collections::BTreeMap;
use std::process::Command;
use syn::Item;

const PREAMBLE: &str = "pub(crate) use core::ffi::*;\npub use rstsr_cblas_base::*;";

const FRAMEWORK_CANDIDATES: &str = r#"        candidates.extend(
            [
                "/System/Library/Frameworks/Accelerate.framework/Versions/A/Accelerate",
                "/System/Library/Frameworks/Accelerate.framework/Versions/Current/Accelerate",
                "/System/Library/Frameworks/Accelerate.framework/Accelerate",
                "/System/Library/Frameworks/Accelerate.framework/Frameworks/vecLib.framework/vecLib",
                "/System/Library/Frameworks/Accelerate.framework/Frameworks/vecLib.framework/Versions/A/vecLib",
            ]
            .map(|s| s.to_string()),
        );"#;

const CBLAS_ENUMS: &[&str] =
    &["CBLAS_TRANSPOSE", "CBLAS_UPLO", "CBLAS_DIAG", "CBLAS_SIDE", "CBLAS_ORDER"];

const LOADER_BLAS: LoaderConfig = LoaderConfig {
    lib_name: "ACCELERATE",
    show: "Accelerate",
    link: "Accelerate",
    variants: &[],
    probes: Probes::Conditional(&[
        ("not(feature = \"ilp64\")", &["dgemm$NEWLAPACK"]),
        ("feature = \"ilp64\"", &["dgemm$NEWLAPACK$ILP64"]),
    ]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: false,
    versioned: false,
    extra_candidates: Some(FRAMEWORK_CANDIDATES),
};

const LOADER_CBLAS: LoaderConfig = LoaderConfig {
    lib_name: "ACCELERATE",
    show: "Accelerate",
    link: "Accelerate",
    variants: &[],
    probes: Probes::Conditional(&[
        ("not(feature = \"ilp64\")", &["cblas_dgemm$NEWLAPACK"]),
        ("feature = \"ilp64\"", &["cblas_dgemm$NEWLAPACK$ILP64"]),
    ]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: false,
    versioned: false,
    extra_candidates: Some(FRAMEWORK_CANDIDATES),
};

const LOADER_LAPACK: LoaderConfig = LoaderConfig {
    lib_name: "ACCELERATE",
    show: "Accelerate",
    link: "Accelerate",
    variants: &[],
    probes: Probes::Conditional(&[
        ("not(feature = \"ilp64\")", &["dgesv$NEWLAPACK"]),
        ("feature = \"ilp64\"", &["dgesv$NEWLAPACK$ILP64"]),
    ]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: false,
    versioned: false,
    extra_candidates: Some(FRAMEWORK_CANDIDATES),
};

const LOADER_THREAD_API: LoaderConfig = LoaderConfig {
    lib_name: "ACCELERATE",
    show: "Accelerate",
    link: "Accelerate",
    variants: &[],
    probes: Probes::Unconditional(&["BLASGetThreading"]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: false,
    versioned: false,
    extra_candidates: Some(FRAMEWORK_CANDIDATES),
};

fn resolve_clang_args(ctx: &RunCtx<'_>) -> Result<Vec<String>> {
    if let Some(sdk) = ctx.accelerate_sdk {
        return Ok(vec![
            "-DACCELERATE_NEW_LAPACK".to_string(),
            "-isysroot".to_string(),
            sdk.to_string_lossy().into_owned(),
        ]);
    }
    if cfg!(target_os = "macos") {
        let out = Command::new("xcrun")
            .args(["--show-sdk-path"])
            .output()
            .context("failed to run `xcrun --show-sdk-path`")?;
        ensure!(out.status.success(), "`xcrun --show-sdk-path` failed");
        let sdk = String::from_utf8(out.stdout)?.trim().to_string();
        return Ok(vec!["-DACCELERATE_NEW_LAPACK".to_string(), "-isysroot".to_string(), sdk]);
    }
    if ctx.accelerate_linux_stub {
        // Experimental non-macOS mode: Apple's vendored headers guard
        // `<os/availability.h>` with `__has_include`, so only BSD `__STRING(x)`
        // needs a macro definition.
        return Ok(vec!["-DACCELERATE_NEW_LAPACK".to_string(), "-D__STRING(x)=#x".to_string()]);
    }
    bail!(
        "rstsr-accelerate-ffi requires macOS (`xcrun`), `--accelerate-sdk <path>`, \
         or `--accelerate-linux-stub` for experimental non-macOS parsing"
    )
}

pub fn run(ctx: &RunCtx<'_>) -> Result<()> {
    let crate_dir = ctx.repo_root.join("rstsr-accelerate-ffi");
    let header_dir = crate_dir.join("header");
    let scratch = ctx.scratch_base.join("rstsr-accelerate-ffi");

    let clang_args_owned = resolve_clang_args(ctx)?;
    let clang_args: Vec<&str> = clang_args_owned.iter().map(String::as_str).collect();

    reset_scratch_from_headers(&header_dir, &scratch)?;

    // 1. BLAS
    {
        let mut raw = run_bindgen(&BindgenSpec {
            header: &scratch.join("blas_new.h"),
            allowlist_file: "blas_new.h",
            rust_enums: false,
            clang_args: &clang_args,
        })?;
        assert_accelerate_counts(&raw.ast, "blas", 151, 151)?;
        rename_ident_required(&mut raw.ast, "__LAPACK_int", "blas_int")?;
        remove_type_alias(&mut raw.ast, "blas_int", true)?;
        assert_no_top_level_item(&raw.ast, "local blas_int type alias", |n| n == "blas_int")?;
        let n = rewrite_accelerate_ilp64_link_names(&mut raw.ast, "blas")?;
        ensure!(n == 151, "blas: expected 151 rewritten link names, got {n}");
        strip_core_prefixes(&mut raw.ast);

        let fn_count = write_owned_module(
            &scratch,
            "blas",
            &FfiContentInput {
                preamble: PREAMBLE.to_string(),
                provenance_comment: raw.provenance_comment,
                ast: raw.ast,
                extra_ast: None,
                epilogue: String::new(),
                trailing_ast: None,
            },
            &LOADER_BLAS,
        )?;
        ensure!(fn_count == 151, "blas: expected 151 wrapper functions, got {fn_count}");
    }

    // 2. CBLAS
    {
        let mut raw = run_bindgen(&BindgenSpec {
            header: &scratch.join("cblas_new.h"),
            allowlist_file: "cblas_new.h",
            rust_enums: true,
            clang_args: &clang_args,
        })?;
        assert_accelerate_counts(&raw.ast, "cblas", 159, 159)?;
        rename_ident_required(&mut raw.ast, "__LAPACK_int", "blas_int")?;
        remove_type_alias(&mut raw.ast, "blas_int", true)?;
        assert_no_top_level_item(&raw.ast, "local blas_int type alias", |n| n == "blas_int")?;
        remove_enums(&mut raw.ast, CBLAS_ENUMS, true)?;
        assert_no_top_level_item(&raw.ast, "local CBLAS enum definition", |n| {
            CBLAS_ENUMS.contains(&n)
        })?;
        let n = rewrite_accelerate_ilp64_link_names(&mut raw.ast, "cblas")?;
        ensure!(n == 159, "cblas: expected 159 rewritten link names, got {n}");
        strip_core_prefixes(&mut raw.ast);

        let fn_count = write_owned_module(
            &scratch,
            "cblas",
            &FfiContentInput {
                preamble: PREAMBLE.to_string(),
                provenance_comment: raw.provenance_comment,
                ast: raw.ast,
                extra_ast: None,
                epilogue: String::new(),
                trailing_ast: None,
            },
            &LOADER_CBLAS,
        )?;
        ensure!(fn_count == 159, "cblas: expected 159 wrapper functions, got {fn_count}");
    }

    // 3. LAPACK
    {
        let mut raw = run_bindgen(&BindgenSpec {
            header: &scratch.join("lapack.h"),
            allowlist_file: "lapack.h",
            rust_enums: false,
            clang_args: &clang_args,
        })?;
        assert_accelerate_counts(&raw.ast, "lapack", 2054, 2054)?;
        rename_ident_required(&mut raw.ast, "__LAPACK_int", "lapack_int")?;
        rename_ident_required(&mut raw.ast, "__LAPACK_bool", "lapack_int")?;
        remove_type_alias(&mut raw.ast, "lapack_int", true)?;
        assert_no_top_level_item(&raw.ast, "local lapack_int type alias", |n| n == "lapack_int")?;
        assert_no_ident_anywhere(&mut raw.ast, "Apple integer alias", |n| {
            n == "__LAPACK_int" || n == "__LAPACK_bool"
        })?;
        assert_no_top_level_item(&raw.ast, "unexpected netlib select alias", |n| {
            n.starts_with("LAPACK_") && n.contains("_SELECT")
        })?;
        let n = rewrite_accelerate_ilp64_link_names(&mut raw.ast, "lapack")?;
        ensure!(n == 2054, "lapack: expected 2054 rewritten link names, got {n}");
        strip_core_prefixes(&mut raw.ast);

        let fn_count = write_owned_module(
            &scratch,
            "lapack",
            &FfiContentInput {
                preamble: PREAMBLE.to_string(),
                provenance_comment: raw.provenance_comment,
                ast: raw.ast,
                extra_ast: None,
                epilogue: String::new(),
                trailing_ast: None,
            },
            &LOADER_LAPACK,
        )?;
        ensure!(fn_count == 2054, "lapack: expected 2054 wrapper functions, got {fn_count}");
    }

    // 4. thread_api
    {
        let mut raw = run_bindgen(&BindgenSpec {
            header: &scratch.join("thread_api.h"),
            allowlist_file: "thread_api.h",
            rust_enums: true,
            clang_args: &clang_args,
        })?;
        assert_accelerate_counts(&raw.ast, "thread_api", 2, 0)?;
        assert_no_ident_anywhere(&mut raw.ast, "availability constant", |n| {
            n.contains("MAC_OS_VERSION") || n.contains("AVAILABILITY")
        })?;
        let has_enum = raw.ast.items.iter().any(|it| match it {
            Item::Enum(e) if e.ident == "BLAS_THREADING" => {
                let vars: Vec<String> = e.variants.iter().map(|v| v.ident.to_string()).collect();
                [
                    "BLAS_THREADING_MULTI_THREADED",
                    "BLAS_THREADING_SINGLE_THREADED",
                    "BLAS_THREADING_MAX_OPTIONS",
                ]
                .iter()
                .all(|req| vars.iter().any(|v| v == req))
            },
            _ => false,
        });
        ensure!(has_enum, "thread_api: BLAS_THREADING enum or variants missing");
        strip_core_prefixes(&mut raw.ast);

        let fn_count = write_owned_module(
            &scratch,
            "thread_api",
            &FfiContentInput {
                preamble: PREAMBLE.to_string(),
                provenance_comment: raw.provenance_comment,
                ast: raw.ast,
                extra_ast: None,
                epilogue: String::new(),
                trailing_ast: None,
            },
            &LOADER_THREAD_API,
        )?;
        ensure!(fn_count == 2, "thread_api: expected 2 wrapper functions, got {fn_count}");
    }

    let modules = ["blas", "cblas", "lapack", "thread_api"];
    finalize_crate_modules(ctx, "rstsr-accelerate-ffi", &scratch, &modules, &BTreeMap::new())
}
