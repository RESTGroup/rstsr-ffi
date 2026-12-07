# # Bindgen of oneAPI MKL

# This python file can also be opened by Jupyter notebook with jupytext extension.

import subprocess
import os
import shutil
import re
import filecmp

from tree_sitter import Language, Parser
import tree_sitter_rust

import sys
sys.path.append("../..")
import util_dyload

# binding provenance; must match the pinned CI version
subprocess.run(["bindgen", "--version"])

# oneAPI MKL is one dispatcher library; the extra candidates mirror the old
# crate-level `get_lib_candidates`: `libmkl_rt` plus the standard install
# directories and `MKL_ROOT` / `MKLROOT`.
_MKL_CANDIDATES = """\
        use std::path::PathBuf;
        let mkl_rt_name = format!("{DLL_PREFIX}{LIB_NAME_LINK}{DLL_SUFFIX}");
        let mut possible_dir_paths = vec![
            PathBuf::from("/usr/lib"),
            PathBuf::from("/usr/local/lib"),
            PathBuf::from("/opt/intel/oneapi/mkl/latest/lib"),
            PathBuf::from("/opt/miniconda3/lib"),
            PathBuf::from(r"C:\\Program Files (x86)\\Intel\\oneAPI\\mkl\\latest\\lib"),
            PathBuf::from(r"D:\\Program Files (x86)\\Intel\\oneAPI\\mkl\\latest\\lib"),
            PathBuf::from(r"C:\\Program Files\\Intel\\oneAPI\\mkl\\latest\\lib"),
            PathBuf::from(r"D:\\Program Files\\Intel\\oneAPI\\mkl\\latest\\lib"),
        ];
        if let Ok(home) = std::env::var("HOME") {
            possible_dir_paths
                .push(PathBuf::from_iter([&home, "intel", "oneapi", "mkl", "latest", "lib"]));
            possible_dir_paths.push(PathBuf::from_iter([&home, "miniconda3", "lib"]));
        }
        if let Ok(mkl_root) = std::env::var("MKL_ROOT") {
            possible_dir_paths.push(PathBuf::from(mkl_root).join("lib"));
        }
        if let Ok(mklroot) = std::env::var("MKLROOT") {
            possible_dir_paths.push(PathBuf::from(mklroot).join("lib"));
        }
        let mut possible_lib_paths = vec![mkl_rt_name.clone()];
        for path in possible_dir_paths {
            possible_lib_paths.push(path.join(&mkl_rt_name).to_string_lossy().into());
        }
        candidates.extend(possible_lib_paths);"""

