# Changelog

## v0.6.1 -- 2026-12-12

### Dev infrastructure

- Bindings regenerated with the workspace's Rust `bindings_generator`; the declared API is unchanged.

## v0.6.0 -- 2026-12-07

### API Breaking

- Each module is now a crate-owned `mod.rs` (glue), a crate-independent `ffi_content.rs` (the bindings, current cudarc `sys` style) and a crate-local `loader.rs`. Functions are `unsafe fn` wrappers with the same signatures in both modes; variadic functions (such as `cblas_xerbla`) take their named parameters only, in both modes. `DyLoadLib`, `dyload_lib()` and `__libraries*` are removed; `loaded_library_paths()` of each module reports the loaded libraries. `MOD_NAME`, `LIB_NAME`, `LIB_NAME_SHOW` and `LIB_NAME_LINK` remain public.

### Enhancements

- Loading is lazy and per symbol, which makes debug builds much smaller and faster; a missing symbol is reported with its module and the loaded library paths. The loader (library names, candidates, probe symbols, panic texts, from a per-module table in the script) is generated into each module's `loader.rs`, next to the crate-independent `ffi_content.rs` and the crate-owned `mod.rs`; a shared module's `ffi_content.rs` can therefore be symlinked while each crate keeps its own loading path. `scripts/perform_bindgen.py --check` verifies the committed output.

### Dev infrastructure

- With all sibling crates migrated, the legacy five-file output is no longer generated for these modules; `scripts/perform_bindgen.py` emits only `mod.rs`, `ffi_content.rs` and `loader.rs`.

## v0.5.1 -- 2026-02-28

### Fix

- Fixed the build without the `dynamic_loading` feature: the `playground` tests are gated behind it.

## v0.5.0 -- 2025-08-26

### API Breaking

- The `dynamic_loading` cargo feature is no longer enabled by default.

## v0.4.3 -- 2025-08-05

### Additional FFIs

- Added function-style entry points (such as `ddot_`) alongside the subroutine ones (such as `ddotsub_`); some BLAS vendors provide only functions.

### Enhancements

- Updated panic information.

## v0.4.2 -- 2025-07-30

### Documentation

- Documentation update.

## v0.4.1 -- 2025-07-29

### API Breaking

- The CBLAS enums now come from the `rstsr-cblas-base` crate.

## v0.4.0 -- 2025-07-25

### API Breaking

- Dynamic loading is supported and enabled by default.

## v0.2.0 -- 2025-04-30

### API Breaking

- The Fortran string-length arguments are no longer part of the `blas` and `lapack` bindings: `dgemm_`, for example, drops from 15 arguments (13 plus the lengths of `transa` and `transb`) to the 13 of the usual Fortran declaration.

## v0.1.1 -- 2025-04-15

### Fix

- Fixed the ILP64 integer type in the bindings.

## v0.1.0 -- 2025-04-14

Initial release: `blas`, `cblas`, `lapack` and `lapacke` bindings of netlib LAPACK v3.12.1.
