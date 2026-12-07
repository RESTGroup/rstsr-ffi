# Netlib LAPACK FFI bindings

This crate contains netlib (reference) LAPACK FFI bindings.

Current FFI version is [LAPACK v3.12.1](https://github.com/Reference-LAPACK/lapack/releases/tag/v3.12.1). If you are using an older version of LAPACK, this crate should still work if you do not explicitly call the function that only occurs in higher version of LAPACK.

Netlib LAPACK (C/Fortran) source code is available on [github](https://github.com/Reference-LAPACK/lapack).

This crate is not official bindgen project. It is originally intended to serve rust tensor toolkit [RSTSR](https://github.com/RESTGroup/rstsr) and rust electronic structure toolkit [REST](https://gitee.com/RESTGroup/rest).

- **Audience**: Anyone uses BLAS and LAPACK function may also find it useful, not only RSTSR or REST program developers.
- **Pure Extern or Dynamic Loading**: This crate supports either pure extern (usual FFI, requires dynamic or static linking) and dynamic-loading, by cargo feature `dynamic_loading`.

## Dynamic loading

This crate supports dynamic loading.

If you want to use dynamic loading, please enable cargo feature `dynamic_loading` when cargo build.

The dynamic loading will find the proper library when a function of that module is first called.
- This crate will automatically detect proper libraries, if these libraries are in environmental path `LD_LIBRARY_PATH` (Linux) `DYLD_LIBRARY_PATH` (Mac OS), `PATH` (Windows).
- If you want to override the library to be loaded, please set these shell environmental variables to the dynamic library path:
    - `RSTSR_DYLOAD_BLAS` for `rstsr_lapack_ffi::blas`;
    - `RSTSR_DYLOAD_CBLAS` for `rstsr_lapack_ffi::cblas`;
    - `RSTSR_DYLOAD_LAPACK` for `rstsr_lapack_ffi::lapack`;
    - `RSTSR_DYLOAD_LAPACKE` for `rstsr_lapack_ffi::lapacke` and `rstsr_lapack_ffi::lapacke_utils`.

If you encounter large compile time or disk consumption, add these lines to the `Cargo.toml` of
your workspace. They only take effect where your workspace is the build root: a profile inside this
crate's own `Cargo.toml` never reaches your build.

```toml
[profile.dev.package.rstsr-lapack-ffi]
incremental = false   # removes 46–70 % of the target directory of a cold debug build
debug = false         # halves the rlib
```

Measured on cold `dynamic_loading` debug builds of the bindings in this repository: the incremental
cache is 57–86 % of the target directory, and these two lines remove 46–70 % of it (AOCL with FLAME
and LAPACKE: 493 MB → 149 MB; oneAPI MKL: 107 MB → 58 MB).

## Cargo features

Default features:

- `blas`: Inclulde BLAS bindgens.
- `cblas`: Include CBLAS bindgens.
- `lapack`: Include LAPACK bindgens.

Optional features:

- `dynamic_loading`: Supports dynamic loading.
- `ilp64`: Use `int64_t` for dimension specification, or lapack error code types if this feature specified. Otherwise, use `int32_t`.
    - Please note that in LAPACKE, matrix layout (mostly the first argument in LAPACKE functions) is always `core::ffi::c_int`, dependent to c compiler.
- `lapacke`: Include LAPACKE bindgens.
- `lapacke_utils`: Include additional utility functions of LAPACKE bindgens.

## Crate structure

- `header`: Header files copied (or renamed) from original source.
- `scripts`: Script to generate FFI bindgens (`perform_bindgen.py --check` compares the committed output with a fresh regeneration).
- `src`: FFI bindings, one module per directory (`blas`, `cblas`, `lapack`, `lapacke`, `lapacke_utils`):
    - `mod.rs`: Generated, crate-owned glue. The public `MOD_NAME` constant, `mod ffi_content` with a re-export of the bindings, and `mod loader` with re-exports of `LIB_NAME`, `LIB_NAME_SHOW`, `LIB_NAME_LINK` and, under `dynamic_loading`, `lookup`, `lookup_ptr`, `try_lookup_ptr`, `loaded_library_paths`. Not symlinked.
    - `ffi_content.rs`: Generated, crate-independent. The types as bindgen wrote them, then one `unsafe` wrapper per function (lazy per-symbol lookup under `dynamic_loading`, linked symbol otherwise), and one accessor per data global. Being crate-independent, it is symlinked by the sibling crates that share the module.
    - `loader.rs`: Generated, crate-specific. The dynamic-loading facts: the public constants (from the per-module table in the script), the candidate lists, probe symbols and panic texts. Each crate that compiles the module owns its `loader.rs`, so the module can load that crate's library; it is never symlinked.
    - The legacy five-file set (`ffi_base.rs`, `ffi_extern.rs`, `dyload_struct.rs`, `dyload_initializer.rs`, `dyload_compatible.rs`) has been removed now that every sibling crate links `ffi_content.rs`.
- `tests/playground.rs`: Runtime tests calling one function per module through the lazy lookup (require `dynamic_loading` and a BLAS/LAPACK library at test time).

Please note that the sibling crates link the shared modules' `ffi_content.rs` by **git symlinks** (their `mod.rs` and `loader.rs` stay crate-owned): on Windows, a checkout needs `core.symlinks = true` (and a developer-mode/command-line environment that permits symlinks), otherwise the linked module files are missing. This repository's CI runs on Linux and macOS only.

## Changelog

See [`CHANGELOG.md`](https://github.com/RESTGroup/rstsr-ffi/blob/main/rstsr-lapack-ffi/CHANGELOG.md) for the release notes of each version.