LOADER_BY_MODULE = {
    "blas": dict(
        lib_name="MKL",
        show="oneAPI MKL",
        link="mkl_rt",
        variants=[],
        probe="dgemm_",
        keep_all=False,
        extra_candidates=_MKL_CANDIDATES,
    ),
    "cblas": dict(
        lib_name="MKL",
        show="oneAPI MKL",
        link="mkl_rt",
        variants=[],
        probe="cblas_dgemm",
        keep_all=False,
        extra_candidates=_MKL_CANDIDATES,
    ),
    "lapack": dict(
        lib_name="MKL",
        show="oneAPI MKL",
        link="mkl_rt",
        variants=[],
        probe="dsyevd_",
        keep_all=False,
        extra_candidates=_MKL_CANDIDATES,
    ),
    "lapacke": dict(
        lib_name="MKL",
        show="oneAPI MKL",
        link="mkl_rt",
        variants=[],
        probe="LAPACKE_dsyevd",
        keep_all=False,
        extra_candidates=_MKL_CANDIDATES,
    ),
    "service": dict(
        lib_name="MKL",
        show="oneAPI MKL",
        link="mkl_rt",
        variants=[],
        probe="MKL_Get_Version",
        keep_all=False,
        extra_candidates=_MKL_CANDIDATES,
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

# ## mkl_types header

# `mkl_types_rstsr.h` is the `#define`-to-`typedef` preprocessed types header
# that every module includes (the old `gen_types.py` produced it in `tmp/`).
with open("mkl_types.h", "r") as f:
    lines = f.readlines()
for n, line in enumerate(lines):
    line = line.strip()
    if not line.startswith("#define"):
        continue
    parts = line.split()
    if len(parts) < 3:
        continue
    if parts[2][0].isdigit():
        continue
    if not parts[2][0].isalpha():
        continue
    if "MKL_CBWR_OFF" in line:
        continue
    lines[n] = f"typedef {' '.join(parts[2:])} {parts[1]};\n"
with open("mkl_types_rstsr.h", "w") as f:
    f.write("".join(lines))

# ## BLAS

with open("mkl_blas.h", "r") as f:
    token = f.read()
token = token.replace("mkl_types.h", "mkl_types_rstsr.h")
with open("mkl_blas_rstsr.h", "w") as f:
    f.write(token)
bindgen("mkl_blas_rstsr.h", "mkl_blas.rs")

with open("mkl_blas.rs", "r") as f:
    token = f.read()

parser = Parser(Language(tree_sitter_rust.language()))
tree = parser.parse(bytes(token.replace("unsafe extern", "extern"), "utf8"))
node_extern = tree.root_node.children[-1]
assert node_extern.type == "foreign_mod_item"

# exclude upper-case functions; the lower-case wrappers get the `_` suffix
nodes_fn = [
    n for n in node_extern.children[1].children
    if n.type == "function_signature_item" and not n.children[2].text.isupper()
]

token = """extern "C" {\n"""
for node_fn in nodes_fn:
    identifier = node_fn.children[2].text.decode()
    token += node_fn.text.decode().replace(identifier, identifier + "_")
token += "}"
token = token.replace("::core::ffi::", "")

token_alias = "\n"
token_alias += "/* #region upper case alias */\n\n"
for node_fn in nodes_fn:
    identifier = node_fn.children[2].text.decode()
    token_alias += f"pub use {identifier}_ as {identifier.upper()};\n"
token_alias += "\n/* #endregion */\n\n"
token_alias += "/* #region lower case with underscore alias */\n\n"
for node_fn in nodes_fn:
    identifier = node_fn.children[2].text.decode()
    token_alias += f"pub use {identifier}_ as {identifier};\n"
token_alias += "\n/* #endregion */\n"

token = "pub use crate::mkl_types::*;\n\n" + token + token_alias
write_module("blas", token)

# ## CBLAS

with open("mkl_cblas.h", "r") as f:
    token = f.read()
token = token.replace("mkl_types.h", "mkl_types_rstsr.h")
with open("mkl_cblas_rstsr.h", "w") as f:
    f.write(token)
bindgen("mkl_cblas_rstsr.h", "mkl_cblas.rs")

with open("mkl_cblas.rs", "r") as f:
    token = f.read()

token = token.replace("::core::ffi::", "").replace("::core::option::", "")
token = "\npub use crate::mkl_types::*;\n\n" + token

token = token.replace("pub type MKL_INT = c_int;", "")
token = token.replace("pub use self::CBLAS_LAYOUT as CBLAS_ORDER;", "")
token = re.sub(r"\#\[repr[^=]*CBLAS_LAYOUT {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_TRANSPOSE {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_UPLO {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_DIAG {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_SIDE {[^#]*?}", "", token)

write_module("cblas", token)

# ## LAPACK

with open("mkl_lapack.h", "r") as f:
    token = f.read()
token = token.replace("mkl_types.h", "mkl_types_rstsr.h")
with open("mkl_lapack_rstsr.h", "w") as f:
    f.write(token)
bindgen("mkl_lapack_rstsr.h", "mkl_lapack.rs")

with open("mkl_lapack.rs", "r") as f:
    token = f.read()

parser = Parser(Language(tree_sitter_rust.language()))
tree = parser.parse(bytes(token.replace("unsafe extern", "extern"), "utf8"))
node_extern = tree.root_node.children[-1]
assert node_extern.type == "foreign_mod_item"

nodes_fn = [n for n in node_extern.children[1].children if n.type == "function_signature_item"]
identifiers = [n.children[2].text.decode() for n in nodes_fn]
identifiers_set = set()
for ident in identifiers:
    ident_trans = ident.lower().replace("_64", "")
    if ident_trans.endswith("_"):
        ident_trans = ident_trans[:-1]
    identifiers_set.add(ident_trans)

token = """extern "C" {"""
identifiers_added = set()
for node_fn in nodes_fn:
    ident = node_fn.children[2].text.decode()
    ident_trans = ident.lower().replace("_64", "")
    if ident_trans.endswith("_"):
        ident_trans = ident_trans[:-1]
    if ident_trans in identifiers_added:
        continue
    identifiers_added.add(ident_trans)
    token += node_fn.text.decode().replace(ident, ident_trans + "_")
token += "}"
token = token.replace("::core::ffi::", "").replace("::core::option::", "")

token_alias = "\n"
token_alias += "/* #region upper case alias */\n\n"
for ident in identifiers_set:
    token_alias += f"pub use {ident}_ as {ident.upper()};\n"
token_alias += "\n/* #endregion */\n\n"
token_alias += "/* #region lower case with underscore alias */\n\n"
for ident in identifiers_set:
    token_alias += f"pub use {ident}_ as {ident};\n"
token_alias += "\n/* #endregion */\n"

nodes_type_select = [
    n for n in tree.root_node.children
    if n.type == "type_item" and "SELECT" in n.children[2].text.decode()
]

token = "pub use crate::mkl_types::*;\n\n" + token + token_alias
for node_type_select in nodes_type_select:
    token += node_type_select.text.decode() + "\n"
token = token.replace("::core::ffi::", "").replace("::core::option::", "")

write_module("lapack", token)

# ## LAPACKE

with open("mkl_lapacke.h", "r") as f:
    token = f.read()
token = token.replace("mkl_types.h", "mkl_types_rstsr.h")
with open("mkl_lapacke_rstsr.h", "w") as f:
    f.write(token)
bindgen("mkl_lapacke_rstsr.h", "mkl_lapacke.rs")

with open("mkl_lapacke.rs", "r") as f:
    token = f.read()

parser = Parser(Language(tree_sitter_rust.language()))
tree = parser.parse(bytes(token.replace("unsafe extern", "extern"), "utf8"))
node_extern = tree.root_node.children[-1]
assert node_extern.type == "foreign_mod_item"
nodes_fn = [n for n in node_extern.children[1].children if n.type == "function_signature_item"]

nodes_type_select = [
    n for n in tree.root_node.children
    if n.type == "type_item" and "SELECT" in n.children[2].text.decode()
]

token = """
pub use crate::mkl_types::*;

pub const LAPACK_ROW_MAJOR: u32 = 101;
pub const LAPACK_COL_MAJOR: u32 = 102;
pub const LAPACK_WORK_MEMORY_ERROR: i32 = -1010;
pub const LAPACK_TRANSPOSE_MEMORY_ERROR: i32 = -1011;

"""
for node_type_select in nodes_type_select:
    token += node_type_select.text.decode() + "\n"
token += "extern \"C\" {\n"
for node_fn in nodes_fn:
    if node_fn.children[2].text.decode().endswith("_64"):
        continue
    token += node_fn.text.decode()
token += "}"
token = token.replace("::core::ffi::", "").replace("::core::option::", "")

write_module("lapacke", token)

# ## SERVICE

with open("mkl_service.h", "r") as f:
    token = f.read()
token = token.replace("mkl_types.h", "mkl_types_rstsr.h")
token = token.replace("unsigned MKL_INT64", "MKL_UINT64")
with open("mkl_service_rstsr.h", "w") as f:
    f.write(token)
bindgen("mkl_service_rstsr.h", "mkl_service.rs")

with open("mkl_service.rs", "r") as f:
    token = f.read()

# `MKLVersion` and the integer aliases come from `crate::mkl_types`
old = """
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MKLVersion {
    pub MajorVersion: ::core::ffi::c_int,
    pub MinorVersion: ::core::ffi::c_int,
    pub UpdateVersion: ::core::ffi::c_int,
    pub PatchVersion: ::core::ffi::c_int,
    pub ProductStatus: *mut ::core::ffi::c_char,
    pub Build: *mut ::core::ffi::c_char,
    pub Processor: *mut ::core::ffi::c_char,
    pub Platform: *mut ::core::ffi::c_char,
}
pub type MKL_INT64 = ::core::ffi::c_longlong;
pub type MKL_UINT64 = ::core::ffi::c_ulonglong;
""".strip()
assert old in token, "MKLVersion block not found in service bindgen output"
token = token.replace(old, "")
token = "pub use crate::mkl_types::*;\n\n" + token
token = token.replace("::core::ffi::", "").replace("::core::option::", "")

write_module("service", token)

# ## Check mode (`--check`)

MODULES = ["blas", "cblas", "lapack", "lapacke", "service"]

if "--check" in sys.argv:
    drifted = []
    for name in MODULES:
        for entry in sorted(os.listdir(f"{path_temp}/{name}")):
            path_generated = f"{path_temp}/{name}/{entry}"
            subprocess.run(["rustfmt", "--edition", "2021", path_generated], check=True)
            path_current = f"{path_out}/src/{name}/{entry}"
            if not os.path.exists(path_current):
                drifted.append(f"src/{name}/{entry} (missing)")
            elif not filecmp.cmp(path_generated, path_current, shallow=False):
                drifted.append(f"src/{name}/{entry} (differs)")
    if drifted:
        print("bindings drifted from the committed output:")
        for item in drifted:
            print(f"  {item}")
        sys.exit(1)
    print("all bindings up to date")
    sys.exit(0)

# ## Move FFI binding files to output

for name in MODULES:
    shutil.rmtree(f"{path_out}/src/{name}", ignore_errors=True)
    shutil.copytree(f"{path_temp}/{name}", f"{path_out}/src/{name}")

subprocess.run(["cargo", "fmt", "-p", "rstsr-mkl-ffi"])
