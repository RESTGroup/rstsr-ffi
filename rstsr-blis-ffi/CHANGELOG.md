# Changelog

## v0.3.1 -- 2026-12-12

### Dev infrastructure

- Bindings regenerated with the workspace's Rust `bindings_generator`; the declared API is unchanged.

## v0.3.0 -- 2026-12-07

### API Breaking

- Each module is now a crate-owned `mod.rs` (glue), a crate-independent `ffi_content.rs` (the bindings, current cudarc `sys` style) and a crate-local `loader.rs` (the crate-specific dynamic-loading facts). Functions are `unsafe fn` wrappers with the same signatures in both modes; `DyLoadLib`, `dyload_lib()` and `__libraries*` are removed; `loaded_library_paths()` of each module reports the loaded libraries. The module constants `MOD_NAME`, `LIB_NAME`, `LIB_NAME_SHOW` and `LIB_NAME_LINK` remain public.
- Data globals become accessor functions.

### Enhancements

- Loading is lazy and per symbol; a missing symbol or an unfulfilled probe is reported with the module and the loaded library paths. `try_lookup_ptr()` offers a fallible lookup of any symbol. The load probes are a few representative symbols per module (missing functions are reported when called), and the candidate list keeps the AOCL-BLIS `libblis-mt` fallback.
- `lapack` keeps its bindings shared with `rstsr-lapack-ffi` (its `ffi_content.rs` is a symlink), but its `mod.rs` and `loader.rs` are crate-owned, so dynamic loading still loads FLAME rather than netlib LAPACK.

### Documentation

- Crate structure and profile guidance updated for the three-file form.

### Dev infrastructure

- `scripts/perform_bindgen.py --check` regenerates and compares the committed output; the script prints the bindgen version. Regenerated with `bindgen` 0.73.2 (was 0.71.1): the declared API surface is unchanged, and the `__BindgenBitfieldUnit` helper it now emits for glibc headers is covered by the generated crate-level clippy allows.

## v0.2.1 -- 2026-02-28

### Fix

- Fixed the build without the `dynamic_loading` feature: the module constants are now public, and clashing extern declarations are allowed.

## v0.2.0 -- 2025-08-26

### API Breaking

- The `dynamic_loading` cargo feature is no longer enabled by default.

## v0.1.3 -- 2025-08-05

### Enhancements

- Updated panic information.

## v0.1.2 -- 2025-07-30

### Fix

- Defined `BLIS_BLAS_INT_TYPE_SIZE` at the crate root.

### Documentation

- Documentation update.

## v0.1.1 -- 2025-07-29

### API Breaking

- The CBLAS enums now come from the `rstsr-cblas-base` crate.

## v0.1.0 -- 2025-07-28

Initial release: `blis`, `flame` and `lapack` bindings of BLIS v2.0 (x86_64).
