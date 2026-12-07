# # Bindgen of KML (kblas and service)

# This python file can also be opened by Jupyter notebook with jupytext extension.

import subprocess
import os
import shutil
import re
import filecmp

import sys
sys.path.append("../..")
import util_dyload

# binding provenance; must match the pinned CI version
subprocess.run(["bindgen", "--version"])

# Per-module dynamic-loading facts. `blas` and `lapack` share the bindings
# from `rstsr-lapack-ffi`; `kblas` and `service` own theirs.
LOADER_BY_MODULE = {
    "blas": dict(
        lib_name="KML_BLAS",
        show="KML BLAS (either in kblas or klapack_full)",
        link="klapack_full",
        variants=[],
        probe="dgemm_",
        keep_all=True,
        extra_candidates="""\
        candidates.extend([
            format!("{DLL_PREFIX}{LIB_NAME_LINK}{DLL_SUFFIX}"),
            format!("{DLL_PREFIX}kblas{DLL_SUFFIX}"),
        ]);""",
    ),
    "lapack": dict(
        lib_name="KML_LAPACK",
        show="KML LAPACK (should be built to klapack_full)",
        link="klapack_full",
        variants=[],
        probe="dsyevd_",
        keep_all=True,
        extra_candidates="""\
        candidates.push(format!("{DLL_PREFIX}{LIB_NAME_LINK}{DLL_SUFFIX}"));""",
    ),
    "kblas": dict(
        lib_name="KML_KBLAS",
        show="KML KBLAS (CBLAS within)",
        link="klapack_full",
        variants=[],
        probe="cblas_dgemm",
        keep_all=True,
        extra_candidates="""\
        candidates.extend([
            format!("{DLL_PREFIX}{LIB_NAME_LINK}{DLL_SUFFIX}"),
            format!("{DLL_PREFIX}kblas{DLL_SUFFIX}"),
        ]);""",
    ),
    "service": dict(
        lib_name="KML_SERVICE",
        show="KML service",
        link="klapack_full",
        variants=[],
        probe="KmlSetNumThreads",
        keep_all=True,
        extra_candidates="""\
        candidates.extend([
            format!("{DLL_PREFIX}{LIB_NAME_LINK}{DLL_SUFFIX}"),
            format!("{DLL_PREFIX}kservice{DLL_SUFFIX}"),
        ]);""",
    ),
}


def write_module(name, token):
    """Write an owned module: glue, shared bindings and the crate-local loader."""
    shutil.rmtree(name, ignore_errors=True)
    os.makedirs(name)
    with open(f"{name}/mod.rs", "w") as f:
        f.write(util_dyload.dyload_mod_rs())
    with open(f"{name}/ffi_content.rs", "w") as f:
        f.write(util_dyload.dyload_ffi_content(token))
    with open(f"{name}/loader.rs", "w") as f:
        f.write(util_dyload.dyload_loader(LOADER_BY_MODULE[name]))


def write_shared(name):
    """Write the glue and crate-local loader of a module whose `ffi_content.rs` is a symlink."""
    shutil.rmtree(name, ignore_errors=True)
    os.makedirs(name)
    with open(f"{name}/mod.rs", "w") as f:
        f.write(util_dyload.dyload_mod_rs())
    with open(f"{name}/loader.rs", "w") as f:
        f.write(util_dyload.dyload_loader(LOADER_BY_MODULE[name]))


def bindgen(header, output):
    subprocess.run([
        "bindgen",
        header, "-o", output,
        "--allowlist-file", header,
        "--default-enum-style", "rust",
        "--no-layout-tests",
        "--use-core",
        "--merge-extern-blocks",
    ])


path_cwd = os.path.abspath(os.getcwd())

path_header = f"{path_cwd}/../header"
path_temp = f"{path_cwd}/tmp"
path_out = f"{path_cwd}/.."

shutil.rmtree(path_temp, ignore_errors=True)
shutil.copytree(path_header, path_temp)
os.chdir(path_temp)

# ## KBLAS

with open("kblas.h", "r") as f:
    token = f.read()

# ARM __fp16 to GCC
token = token.replace("__fp16", "_Float16")

with open("kblas_rstsr.h", "w") as f:
    f.write(token)
bindgen("kblas_rstsr.h", "kblas.rs")

with open("kblas.rs", "r") as f:
    token = f.read()

token = token.replace("::core::ffi::", "").replace("::core::option::", "")

