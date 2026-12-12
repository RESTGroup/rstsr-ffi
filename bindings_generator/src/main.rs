mod ast_ops;
mod bindgen_run;
mod crates;
mod dyload;

use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;
use std::time::Instant;

const LINUX_CRATES: &[&str] = &["lapack", "openblas", "mkl", "blis", "aocl", "kml"];

#[derive(Parser, Debug)]
#[command(about = "Rust FFI bindings generator for rstsr-ffi (bindgen + syn/quote)")]
struct Args {
    /// Target crate(s) to generate: lapack, openblas, mkl, blis, aocl, kml,
    /// accelerate. Defaults to all host-supported crates.
    #[arg(long = "crate", value_name = "NAME")]
    crates: Vec<String>,

    /// Regenerate into scratch directory and verify against committed files
    /// without writing.
    #[arg(long)]
    check: bool,

    /// Skip running rustfmt (useful for benchmarking raw generation time).
    #[arg(long)]
    no_fmt: bool,

    /// Optional upstream Reference-LAPACK checkout to sync into
    /// rstsr-lapack-ffi/header (also read from RSTSR_LAPACK_REPO env var if
    /// set).
    #[arg(long, env = "RSTSR_LAPACK_REPO")]
    lapack_repo: Option<PathBuf>,

    /// Explicit macOS SDK path for rstsr-accelerate-ffi (overrides `xcrun
    /// --show-sdk-path`).
    #[arg(long)]
    accelerate_sdk: Option<PathBuf>,

    /// Experimental: attempt parsing Accelerate headers on non-macOS without an
    /// Apple SDK.
    #[arg(long)]
    accelerate_linux_stub: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .context("bindings_generator must live directly under rstsr-ffi root")?
        .to_path_buf();
    let scratch_base = manifest_dir.join("target").join("scratch");
    let rustfmt_toml = repo_root.join("rustfmt.toml");

    let targets: Vec<String> = if args.crates.is_empty() {
        let mut list: Vec<String> = LINUX_CRATES.iter().map(|s| s.to_string()).collect();
        if cfg!(target_os = "macos") || args.accelerate_sdk.is_some() || args.accelerate_linux_stub
        {
            list.push("accelerate".to_string());
        }
        list
    } else {
        args.crates.clone()
    };

    let ctx = crates::RunCtx {
        repo_root: &repo_root,
        scratch_base: &scratch_base,
        rustfmt_toml: &rustfmt_toml,
        check_only: args.check,
        run_fmt: !args.no_fmt,
        lapack_repo: args.lapack_repo.as_deref(),
        accelerate_sdk: args.accelerate_sdk.as_deref(),
        accelerate_linux_stub: args.accelerate_linux_stub,
    };

    let total_start = Instant::now();
    for name in &targets {
        let t0 = Instant::now();
        eprintln!("[{name}] running...");
        crates::run_crate(name, &ctx)?;
        eprintln!("[{name}] ok ({:.2?})", t0.elapsed());
    }
    eprintln!("all done ({:.2?})", total_start.elapsed());
    Ok(())
}
