# Changelog

## v0.5.1 -- 2026-12-12

### Dev infrastructure

- Bindings regenerated with the workspace's Rust `bindings_generator`; the declared API is unchanged.

## v0.5.0 -- 2026-12-07

### API Breaking

- Each module is now a crate-owned `mod.rs` (glue), a crate-independent `ffi_content.rs` (the bindings, current cudarc `sys` style) and a crate-local `loader.rs` (the crate-specific dynamic-loading facts). Functions are `unsafe fn` wrappers with the same signatures in both modes; `DyLoadLib`, `dyload_lib()` and `__libraries*` are removed; `loaded_library_paths()` of each module reports the loaded libraries. The module constants `MOD_NAME`, `LIB_NAME`, `LIB_NAME_SHOW` and `LIB_NAME_LINK` remain public.
- Data globals become accessor functions.

### Enhancements

- Loading is lazy and per symbol; a missing symbol or an unfulfilled probe is reported with the module and the loaded library paths. `try_lookup_ptr()` offers a fallible lookup of any symbol. The load probes are representative symbols per module (missing functions are reported when called); the `libaoclutils.so` loader-path hint is kept.
- `lapack` and `lapacke` keep their bindings shared with `rstsr-lapack-ffi` (their `ffi_content.rs` is a symlink), but their `mod.rs` and `loader.rs` are crate-owned, so dynamic loading still loads AOCL FLAME rather than netlib LAPACK.

### Documentation

- Crate structure, default-feature list and profile guidance corrected for the three-file form.

### Dev infrastructure

- `scripts/perform_bindgen.py --check` regenerates and compares the committed output; the script prints the bindgen version.

## v0.4.0 -- 2026-12-02

### API Breaking

- Updated vendored headers and bindings to AOCL 6.0.1 (component libraries 6.0.0). `blis` no longer declares the AOCL-DLP low-precision GEMM API: upstream moved it from `blis.h` into the separate `aocl_dlp.h`, which this crate does not bind. That drops about 460 `lpgemm_*`/`aocl_gemm_*`/`aocl_batch_gemm_*`/`aocl_reorder_*` functions plus 72 related items in `blis`'s `ffi_base` (`lpgemm_*`, `aocl_post_op*`, `bfloat16`, `pack*`/`unpack*` types and the DLP tuning constants). About 40 internal Zen 4 `dgemv` kernel variants (`bli_dgemv_*_zen4_int_*`) were dropped as part of the same kernel restructure, and `flame` renamed the `FLA_DGEQRF_MT_*` tuning constants to `FLA_GEQRF_MT_*` (plus `FLA_DGESVD_SMALL_SIZE_THRESH{0,1,2}` removed).

### Enhancements

- `blis` gains the `cblas_[sdcz]imatcopy`/`omatcopy` family and the BLIS 6.0 Zen 5/Zen 6 and `gemvst` kernel declarations; `flame` gains 44 namespaced entries and loses none.

### Documentation

- Documented that `libflame.so` depends on AOCL's `libaoclutils.so` (5.3 and later), so dynamic loading of `flame` also needs that library on the loader path, and added the hint to the `lapack`/`lapacke` dynamic-loading panic message.

## v0.3.0 -- 2026-10-03

### API Breaking

- Updated vendored headers and bindings to AOCL 5.3.0. libflame types widened: `FLA_Error` and `FLA_Dimension` are now `int64_t` (was `int`), `fla_dim_t` is `int64_t`, and `logical` is an alias of `aocl_int_t`; the complex helper types are now aliases of `scomplex_`/`dcomplex_` structs (`complex`/`doublecomplex` renamed to `scomplex`/`dcomplex`). In `blis`, upstream removed or renamed 255 functions (Zen kernel renames such as `*_zen_int10` -> `*_zen_int_10`, AVX-512 kernel restructure, `bli_arch_*` query/logging moved to library-internal declarations) and dropped the `Bool` type, `dgemv_ker_ft` (split into `dgemv_ker_ft_conja`/`_transa`), `FEATURE_DATAPATH_FP128/256/512` and a few `AOCL_DTL_*`/`BLIS_SMALL_MATRIX_*` constants.

### Enhancements

- Bindings now cover what AOCL 5.3 headers newly expose: `flame` gains the namespaced `aocl_lapack_*`/`aocl_blas_*` interfaces (about 8.4k functions, all resolved by `libflame`), `blis` gains the `lpgemm` (DLP) declarations and Zen 4/5 kernels. The `lpgemm` entry points are implemented in `libaocl-dlp`, not `libblis`; dynamic loading leaves them unresolved unless that library is loaded.

### Fix

- `gen_flame.py` removed the generated `integer`/`uinteger` aliases by exact string match; AOCL 5.3 changed the typedef target (`int` -> `int32_t`), silently defeating that patch and shadowing the ILP64-aware aliases from `blis_types`. The patch is now a regex and asserts the aliases are gone.

### Dev infrastructure

- Regenerated with `bindgen` 0.73.2 (was 0.71.1; the `__BindgenBitfieldUnit` helper it emits for glibc headers is covered by crate-level clippy allows).

## v0.2.1 -- 2026-02-28

### Fix

- Fixed the build without the `dynamic_loading` feature: the module constants `MOD_NAME`, `LIB_NAME`, `LIB_NAME_SHOW` and `LIB_NAME_LINK` are now public.

## v0.2.0 -- 2025-08-26

### API Breaking

- The `dynamic_loading` cargo feature is no longer enabled by default.

## v0.1.1 -- 2025-08-05

### Enhancements

- Updated panic information.

## v0.1.0 -- 2025-07-30

Initial release: `blis`, `flame`, `lapack` and `lapacke` bindings of AOCL 5.1.
