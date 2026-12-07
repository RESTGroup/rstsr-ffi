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

- v0.6.0

    - **API Breaking**: Each module is now a crate-owned `mod.rs` (glue), a crate-independent `ffi_content.rs` (the bindings, current cudarc `sys` style) and a crate-local `loader.rs`. Functions are `unsafe fn` wrappers with the same signatures in both modes; variadic functions (such as `cblas_xerbla`) take their named parameters only, in both modes. `DyLoadLib`, `dyload_lib()` and `__libraries*` are removed; `loaded_library_paths()` of each module reports the loaded libraries. `MOD_NAME`, `LIB_NAME`, `LIB_NAME_SHOW` and `LIB_NAME_LINK` remain public.
    - **Enhancements**: Loading is lazy and per symbol, which makes debug builds much smaller and faster; a missing symbol is reported with its module and the loaded library paths. The loader (library names, candidates, probe symbols, panic texts, from a per-module table in the script) is generated into each module's `loader.rs`, next to the crate-independent `ffi_content.rs` and the crate-owned `mod.rs`; a shared module's `ffi_content.rs` can therefore be symlinked while each crate keeps its own loading path. `scripts/perform_bindgen.py --check` verifies the committed output.
    - **Dev infrastructure**: With all sibling crates migrated, the legacy five-file output is no longer generated for these modules; `scripts/perform_bindgen.py` emits only `mod.rs`, `ffi_content.rs` and `loader.rs`.

- v0.5.0

    - **API Breaking**: Now cargo feature `dynamic_loading` is not default.

- v0.4.3

    - **Additional FFIs**: Functions (such as `ddot_`) to the subroutine counterparts (such as `ddotsub_`). Some BLAS vendors just provide functions instead of subroutines.
    - **Enhancements**: Updated panic information.

- v0.4.2

    - **Docs Update**

- v0.4.1

    - **API Breaking**: Change CBLAS enum definition to crate `rstsr-cblas-base`.

- v0.4.0

    - **API breaking change**: Supports and defaults to dynamic loading.

- v0.2

    - **API breaking change**: In v0.1, Fortran strlen option is included in f77blas and lapack binding. In v0.2, these arguments are muted. So for example, In v0.1 `dgemm_` will have 15 arguments: 13 arguments of usual usage + 2 arguments denotes string length of `transa` and `transb` arguments. In v0.2, `dgemm_` will have 13 arguments, the same to usual usage of Fortran equilvant.
