# Changelog

## v0.2.1 -- 2026-12-12

### Dev infrastructure

- Bindings regenerated with the workspace's Rust `bindings_generator`; the declared API is unchanged.

## v0.2.0 -- 2026-12-07

### API Breaking

- Each module is now a crate-owned `mod.rs` (glue), a crate-independent `ffi_content.rs` (the bindings, current cudarc `sys` style) and a crate-local `loader.rs` (the crate-specific dynamic-loading facts). Functions are `unsafe fn` wrappers with the same signatures in both modes; `DyLoadLib`, `dyload_lib()` and `__libraries*` are removed; `loaded_library_paths()` of each module reports the loaded frameworks. The module constants `MOD_NAME`, `LIB_NAME`, `LIB_NAME_SHOW` and `LIB_NAME_LINK` remain public.
- The crate-root `CRATE_NAME`, `LIB_NAME`, `LIB_NAME_SHOW`, `LIB_NAME_LINK` and the crate-level candidate function are removed; those constants remain public per module.
- The `__LAPACK_*_func_ptr` callback typedefs use bindgen's `Option<unsafe extern "C" fn>` form, as the sibling crates already do; v0.1.0 wrote `Option<extern "C" fn>`.

### Enhancements

- Loading is lazy and per symbol; a missing symbol or an unfulfilled probe is reported with the module and the loaded framework paths. `try_lookup_ptr()` offers a fallible lookup of any symbol. The C variadic declarations (`cblas_errprn`, `cblas_xerbla`) keep the named parameters in their wrappers, matching the previous dynamic-loading behavior.

### Fix

- The dynamic-loading probe checks the symbol each module actually looks up (`$NEWLAPACK`, or `$NEWLAPACK$ILP64` with `ilp64`) instead of the legacy identifier, so a new-interface-only library loads and a library without the bound symbols is rejected at load time. `tests/playground.rs` exercises one call per module in both integer widths, where the dynamic-loading steps previously ran no tests.

### Documentation

- Crate structure and profile guidance updated for the three-file form.

### Dev infrastructure

- `scripts/perform_bindgen.py --check` uses the shared drift checker; the committed bindings are regenerated from the vendored headers on macOS (SDK 26.5, `bindgen` 0.73.2, stamp kept), and `.github/workflows/regenerate-accelerate.yml` does the same on a macOS runner and uploads the result.

## v0.1.0 -- 2026-12-02

Initial release: BLAS, CBLAS, LAPACK and threading API bindings of the new Accelerate interface (macOS SDK 26.5, LAPACK v3.12.0).
