# # Bindgen of AOCL BLIS and FLAME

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

# Per-module dynamic-loading facts, emitted into each module's `loader.rs`.
# AOCL ships unversioned, un-suffixed names, so the loader takes the explicit
# link name rather than the generic integer-width variants.
_NAMES = """\
        candidates.push(format!("{DLL_PREFIX}{LIB_NAME_LINK}{DLL_SUFFIX}"));"""

LOADER_BY_MODULE = {
    "blis": dict(
        lib_name="AOCL_BLIS",
        show="AOCL Multi-threaded BLIS",
        link="blis-mt",
        variants=[],
        probe="bli_thread_set_num_threads",
        keep_all=True,
        extra_candidates=_NAMES,
    ),
    "flame": dict(
        lib_name="AOCL_FLAME",
        show="AOCL FLAME",
        link="flame",
        variants=[],
        probe="FLA_Check_num_threads",
        keep_all=True,
        extra_candidates=_NAMES,
    ),
    "lapack": dict(
        lib_name="AOCL_FLAME",
        show="AOCL FLAME (lapack)",
        link="flame",
        variants=[],
        probe="dsyevd_",
        keep_all=True,
        extra_candidates=_NAMES,
    ),
    "lapacke": dict(
        lib_name="AOCL_FLAME",
        show="AOCL FLAME (lapacke)",
        link="flame",
        variants=[],
        probe="LAPACKE_dsyevd",
        keep_all=True,
        extra_candidates=_NAMES,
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


path_cwd = os.path.abspath(os.getcwd())

path_header = f"{path_cwd}/../header"
path_temp = f"{path_cwd}/tmp"
path_out = f"{path_cwd}/.."

shutil.rmtree(path_temp, ignore_errors=True)
shutil.copytree(path_header, path_temp)
os.chdir(path_temp)

# ## BLIS

with open("blis.h", "r") as f:
    token = f.read()

# the vendored header is parsed standalone; omp.h is not part of the binding
token = token.replace("#include <omp.h>", "")

with open("blis_rstsr.h", "w") as f:
    f.write(token)

subprocess.run([
    "bindgen",
    "blis_rstsr.h", "-o", "blis.rs",
    "--allowlist-file", "blis_rstsr.h",
    "--default-enum-style", "rust",
    "--no-layout-tests",
    "--use-core",
    "--merge-extern-blocks",
])

with open("blis.rs", "r") as f:
    token_lines = f.readlines()

token = """

pub use crate::blis_types::*;

"""
for line in token_lines:
    if "BLIS_INT_TYPE_SIZE" in line:
        continue
    if "BLIS_BLAS_INT_TYPE_SIZE" in line:
        continue
    if "pub type f77_int" in line:
        continue
    token += line

token = token.replace("::core::ffi::", "").replace("::core::option::", "")

# the CBLAS enums come from `rstsr-cblas-base`
token = re.sub(r"\#\[repr[^=]*CBLAS_LAYOUT {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_TRANSPOSE {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_UPLO {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_DIAG {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_SIDE {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_ORDER {[^#]*?}", "", token)

write_module("blis", token)

# ## FLAME

with open("FLAME.h", "r") as f:
    token = f.read()

# the vendored header expects the AOCL copy of omp.h
token = token.replace("#include <omp.h>", '#include "omp.h"')

with open("FLAME_rstsr.h", "w") as f:
    f.write(token)

subprocess.run([
    "bindgen",
    "FLAME_rstsr.h", "-o", "flame.rs",
    "--allowlist-file", "FLAME_rstsr.h",
    "--default-enum-style", "rust",
    "--no-layout-tests",
    "--use-core",
    "--merge-extern-blocks",
])

with open("flame.rs", "r") as f:
    token = f.read()

token = token.replace("::core::ffi::", "").replace("::core::option::", "")
# `integer`/`uinteger` come from `crate::blis_types` (cfg-selected for ILP64);
# match any target type - upstream changed `int` to `int32_t` in AOCL 5.3.
token = re.sub(r"pub type (?:integer|uinteger) = [^;]+;", "", token)
assert "pub type integer = " not in token and "pub type uinteger = " not in token
token = "pub(crate) use crate::blis_types::*;\n\n" + token

write_module("flame", token)

# ## LAPACK / LAPACKE

# The bindings are symlinked to `rstsr-lapack-ffi`; the crate-owned `mod.rs`
# glue and the crate-local loader are generated here, so the shared modules
# still load AOCL FLAME.
write_shared("lapack")
write_shared("lapacke")

# ## Check mode (`--check`)

MODULES = ["blis", "flame", "lapack", "lapacke"]
SHARED = ["lapack", "lapacke"]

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

for name in ["blis", "flame"]:
    shutil.rmtree(f"{path_out}/src/{name}", ignore_errors=True)
    shutil.copytree(f"{path_temp}/{name}", f"{path_out}/src/{name}")

for name in SHARED:
    shutil.rmtree(f"{path_out}/src/{name}", ignore_errors=True)
    os.makedirs(f"{path_out}/src/{name}")
    shutil.copy(f"{path_temp}/{name}/mod.rs", f"{path_out}/src/{name}/mod.rs")
    shutil.copy(f"{path_temp}/{name}/loader.rs", f"{path_out}/src/{name}/loader.rs")
    target = f"../../../rstsr-lapack-ffi/src/{name}/ffi_content.rs"
    os.symlink(target, f"{path_out}/src/{name}/ffi_content.rs")

subprocess.run(["cargo", "fmt", "-p", "rstsr-aocl-ffi"])
