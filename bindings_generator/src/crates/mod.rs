pub mod accelerate;
pub mod aocl;
pub mod blis;
pub mod kml;
pub mod lapack;
pub mod mkl;
pub mod openblas;

use anyhow::Result;
use std::path::Path;

pub struct RunCtx<'a> {
    pub repo_root: &'a Path,
    pub scratch_base: &'a Path,
    pub rustfmt_toml: &'a Path,
    pub check_only: bool,
    pub run_fmt: bool,
    pub lapack_repo: Option<&'a Path>,
    pub accelerate_sdk: Option<&'a Path>,
    pub accelerate_linux_stub: bool,
}

pub fn run_crate(name: &str, ctx: &RunCtx<'_>) -> Result<()> {
    match name {
        "lapack" | "rstsr-lapack-ffi" => lapack::run(ctx),
        "openblas" | "rstsr-openblas-ffi" => openblas::run(ctx),
        "mkl" | "rstsr-mkl-ffi" => mkl::run(ctx),
        "blis" | "rstsr-blis-ffi" => blis::run(ctx),
        "aocl" | "rstsr-aocl-ffi" => aocl::run(ctx),
        "kml" | "rstsr-kml-ffi" => kml::run(ctx),
        "accelerate" | "rstsr-accelerate-ffi" => accelerate::run(ctx),
        other => anyhow::bail!("unknown crate `{other}`"),
    }
}
