use crate::ast_ops::{
    assert_no_top_level_item, expand_f77_sub_to_func, remove_consts_matching, remove_enums,
    remove_type_alias, rename_ident_required, retype_consts_by_suffix, strip_core_prefixes,
};
use crate::bindgen_run::{
    replace_required, reset_scratch_from_headers, run_bindgen, sub_required, BindgenSpec,
};
use crate::crates::RunCtx;
use crate::dyload::{
    finalize_crate_modules, write_owned_module, FfiContentInput, LoaderConfig, Probes,
};
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use syn::parse_quote;

const PREAMBLE: &str = "pub(crate) use core::ffi::*;\npub use rstsr_cblas_base::*;";

const LOADER_BLAS: LoaderConfig = LoaderConfig {
    lib_name: "BLAS",
    show: "BLAS",
    link: "blas",
    variants: &["blas", "lapack", "lapacke"],
    probes: Probes::Unconditional(&["dgemm_"]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: false,
    versioned: false,
    extra_candidates: None,
};

const LOADER_CBLAS: LoaderConfig = LoaderConfig {
    lib_name: "CBLAS",
    show: "CBLAS",
    link: "blas",
    variants: &["blas", "lapack", "lapacke"],
    probes: Probes::Unconditional(&["cblas_dgemm"]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: false,
    versioned: false,
    extra_candidates: None,
};

const LOADER_LAPACK: LoaderConfig = LoaderConfig {
    lib_name: "LAPACK",
    show: "LAPACK",
    link: "lapack",
    variants: &["lapack", "lapacke"],
    probes: Probes::Unconditional(&["dsyevd_"]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: false,
    versioned: false,
    extra_candidates: None,
};

const LOADER_LAPACKE: LoaderConfig = LoaderConfig {
    lib_name: "LAPACKE",
    show: "LAPACKE",
    link: "lapacke",
    variants: &["lapacke"],
    probes: Probes::Unconditional(&["LAPACKE_dsyevd"]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: false,
    versioned: false,
    extra_candidates: None,
};

const LOADER_LAPACKE_UTILS: LoaderConfig = LoaderConfig {
    lib_name: "LAPACKE",
    show: "LAPACKE utilities",
    link: "lapacke",
    variants: &["lapacke"],
    probes: Probes::Unconditional(&["LAPACKE_cgb_trans"]),
    env: &[],
    hints: &[],
    keep_all: true,
    plain: false,
    versioned: false,
    extra_candidates: None,
};

fn sync_headers_from_repo(repo: &Path, header_dir: &Path) -> Result<()> {
    fs::create_dir_all(header_dir)?;
    for sub in ["CBLAS/include", "LAPACKE/include"] {
        let src_dir = repo.join(sub);
        for entry in fs::read_dir(&src_dir)
            .with_context(|| format!("failed to read {}", src_dir.display()))?
        {
            let entry = entry?;
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if name_str.ends_with(".h") || name_str.ends_with(".h.in") {
                fs::copy(entry.path(), header_dir.join(&name))?;
            }
        }
    }
    fs::rename(
        header_dir.join("cblas_mangling_with_flags.h.in"),
        header_dir.join("cblas_mangling.h"),
    )?;
    fs::rename(
        header_dir.join("lapacke_mangling_with_flags.h.in"),
        header_dir.join("lapacke_mangling.h"),
    )?;
    Ok(())
}

pub fn run(ctx: &RunCtx<'_>) -> Result<()> {
    let crate_dir = ctx.repo_root.join("rstsr-lapack-ffi");
    let header_dir = crate_dir.join("header");
    let scratch = ctx.scratch_base.join("rstsr-lapack-ffi");

    if let Some(repo) = ctx.lapack_repo {
        sync_headers_from_repo(repo, &header_dir)?;
    }
    reset_scratch_from_headers(&header_dir, &scratch)?;

    // 1. BLAS
    {
        let mut h = String::from("#include <stdio.h>\n");
        h.push_str(&fs::read_to_string(scratch.join("cblas_mangling.h"))?);
        h.push('\n');
        h.push_str(&fs::read_to_string(scratch.join("cblas_f77.h"))?);
        let h = sub_required(r"#define\s+F77_INT\s+int32_t\b", "typedef int32_t F77_INT;", &h)?;
        let h = sub_required(r"#define\s+BLAS_FORTRAN_STRLEN_END\b", "", &h)?;
        let parse_h = scratch.join("cblas_f77_parse.h");
        fs::write(&parse_h, h)?;

        let mut raw = run_bindgen(&BindgenSpec {
            header: &parse_h,
            allowlist_file: "cblas_f77_parse.h",
            rust_enums: false,
            clang_args: &[],
        })?;
        rename_ident_required(&mut raw.ast, "F77_INT", "blas_int")?;
        remove_type_alias(&mut raw.ast, "blas_int", false)?;
        assert_no_top_level_item(&raw.ast, "local blas_int type alias", |n| {
            n == "blas_int" || n == "F77_INT"
        })?;
        strip_core_prefixes(&mut raw.ast);
        expand_f77_sub_to_func(&mut raw.ast)?;

        write_owned_module(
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
    }

    // 2. CBLAS
    {
        let h = fs::read_to_string(scratch.join("cblas.h"))?;
        let h = sub_required(r"#define\s+CBLAS_INT\s+int32_t\b", "typedef int32_t CBLAS_INT;", &h)?;
        let parse_h = scratch.join("cblas_parse.h");
        fs::write(&parse_h, h)?;

        let mut raw = run_bindgen(&BindgenSpec {
            header: &parse_h,
            allowlist_file: "cblas_parse.h",
            rust_enums: true,
            clang_args: &[],
        })?;
        remove_consts_matching(&mut raw.ast, |n| n.contains("CBLAS_IFMT"));
        rename_ident_required(&mut raw.ast, "CBLAS_INT", "blas_int")?;
        remove_type_alias(&mut raw.ast, "blas_int", false)?;
        assert_no_top_level_item(&raw.ast, "local blas_int type alias", |n| {
            n == "blas_int" || n == "CBLAS_INT"
        })?;
        remove_enums(
            &mut raw.ast,
            &["CBLAS_LAYOUT", "CBLAS_TRANSPOSE", "CBLAS_UPLO", "CBLAS_DIAG", "CBLAS_SIDE"],
            false,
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
        strip_core_prefixes(&mut raw.ast);

        write_owned_module(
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
    }

    // 3. LAPACK
    {
        let h = fs::read_to_string(scratch.join("lapack.h"))?;
        let h =
            sub_required(r"#define\s+lapack_int\s+int32_t\b", "typedef int32_t lapack_int;", &h)?;
        let h = sub_required(r"#define\s+LAPACK_FORTRAN_STRLEN_END\b", "", &h)?;
        let parse_h = scratch.join("lapack_parse.h");
        fs::write(&parse_h, h)?;

        let mut raw = run_bindgen(&BindgenSpec {
            header: &parse_h,
            allowlist_file: "lapack_parse.h",
            rust_enums: false,
            clang_args: &[],
        })?;
        remove_type_alias(&mut raw.ast, "lapack_int", false)?;
        assert_no_top_level_item(&raw.ast, "local lapack_int type alias", |n| n == "lapack_int")?;
        remove_consts_matching(&mut raw.ast, |n| n.contains("LAPACK_IFMT"));
        strip_core_prefixes(&mut raw.ast);

        write_owned_module(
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
    }

    // 4. LAPACKE
    {
        let h = fs::read_to_string(scratch.join("lapacke.h"))?;
        let h = replace_required(&h, "#include \"lapack.h\"", "#include \"lapack_parse.h\"")?;
        let parse_h = scratch.join("lapacke_parse.h");
        fs::write(&parse_h, h)?;

        let mut raw = run_bindgen(&BindgenSpec {
            header: &parse_h,
            allowlist_file: "lapacke_parse.h",
            rust_enums: true,
            clang_args: &[],
        })?;
        remove_type_alias(&mut raw.ast, "lapack_int", false)?;
        assert_no_top_level_item(&raw.ast, "local lapack_int type alias", |n| n == "lapack_int")?;
        retype_consts_by_suffix(&mut raw.ast, "MAJOR", "u32", parse_quote!(c_int))?;
        retype_consts_by_suffix(&mut raw.ast, "ERROR", "i32", parse_quote!(lapack_int))?;
        strip_core_prefixes(&mut raw.ast);

        write_owned_module(
            &scratch,
            "lapacke",
            &FfiContentInput {
                preamble: PREAMBLE.to_string(),
                provenance_comment: raw.provenance_comment,
                ast: raw.ast,
                extra_ast: None,
                epilogue: String::new(),
                trailing_ast: None,
            },
            &LOADER_LAPACKE,
        )?;
    }

    // 5. LAPACKE_utils
    {
        let h = fs::read_to_string(scratch.join("lapacke_utils.h"))?;
        let h = replace_required(&h, "#include \"lapacke.h\"", "#include \"lapacke_parse.h\"")?;
        let parse_h = scratch.join("lapacke_utils_parse.h");
        fs::write(&parse_h, h)?;

        let mut raw = run_bindgen(&BindgenSpec {
            header: &parse_h,
            allowlist_file: "lapacke_utils_parse.h",
            rust_enums: true,
            clang_args: &[],
        })?;
        remove_type_alias(&mut raw.ast, "lapack_int", false)?;
        assert_no_top_level_item(&raw.ast, "local lapack_int type alias", |n| n == "lapack_int")?;
        strip_core_prefixes(&mut raw.ast);

        write_owned_module(
            &scratch,
            "lapacke_utils",
            &FfiContentInput {
                preamble: PREAMBLE.to_string(),
                provenance_comment: raw.provenance_comment,
                ast: raw.ast,
                extra_ast: None,
                epilogue: String::new(),
                trailing_ast: None,
            },
            &LOADER_LAPACKE_UTILS,
        )?;
    }

    let modules = ["blas", "cblas", "lapack", "lapacke", "lapacke_utils"];
    finalize_crate_modules(ctx, "rstsr-lapack-ffi", &scratch, &modules, &BTreeMap::new())
}
