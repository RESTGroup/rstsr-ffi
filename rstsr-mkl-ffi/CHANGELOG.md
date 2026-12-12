# Changelog

## v0.4.1 -- 2026-12-12

### Fix

- The `MKL_*_SELECT_FUNCTION_*` and `LAPACK_*_SELECT*` callback typedefs are now `unsafe extern "C" fn`, matching the C declarations.

### Dev infrastructure

- Bindings regenerated with the workspace's Rust `bindings_generator`; the rest of the API is unchanged.

## v0.4.0 -- 2026-12-07

### API Breaking

- Each module is now a crate-owned `mod.rs` (glue), a crate-independent `ffi_content.rs` (the bindings, current cudarc `sys` style) and a crate-local `loader.rs` (the crate-specific dynamic-loading facts). Functions are `unsafe fn` wrappers with the same signatures in both modes; `DyLoadLib`, `dyload_lib()` and `__libraries*` are removed; `loaded_library_paths()` of each module reports the loaded libraries. The crate-root `CRATE_NAME`, `LIB_NAME`, `LIB_NAME_SHOW` and `LIB_NAME_LINK` are removed; those constants remain public per module.
- Data globals become accessor functions.

### Enhancements

- Loading is lazy and per symbol; only the first candidate that loads is kept, and a missing symbol or an unfulfilled probe is reported with the module and the loaded library paths. `try_lookup_ptr()` offers a fallible lookup of any symbol. The candidate list keeps the `MKL_ROOT`/`MKLROOT`, home-directory and common-install-directory fallbacks.

### Documentation

- Crate structure and profile guidance updated for the three-file form.

### Dev infrastructure

- `scripts/perform_bindgen.py --check` regenerates and compares the committed output; the script prints the bindgen version.

## v0.3.1 -- 2026-12-02

### Enhancements

- Updated vendored headers and bindings to oneAPI MKL 2026.2. No API breakage: the symbol set is additive. `gemmt` is now marked deprecated upstream (`MKL_GEMMT_DEPRECATION_MSG`, removal scheduled for oneMKL 2029.0) in favor of the new `gemmtr` routines.

## v0.3.0 -- 2026-10-03

### API Breaking

- Removed constants that upstream oneAPI MKL 2026.1 no longer declares: `MKL_CBWR_SSSE3`, `MKL_CBWR_SSE4_1`, `MKL_CBWR_AVX`, `MKL_CBWR_AVX512_MIC`, `MKL_CBWR_AVX512_MIC_E1`, `MKL_CBWR_SSE3`, `MKL_CBWR_ERR_INVALID_SETTINGS` and `MKL_CBWR_ERR_UNKNOWN_BRANCH` in `mkl_types`, plus `MKL_ENABLE_AVX`, `MKL_ENABLE_AVX512_MIC` and `MKL_ENABLE_AVX512_MIC_E1` in `service`. These covered CPU targets and error codes that upstream dropped; migrate to the remaining variants (e.g. `MKL_CBWR_AVX2`, `MKL_ENABLE_AVX2`).

### Enhancements

- Updated vendored headers, symbol table and bindings to oneAPI MKL 2026.1 (LP64/ILP64); besides the removals above the symbol set is additive (new LAPACK `[sdcz]geqrf_batch_strided` family).

### Documentation

- Corrected the crate-structure note (CBLAS enums come from `rstsr-cblas-base`; the crate does not depend on `rstsr-lapack-ffi`), and noted the OpenMP-runtime caveat of dynamic loading.

### Dev infrastructure

- Regenerated with `bindgen` 0.73.2 (was 0.71.1; output is byte-identical apart from the version stamp); removed the vendored `header/symbol_table.txt` (2.5 MB) - `gen_lapack.py`'s library-coverage assert is replaced by an update-time check against the installed `libmkl_rt`.

## v0.2.1 -- 2026-02-28

### Fix

- Fixed the build without the `dynamic_loading` feature: the `playground` tests are gated behind it.

## v0.2.0 -- 2025-08-26

### API Breaking

- The `dynamic_loading` cargo feature is no longer enabled by default.

## v0.1.5 -- 2025-08-05

### Enhancements

- Updated panic information.

## v0.1.4 -- 2025-07-30

### Fix

- Fixed the ILP64 integer type definition in the `cblas` module.

### Documentation

- Documentation update.

## v0.1.3 -- 2025-07-30

### Enhancements

- The crate documentation renders the readme.

## v0.1.2 -- 2025-07-29

### API Breaking

- The CBLAS enums now come from the `rstsr-cblas-base` crate.

## v0.1.1 -- 2025-07-28

### Fix

- Made the `blas_int` and `lapack_int` definitions compatible.

## v0.1.0 -- 2025-07-27

Initial release: `blas`, `cblas`, `lapack`, `lapacke` and `service` bindings of oneAPI MKL 2025.2.
