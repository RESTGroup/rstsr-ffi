# Changelog

## v0.7.1 -- 2026-12-12

### Dev infrastructure

- Bindings regenerated with the workspace's Rust `bindings_generator`, which now runs on macOS as well; the declared API is unchanged.

## v0.7.0 -- 2026-12-07

### API Breaking

- Each module is now a crate-owned `mod.rs` (glue), a crate-independent `ffi_content.rs` (the bindings, current cudarc `sys` style) and a crate-local `loader.rs` (the crate-specific dynamic-loading facts). Functions are `unsafe fn` wrappers with the same signatures in both modes; the variadic function `cblas_xerbla` takes its named parameters only, in both modes. `DyLoadLib`, `dyload_lib()`, `__libraries` and `__libraries_path` are removed; `loaded_library_paths()` of each module reports the loaded libraries. The crate-root `CRATE_NAME`, `LIB_NAME`, `LIB_NAME_SHOW` and `LIB_NAME_LINK` are removed; those constants remain public per module.
- Data globals become accessor functions; `blas::openblas_threads_callback_()` returns a pointer to the callback instead of being a `static mut`.
- The loader keeps only the first candidate that loads, instead of keeping every candidate loaded; symbol lookup searches that single library.

### Enhancements

- Loading is lazy and per symbol; a missing symbol or an unfulfilled probe is reported with the module and the loaded library paths. `try_lookup_ptr()` offers a fallible lookup of any symbol. The candidate list adds the versioned SONAME (`libopenblas.so.0` / `libopenblas.0.dylib`) that some distributions ship without an unversioned symlink.
- `lapack` and `lapacke` keep their bindings shared with `rstsr-lapack-ffi` (their `ffi_content.rs` is a symlink), but their `mod.rs` and `loader.rs` are crate-owned, so dynamic loading still loads OpenBLAS rather than netlib LAPACK.

### Dev infrastructure

- `scripts/perform_bindgen.py --check` regenerates and compares the committed output; the script prints the bindgen version.

## v0.6.1 -- 2026-10-03

### Enhancements

- Bind the Linux-only thread-affinity API `openblas_getaffinity` / `openblas_setaffinity` (upstream declares them under `OPENBLAS_OS_LINUX`); the items are available only on `target_os = "linux"` builds.

### Documentation

- Corrected the crate-structure notes (CBLAS enums come from `rstsr-cblas-base`; `lapack` / `lapacke` sources are shared with `rstsr-lapack-ffi`).

### Dev infrastructure

- `scripts/perform_bindgen.py` now fails loudly when an upstream header or bindgen output stops matching a text patch, and propagates `cfg` attributes into all generated dynamic-loading files; regenerated with bindgen 0.73.2.

## v0.6.0 -- 2026-08-15

### API Breaking

- `cblas_[sdcz]geadd` gained `CTRANS_A` and `CTRANS_C` arguments, and BLAS `[sdcz]geadd_` gained two trailing `transa`/`transc` character pointers, following the upstream OpenBLAS 0.3.34 GEADD signature change.

### Enhancements

- Updated vendored headers to OpenBLAS v0.3.34. New CBLAS functions: `openblas_set_xerbla` (with `openblas_xerbla_handler` typedef), `cblas_[sdcz]gemm_batch_strided`, `cblas_bgemv`, `cblas_bgemm`, `cblas_sbgemm_batch_strided`, `cblas_shgemm`. New BLAS functions: `bscal_`, `bgemv_`, `shgemv_`, `shgemm_`, `bgemm_`. New type `hfloat16` (resolved as `u16` by the generation toolchain).

### Fix

- Fixed `quad_precision` build failure. The generator now injects `core::ffi::c_ulong` in the `xdouble` struct instead of `::core::os::raw::c_ulong`, which no longer resolves on current rustc.

## v0.5.1 -- 2026-02-28

Maintenance release: version bump only.

## v0.5.0 -- 2025-08-26

### API Breaking

- The `dynamic_loading` cargo feature is no longer enabled by default.

## v0.4.5 -- 2025-08-05

### Enhancements

- Updated panic information.

## v0.4.4 -- 2025-07-30

### Documentation

- Documentation update.

## v0.4.3 -- 2025-07-29

### API Breaking

- The CBLAS enums now come from the `rstsr-cblas-base` crate.

## v0.4.2 -- 2025-07-29

### Enhancements

- The CBLAS enums are generated from the new `rstsr-cblas-base` crate.

## v0.4.1 -- 2025-07-27

### Fix

- Fixed the error printing of module information.

## v0.4.0 -- 2025-07-25

### API Breaking

- Dynamic loading is supported and enabled by default.

### Enhancements

- Added `omp_set_num_threads` and `omp_get_max_threads` for convenience.

## v0.3.1 -- 2025-04-15

### Fix

- Fixed the ILP64 integer type in the bindings.

## v0.3.0 -- 2025-04-14

Initial release: `cblas` and `f77blas` bindings of OpenBLAS v0.3.29.