# simplify: remove definitions of complex, fp16 and the CBLAS enums
token = re.sub(r"#\[derive[^=]*?struct __BindgenComplex<T> {[^=]*?}", "", token)
token = re.sub(r"#\[derive[^=]*?struct __BindgenFloat16[^;]*?;", "", token)
token = token.replace("__BindgenComplex<f32>", "Complex<f32>")
token = token.replace("__BindgenComplex<f64>", "Complex<f64>")
token = token.replace("__BindgenFloat16", "f16")

token = token.replace("pub use self::CBLAS_LAYOUT as CBLAS_ORDER;", "")
token = token.replace("pub use self::CBLAS_ORDER as CBLAS_LAYOUT;", "")
token = re.sub(r"\#\[repr[^=]*CBLAS_LAYOUT {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_ORDER {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_TRANSPOSE {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_UPLO {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_DIAG {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_SIDE {[^#]*?}", "", token)

# remove ilp64 definitions; use the crate-wide alias
token = re.sub(r"pub type BLASINT\b.*?;", "", token)
token = re.sub(r"\bBLASINT\b", "blas_int", token)

token = "pub use crate::kml_types::*;\n\n" + token

write_module("kblas", token)

# ## SERVICE

bindgen("kml_service.h", "kml_service.rs")

with open("kml_service.rs", "r") as f:
    token = f.read()

write_module("service", token)

# ## BLAS / LAPACK

# Their bindings are symlinked to `rstsr-lapack-ffi`; the glue and loader are
# generated here, so the shared modules load KML.
write_shared("blas")
write_shared("lapack")

# ## Check mode (`--check`)

MODULES = ["blas", "lapack", "kblas", "service"]
SHARED = ["blas", "lapack"]

if "--check" in sys.argv:
    drifted = []
    for name in SHARED:
        target = f"{path_out}/../rstsr-lapack-ffi/src/{name}/ffi_content.rs"
        if not os.path.exists(target):
            sys.exit(f"missing {target}; run the rstsr-lapack-ffi generator first")
        shutil.copy(target, f"{path_temp}/{name}/ffi_content.rs")
    for name in MODULES:
        for entry in sorted(os.listdir(f"{path_temp}/{name}")):
            if entry == "ffi_content.rs" and name in SHARED:
                continue
            path_generated = f"{path_temp}/{name}/{entry}"
            subprocess.run(["rustfmt", "--edition", "2021", path_generated], check=True)
            path_current = f"{path_out}/src/{name}/{entry}"
            if not os.path.exists(path_current):
                drifted.append(f"src/{name}/{entry} (missing)")
            elif not filecmp.cmp(path_generated, path_current, shallow=False):
                drifted.append(f"src/{name}/{entry} (differs)")
    for name in SHARED:
        path_mod = f"{path_out}/src/{name}/mod.rs"
        if os.path.islink(path_mod):
            drifted.append(f"src/{name}/mod.rs (crate-owned file expected, found a symlink)")
        path_link = f"{path_out}/src/{name}/ffi_content.rs"
        target = f"../../../rstsr-lapack-ffi/src/{name}/ffi_content.rs"
        if not os.path.islink(path_link) or os.readlink(path_link) != target:
            drifted.append(f"src/{name}/ffi_content.rs (not a symlink to {target})")
    if drifted:
        print("bindings drifted from the committed output:")
        for item in drifted:
            print(f"  {item}")
        sys.exit(1)
    print("all bindings up to date")
    sys.exit(0)

# ## Move FFI binding files to output

for name in ["kblas", "service"]:
    shutil.rmtree(f"{path_out}/src/{name}", ignore_errors=True)
    shutil.copytree(f"{path_temp}/{name}", f"{path_out}/src/{name}")

for name in SHARED:
    shutil.rmtree(f"{path_out}/src/{name}", ignore_errors=True)
    os.makedirs(f"{path_out}/src/{name}")
    shutil.copy(f"{path_temp}/{name}/mod.rs", f"{path_out}/src/{name}/mod.rs")
    shutil.copy(f"{path_temp}/{name}/loader.rs", f"{path_out}/src/{name}/loader.rs")
    target = f"../../../rstsr-lapack-ffi/src/{name}/ffi_content.rs"
    os.symlink(target, f"{path_out}/src/{name}/ffi_content.rs")

subprocess.run(["cargo", "fmt", "-p", "rstsr-kml-ffi"])
