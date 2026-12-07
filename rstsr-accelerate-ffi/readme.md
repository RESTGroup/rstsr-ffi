# Apple Accelerate FFI bindings

This crate contains FFI bindings to the BLAS, CBLAS, LAPACK and BLAS-threading APIs of Apple's
[Accelerate](https://developer.apple.com/documentation/accelerate) framework (vecLib), for macOS.

Current FFI version is **macOS SDK 26.5** (vecLib-1126.100), whose new LAPACK interface is
**LAPACK v3.12.0**. The bindings target that interface — the one enabled by `ACCELERATE_NEW_LAPACK`,
whose symbols carry a `$NEWLAPACK` suffix — and not the legacy interface (LAPACK v3.2.1), which is
still what most pre-existing bindings use.

This crate is not an official Apple project. It is originally intended to serve rust tensor toolkit
[RSTSR](https://github.com/RESTGroup/rstsr) and rust electronic structure toolkit
[REST](https://gitee.com/RESTGroup/rest).

- **Audience**: Anyone who wants BLAS and LAPACK on macOS may find it useful, not only RSTSR or REST
  program developers.
- **Pure extern or dynamic loading**: This crate supports either pure extern (usual FFI, requires
  linking against the framework) or dynamic loading, by cargo feature `dynamic_loading`.
- **Same declarations as netlib**: The C identifiers of the new interface equal the netlib ones, so
  code written against `rstsr-lapack-ffi` compiles against this crate without changes. Only the link
  names differ, and those are handled by the bindings.

## Platform

The crate **compiles on any platform** and documents on any platform; the declarations are plain
`extern` items. Only *linking* needs macOS: `lib.rs` carries
`#[cfg_attr(target_os = "macos", link(name = "Accelerate", kind = "framework"))]`, so a program that
calls into the bindings fails at link time (or at dynamic-load time) on a non-macOS host, exactly as
the other crates of this workspace do when their library is absent.

Running the bindings requires **macOS 15.0 or later**: `BLASSetThreading` and `BLASGetThreading` are
`API_AVAILABLE(macos(15.0))`, and they are part of the default feature set. The new LAPACK interface
itself is available since macOS 13.3, so a build with `default-features = false, features = ["blas",
"cblas", "lapack"]` works on older systems; that configuration is not the supported one.

## Modules

- `blas`: the BLAS routines of `blas_new.h` (151 functions). Note that Apple declares `?dotc_` and
  `?dotu_` as subroutines taking the complex result as first argument, unlike netlib's
  value-returning form; the binding follows Apple.
- `cblas`: the CBLAS routines of `cblas_new.h` (159 functions). The `CBLAS_*` enums are re-exported
  from `rstsr-cblas-base`, so a matrix layout or transpose flag is the same type in every crate of
  this workspace.
- `lapack`: the LAPACK routines of `lapack.h` (2054 functions), including the `__LAPACK_*_func_ptr`
  callback types used by the expert drivers.
- `thread_api`: `BLASSetThreading`, `BLASGetThreading` and `BLAS_THREADING`, a per-thread
  single/multi-threaded switch (macOS 15.0+). It sets no thread count; what a caller does with that
  switch belongs to the caller.

## Cargo features

Default features:

- `blas`: Include BLAS bindgens.
- `cblas`: Include CBLAS bindgens.
- `lapack`: Include LAPACK bindgens.
- `thread_api`: Include the BLAS threading API bindgens.

Optional features:

- `dynamic_loading`: Supports dynamic loading.
- `ilp64`: Use `int64_t` for dimension specification, or lapack error code types if this feature
  specified. Otherwise, use `int32_t`. The declarations do not change; only the link name does
  (`$NEWLAPACK$ILP64` instead of `$NEWLAPACK`).
- `lp64_as_int`: Use `core::ffi::c_int` instead of `int32_t` for the integer type. This is a no-op on
  macOS, where the two types are the same; it is provided for symmetry with the other crates.

## Dynamic loading

If you want to use dynamic loading, please enable cargo feature `dynamic_loading` when cargo build.

Loading is lazy: the framework is found and probed on the first call into a module, not at program
start. The probe is the symbol the module actually looks up (`dgemm$NEWLAPACK`, `cblas_dgemm$NEWLAPACK`
or `dgesv$NEWLAPACK`, or their `$NEWLAPACK$ILP64` form with the `ilp64` feature), so a library that
provides only the other interface is rejected at load time instead of at the first call. A symbol is
resolved on first use. Accelerate ships with macOS, so the default candidates are the framework paths
themselves; every candidate that loads is kept (the first one is used):

- `/System/Library/Frameworks/Accelerate.framework/Versions/A/Accelerate`;
- `/System/Library/Frameworks/Accelerate.framework/Versions/Current/Accelerate`;
- `/System/Library/Frameworks/Accelerate.framework/Accelerate`;
- the same two candidates for `vecLib.framework/vecLib`.

To override the library to be loaded, set these shell environmental variables to the dynamic library
path:

- `RSTSR_DYLOAD_ACCELERATE` for all four modules of this crate;
- `RSTSR_DYLOAD`, used when the module-specific variable is unset.

If you encounter large compile time or disk consumption, add these lines to the `Cargo.toml` of
your workspace. They only take effect where your workspace is the build root: a profile inside this
crate's own `Cargo.toml` never reaches your build.

```toml
[profile.dev.package.rstsr-accelerate-ffi]
incremental = false   # removes 46–70 % of the target directory of a cold debug build
debug = false         # halves the rlib
```

Measured on cold `dynamic_loading` debug builds of the bindings in this repository: the incremental
cache is 57–86 % of the target directory, and these two lines remove 46–70 % of it (AOCL with FLAME
and LAPACKE: 493 MB → 149 MB; oneAPI MKL: 107 MB → 58 MB).

## Crate structure

- `header`: Header files copied from the macOS SDK (see `header/PROVENANCE.md`).
- `scripts`: Script to generate FFI bindgens.
- `src`: FFI bindings, one module per directory (`blas`, `cblas`, `lapack`, `thread_api`).
- In each module, the following files are generated by the crate's script:
    - `mod.rs`: Crate-owned glue: `MOD_NAME`, `mod ffi_content` with a re-export, and `mod loader` with the module constants and loader entry points. Not symlinked.
    - `ffi_content.rs`: The crate-independent bindings: types as bindgen wrote them, one `unsafe` wrapper per function (lazy per-symbol lookup under `dynamic_loading`, linked symbol otherwise), and one accessor per data global.
    - `loader.rs`: The crate-specific dynamic-loading facts: framework names, candidate paths, probe symbols and panic texts.
    - The legacy five-file set (`ffi_base.rs`, `ffi_extern.rs`, `dyload_struct.rs`, `dyload_initializer.rs`, `dyload_compatible.rs`) is no longer used by this crate.

The bindings are generated, not written by hand. To regenerate them, install `bindgen` 0.73.2 and a
python with `tree_sitter` (a virtual environment is enough), then run this **on macOS** (the script
needs `xcrun` for the SDK path):

```bash
cd scripts && python3 perform_bindgen.py
```

`python3 perform_bindgen.py --check` regenerates and compares the committed output. The script
asserts the expected surface (2054 LAPACK / 159 CBLAS / 151 BLAS / 2 threading functions, one link
name each) before it writes anything, so an SDK change that alters the interface shows up as a failed
assertion rather than as a silent diff.

The committed files are the generator's macOS output (SDK 26.5, `bindgen` 0.73.2, whose stamp is kept
in `ffi_content.rs`). Without a Mac at hand, dispatch the `regenerate the accelerate bindings (macOS)`
workflow: it reruns the generator on a macOS runner, checks that a second run reproduces the first,
and uploads the generated `src/`.

## Changelog

- v0.2.0

    - **API Breaking**: Each module is now a crate-owned `mod.rs` (glue), a crate-independent `ffi_content.rs` (the bindings, current cudarc `sys` style) and a crate-local `loader.rs` (the crate-specific dynamic-loading facts). Functions are `unsafe fn` wrappers with the same signatures in both modes; `DyLoadLib`, `dyload_lib()` and `__libraries*` are removed; `loaded_library_paths()` of each module reports the loaded frameworks. The module constants `MOD_NAME`, `LIB_NAME`, `LIB_NAME_SHOW` and `LIB_NAME_LINK` remain public.
    - **API Breaking**: The crate-root `CRATE_NAME`, `LIB_NAME`, `LIB_NAME_SHOW`, `LIB_NAME_LINK` and the crate-level candidate function are removed; those constants remain public per module.
    - **API Breaking**: The `__LAPACK_*_func_ptr` callback typedefs use bindgen's `Option<unsafe extern "C" fn>` form, as the sibling crates already do; v0.1.0 wrote `Option<extern "C" fn>`.
    - **Enhancements**: Loading is lazy and per symbol; a missing symbol or an unfulfilled probe is reported with the module and the loaded framework paths. `try_lookup_ptr()` offers a fallible lookup of any symbol. The C variadic declarations (`cblas_errprn`, `cblas_xerbla`) keep the named parameters in their wrappers, matching the previous dynamic-loading behavior.
    - **Fixes**: The dynamic-loading probe checks the symbol each module actually looks up (`$NEWLAPACK`, or `$NEWLAPACK$ILP64` with `ilp64`) instead of the legacy identifier, so a new-interface-only library loads and a library without the bound symbols is rejected at load time. `tests/playground.rs` exercises one call per module in both integer widths, where the dynamic-loading steps previously ran no tests.
    - **Dev infrastructure**: `scripts/perform_bindgen.py --check` uses the shared drift checker; the committed bindings are regenerated from the vendored headers on macOS (SDK 26.5, `bindgen` 0.73.2, stamp kept), and `.github/workflows/regenerate-accelerate.yml` does the same on a macOS runner and uploads the result.
    - **Docs**: Crate structure and profile guidance updated for the three-file form.

- v0.1.0

    - Initial release: BLAS, CBLAS, LAPACK and threading API bindings of the new Accelerate
      interface (macOS SDK 26.5, LAPACK v3.12.0).

## License

This project is licensed to Apache v2.

The headers in `header/` are copied from the Apple SDK. They are included only for convenience and
for FFI binding generation, not actually used at build time; they remain under Apple's licence.
