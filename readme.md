# FFI bindings for math-related libraries

This project is a collection of (yet another) math-related libraries FFI bindings.

This project is originally intended to serve rust tensor toolkit [RSTSR](https://github.com/RESTGroup/rstsr) and rust electronic structure toolkit [REST](https://gitee.com/RESTGroup/rest). However, though there's `rstsr` in FFI binding names, this repository is technically not related to RSTSR (no dependencies related to RSTSR or its components).

## Current bindings

| crate | crate version | FFI library | FFI version |
|--|--|--|--|
| rstsr-cblas-base | [![Crate](https://img.shields.io/crates/v/rstsr-cblas-base.svg)](https://crates.io/crates/rstsr-cblas-base) |
| rstsr-lapack-ffi | [![Crate](https://img.shields.io/crates/v/rstsr-lapack-ffi.svg)](https://crates.io/crates/rstsr-lapack-ffi) | [Reference LAPACK](https://github.com/Reference-LAPACK/lapack) (Netlib) | v3.12.1 |
| rstsr-openblas-ffi | [![Crate](https://img.shields.io/crates/v/rstsr-openblas-ffi.svg)](https://crates.io/crates/rstsr-openblas-ffi) | [OpenBLAS](https://github.com/OpenMathLib/OpenBLAS/) (Goto -> Zhang -> Community) | v0.3.34 |
| rstsr-mkl-ffi | [![Crate](https://img.shields.io/crates/v/rstsr-mkl-ffi.svg)](https://crates.io/crates/rstsr-mkl-ffi) | [Intel oneAPI MKL](https://www.intel.com/content/www/us/en/developer/tools/oneapi/base-toolkit-download.html) (Math Kernel Library) | 2026.2 |
| rstsr-blis-ffi | [![Crate](https://img.shields.io/crates/v/rstsr-blis-ffi.svg)](https://crates.io/crates/rstsr-blis-ffi) | [BLIS](https://github.com/flame/blis), [FLAME](https://github.com/flame/libflame) (Univ Texas, SHPC group) | v2.0 |
| rstsr-aocl-ffi | [![Crate](https://img.shields.io/crates/v/rstsr-aocl-ffi.svg)](https://crates.io/crates/rstsr-aocl-ffi) | [AOCL](https://www.amd.com/en/developer/aocl.html) (AMD Optimizing CPU Libraries) | v6.0.1 |
| rstsr-kml-ffi | [![Crate](https://img.shields.io/crates/v/rstsr-kml-ffi.svg)](https://crates.io/crates/rstsr-kml-ffi) | [KML](https://www.hikunpeng.com/zh/developer/boostkit/library/detail?subtab=%E6%95%B0%E5%AD%A6%E5%BA%93) (Huawei Kunpeng Math Library) | v24.0.0 |
| rstsr-accelerate-ffi | [![Crate](https://img.shields.io/crates/v/rstsr-accelerate-ffi.svg)](https://crates.io/crates/rstsr-accelerate-ffi) | [Apple Accelerate](https://developer.apple.com/documentation/accelerate) (vecLib), macOS only | macOS SDK 26.5 |

## Motivation

Motivation of this repository, is that we want some of the following features:

- **Dynamic loading support**. We support either usual FFI (requires library linking) or dynamic loading (load library in runtime) by switching crate feature `dynamic_loading`. Dynamic loading scheme is not the default, and should be enabled manually.
- **Preprocessor directives support**. This is especially for `ILP64`, where integers can be `int`, `int32_t` or `int64_t`, which will also affect signature in FFI bindings.
- **Utilities from BLAS distributions**. For example, To use BLAS with proper threading, we may need to use utilities that is written from BLAS distributions, instead of reference (netlib) BLAS.
- **Additional BLAS extensions**. Many current BLAS implementations have some useful BLAS extensions (such as batched gemm, complex gemm3m, half-precision gemm, i/omatcopy, etc.). Some of these extensions may be essential (more than non-negligible) to efficiency (such as application in machine learning). However, it is difficult (or not very proper) to declare these BLAS extensions in one crate.

Not all BLAS distributions agree with the same API convention for the points list above. As a result, we cannot simply rely on a single FFI binding crate to cover all these aspects, but need to implement for each BLAS distribution.

Babel tower is awesome for sure, however, when it is not built, we'd better still do something dirty and quick.

## Limitations

- This project just perform FFI bindings. No safe wrappers (especially for any computationally intensive working functions). Possibly minimal utility wrappers (such as results) in future, but that will not be promised.
- We will probably only implement the latest version. Since it is FFI, non-existed function will not cause compile error if not linked; so whenever there is no API breaking changes, latest version should always fulfill demands of FFI callers. It is clearly better that FFI are also versioned along with FFI, so if you encountered problems or inconvenience related to library version, please raise issue for that.

## Compile time and disk consumption

If you encounter large compile time or disk consumption, add these lines to the `Cargo.toml` of
your workspace, once per binding crate you use. They only take effect where your workspace is the
build root: a profile inside these crates' own `Cargo.toml` never reaches your build.

```toml
[profile.dev.package.rstsr-openblas-ffi]   # repeat per crate
incremental = false   # removes 46–70 % of the target directory of a cold debug build
debug = false         # halves the rlib
```

Measured on cold `dynamic_loading` debug builds of these crates: the incremental cache is 57–86 % of
the target directory, and these two lines remove 46–70 % of it (AOCL with FLAME and LAPACKE: 493 MB
→ 149 MB; oneAPI MKL: 107 MB → 58 MB).

## License

This project is licensed to Apache v2.

It should be noted that, this project includes some headers directly copied from other open-source or closed-source libraries. These files should be considered to have its original license. We include these files only for convenience/clarification and for FFI binding generation, but not actually using these files.
- Netlib (reference) LAPACK: BSD-3-Clause
- OpenBLAS: BSD-3-Clause
- oneMKL (of oneAPI): Intel Simplified Software License (Version October 2022)
- BLIS: BSD-3-Clause
- AOCL: Mostly BSD-3-Clause
- KML: Kunpeng BoostKit License Agreement 2.0
- Apple Accelerate (macOS SDK headers): Apple SDK licence

### Note on licenses

For Apache, BSD-3, or Intel Simplified Software License, it is not so easy to breach license restrictions, if you just use them for academic purpose or efficiency benchmark in the domain of scientific computation.

However, **Kunpeng BoostKit License Agreement is a relatively restrictive license**. Even usual scientific computation user can breach license in some cases, for example:
- 3.1 Without Huawei's prior written consent, you shall not sell, rent, lend, share, disclose, sublicense, or distribute all or part of the Kunpeng BoostKit to third parties for profit purposes.
    - Please do not use `rstsr-kml-ffi` for profiting products, unless consented by Huawei.
- 3.2.7 Disclosing Kunpeng BoostKit-related data, including but not limited to performance evaluation data, without Huawei's written consent;
    - Do not perform efficiency benchmark with `rstsr-kml-ffi`, unless consented by Huawei.
