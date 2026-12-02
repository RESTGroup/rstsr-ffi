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

The dynamic loading will try to find the framework when your program initializes. Accelerate ships
with macOS, so the default candidates are the framework paths themselves; the first one that loads
and has the expected symbol wins:

- `/System/Library/Frameworks/Accelerate.framework/Versions/A/Accelerate`;
- `/System/Library/Frameworks/Accelerate.framework/Versions/Current/Accelerate`;
- `/System/Library/Frameworks/Accelerate.framework/Accelerate`;
- the same two candidates for `vecLib.framework/vecLib`.

To override the library to be loaded, set these shell environmental variables to the dynamic library
path:

- `RSTSR_DYLOAD_ACCELERATE` for all four modules of this crate;
- `RSTSR_DYLOAD`, used when the module-specific variable is unset.

If you encountered large compile time or disk consumption, you may consider add these lines in your
Cargo.toml:

```toml
[profile.dev.package.rstsr-accelerate-ffi]
opt-level = 0
debug = false
```

## Crate structure

- `header`: Header files copied from the macOS SDK (see `header/PROVENANCE.md`).
- `scripts`: Script to generate FFI bindgens.
- `src`: FFI bindings:
    - `blas`
    - `cblas`
    - `lapack`
    - `thread_api`
- In each bindgens, the following files are automatically generated by scripts:
    - `ffi_base.rs`: Basic type, enum, struct definitions.
    - `ffi_extern.rs`: Unsafe extern "C" bindgen functions. Only activated when not dynamic loading.
    - `dyload_struct.rs`: Struct `Lib` for dynamic loading.
    - `dyload_initializer.rs`: The initialization function of `Lib` for dynamic loading.
    - `dyload_compatible.rs`: Unsafe bindgen function that is compatible to that of `ffi_extern.rs`.
      Only activated when dynamic loading.

The bindings are generated, not written by hand. To regenerate them, install `bindgen` 0.73.2 and a
python with `tree_sitter` (a virtual environment is enough), then

```bash
cd scripts && python perform_bindgen.py
```

The script asserts the expected surface (2054 LAPACK / 159 CBLAS / 151 BLAS / 2 threading functions,
one link name each) before it writes anything, so an SDK change that alters the interface shows up as
a failed assertion rather than as a silent diff.

## Changelog

- v0.1.0

    - Initial release: BLAS, CBLAS, LAPACK and threading API bindings of the new Accelerate
      interface (macOS SDK 26.5, LAPACK v3.12.0).

## License

This project is licensed to Apache v2.

The headers in `header/` are copied from the Apple SDK. They are included only for convenience and
for FFI binding generation, not actually used at build time; they remain under Apple's licence.
