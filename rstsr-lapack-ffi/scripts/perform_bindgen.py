# # Bindgen of Netlib BLAS

# This python file can also be opened by Jupyter notebook with jupytext extension.

# The upstream checkout path is read from `RSTSR_LAPACK_REPO` (see skill `update-ffi-blas`).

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

# Print the bindgen version so every generation run records its toolchain.
print(subprocess.run(["bindgen", "--version"], capture_output=True, text=True, check=True).stdout.strip())


def replace_required(token, old, new):
    """Text patch that must fire; a silent no-op means upstream changed format."""
    assert old in token, f"patch target missing: {old!r}"
    return token.replace(old, new)


def sub_required(pattern, repl, token):
    """Regex patch that must fire; a silent no-op means upstream changed format."""
    token, n = re.subn(pattern, repl, token)
    assert n > 0, f"patch pattern matched nothing: {pattern!r}"
    return token


def assert_absent(pattern, token, what):
    """Post-condition for a removal patch: the target must be gone."""
    match = re.search(pattern, token)
    assert match is None, f"{what} still present after post-processing: {match.group(0)!r}"


# Per-module dynamic-loading facts (they were the hand-instantiated parts of
# today's `mod.rs` templates): the `RSTSR_DYLOAD_<LIB_NAME>` suffix, the
# display and link names, the accepted library-name stems (ILP64/LP64 family,
# in candidate order) and the probe symbol checked when the libraries load.
# `keep_all=False` would load only the first candidate that succeeds
# (rstsr-openblas-ffi's rule); every lapack-ffi module keeps all.
LOADER_BY_MODULE = {
    "blas": dict(lib_name="BLAS", show="BLAS", link="blas", variants=["blas", "lapack", "lapacke"], probe="dgemm_"),
    "cblas": dict(lib_name="CBLAS", show="CBLAS", link="blas", variants=["blas", "lapack", "lapacke"], probe="cblas_dgemm"),
    "lapack": dict(lib_name="LAPACK", show="LAPACK", link="lapack", variants=["lapack", "lapacke"], probe="dsyevd_"),
    "lapacke": dict(lib_name="LAPACKE", show="LAPACKE", link="lapacke", variants=["lapacke"], probe="LAPACKE_dsyevd"),
    "lapacke_utils": dict(
        lib_name="LAPACKE", show="LAPACKE utilities", link="lapacke", variants=["lapacke"], probe="LAPACKE_cgb_trans"
    ),
}


path_cwd = os.path.abspath(os.getcwd())

# ## Bindgen configuration

# Users may change the following fields for their needs.

# Source code of Netlib Lapack.
# The checkout location is per-developer; override it with the
# `RSTSR_LAPACK_REPO` environment variable if not at the default path.
path_repo = os.getenv("RSTSR_LAPACK_REPO", f"{os.getenv('HOME')}/Git-Others/lapack")

# Path for storing useful header files
path_header = f"{path_cwd}/../header"

# Path for temporary files
path_temp = f"{path_cwd}/tmp"

# Path for bindgen crate root
path_out = f"{path_cwd}/.."

# ## Copy necessary headers

# ### Copy to header directory

os.makedirs(path_header, exist_ok=True)
os.makedirs(f"{path_out}/src", exist_ok=True)

for f in os.listdir(f"{path_repo}/CBLAS/include"):
    if f.endswith(".h") or f.endswith(".h.in"):
        shutil.copy(f"{path_repo}/CBLAS/include/{f}", f"{path_header}/{f}")

for f in os.listdir(f"{path_repo}/LAPACKE/include"):
    if f.endswith(".h") or f.endswith(".h.in"):
        shutil.copy(f"{path_repo}/LAPACKE/include/{f}", f"{path_header}/{f}")

# +
# make a copy of mangling files

shutil.move(f"{path_header}/cblas_mangling_with_flags.h.in", f"{path_header}/cblas_mangling.h")
shutil.move(f"{path_header}/lapacke_mangling_with_flags.h.in", f"{path_header}/lapacke_mangling.h")
# -

# ### Copy to temporary directory

shutil.rmtree(path_temp, ignore_errors=True)
shutil.copytree(path_header, path_temp)

# From now on, we will always work in temporary directory
os.chdir(path_temp)

# ## BLAS handling

# ### Pre-processing

# +
# concate files to blas_f77_parse.h

# - stdio.h (only for preventing error message)
# - cblas_f77.h
# - cblas_mangling.h

token = ""
token += "#include <stdio.h>\n"
with open("cblas_mangling.h", "r") as fin:
    token += fin.read()
token += "\n"
with open("cblas_f77.h", "r") as fin:
    token += fin.read()

# +
# change file cblas_f77_parse.h
# This only works when F77_INT is not defined

token = sub_required(r"#define\s+F77_INT\s+int32_t\b", "typedef int32_t F77_INT;", token)

# In C binding, fortran strlen end is probably not required
token = sub_required(r"#define\s+BLAS_FORTRAN_STRLEN_END\b", "", token)

# +
# write file cblas_f77_parse.h

with open("cblas_f77_parse.h", "w") as fout:
    fout.write(token)
# -

# ### Bindgen

subprocess.run([
    "bindgen",
    "cblas_f77_parse.h", "-o", "blas.rs",
    "--allowlist-file", "cblas_f77_parse.h",
    "--no-layout-tests",
    "--use-core",
    "--merge-extern-blocks",
])

# ### Post-processing (1)

with open("blas.rs", "r") as f:
    token = f.read()

# +
# change F77_INT to blas_int

token = replace_required(token, "F77_INT", "blas_int")
token = token.replace("pub type blas_int = i32;", "")
assert_absent(r"pub type\s+(blas_int|F77_INT)\s*=", token, "local blas_int type alias")

# +
# remove somehow redundant code

token = token.replace("::core::ffi::", "").replace("::core::option::", "")

token = """
pub(crate) use core::ffi::*;
pub use rstsr_cblas_base::*;

""" + "\n\n" + token
# -

# ### Post-processing (2) Sub functions

# This only happens in F77 BLAS. Some BLAS are functions (instead of subroutines) by definition; however, Netlib BLAS only handles subroutines in C fashion: those functions are suffixed by `sub_`, and the returned value is located at the last parameter.
#
# After FFI, for example,
# ```rust
# pub fn dnrm2sub_(arg1: *const F77_INT, arg2: *const f64, arg3: *const F77_INT, arg4: *mut f64);
# ```
#
# Many BLAS distributions do not provide such subroutine `dnrm2sub_`, but instead the function:
# ```rust
# pub fn dnrm2_(arg1: *const F77_INT, arg2: *const f64, arg3: *const F77_INT) -> f64;
# ```
#
# So here we need to provide the definitions of those functions.

token = token.replace("unsafe extern", "extern")

parser = Parser(Language(tree_sitter_rust.language()))

parsed = parser.parse(bytes(token, "utf8"))

assert(parsed.root_node.children[-1].type == "foreign_mod_item")

nodes_fn = [n for n in parsed.root_node.children[-1].children[1].children
            if n.type == "function_signature_item"]

nodes_fn_sub = [n for n in nodes_fn if util_dyload.dyload_fn_split(n)["identifier"].text.decode().endswith("sub_")]


def sub_to_func(node):
    assert(node.type == "function_signature_item")
    fn_dict = util_dyload.dyload_fn_split(node)
    assert(fn_dict["identifier"].text.decode().endswith("sub_"))
    assert(fn_dict["return_type"] is None)
    # strip parameters
    parameters = [n for n in fn_dict["parameters"].children if n.type == "parameter"]
    parameters_normal = parameters[:-1]
    parameters_last = parameters[-1]
    assert(parameters_last.children[-1].type == "pointer_type")
    return_type = parameters_last.children[-1].children[-1].text.decode()
    # reformulate function token
    visibility_modifier = fn_dict["visibility_modifier"].text.decode()
    identifier_sub = fn_dict["identifier"].text.decode()
    identifier = identifier_sub[:-4] + "_"
    parameters_token = ", ".join([n.text.decode() for n in parameters_normal])
    return f"{visibility_modifier} fn {identifier}({parameters_token}) -> {return_type};"


token_sub_to_func = (
    "unsafe extern \"C\" {"
    + "\n".join([n.text.decode() for n in nodes_fn])
    + "\n".join([sub_to_func(n) for n in nodes_fn_sub])
    + "}"
)

token = token.replace(parsed.root_node.children[-1].text.decode(), token_sub_to_func)

# ### Dynamic loading

# +
dir_relative = "blas"

shutil.rmtree(dir_relative, ignore_errors=True)
os.makedirs(dir_relative)
for key, item in util_dyload.dyload_main(token).items():
    with open(f"{dir_relative}/{key}.rs", "w") as f:
        f.write(item)

# unified single-file module (the crate compiles this one; the five legacy
# files above remain only as symlink targets for the sibling crates until
# their batches migrate — see PLAN.md §4 of the 2026-12-06 binding-style grill).
# The loader is generated per module from LOADER_BY_MODULE: the per-module
# facts of today's templates (environment-variable suffix, display and link
# names, accepted library-name variants, probe symbol).
with open(f"{dir_relative}/mod.rs", "w") as f:
    f.write(util_dyload.dyload_main_unified(token, loader=LOADER_BY_MODULE[dir_relative]))
# -

# ## CBLAS handling

# ### Pre-processing

token = ""
with open("cblas.h", "r") as fin:
    token += fin.read()

# +
# change file cblas_parse.h
# This only works when CBLAS_INT is not defined

token = sub_required(r"#define\s+CBLAS_INT\s+int32_t\b", "typedef int32_t CBLAS_INT;", token)

# +
# write file cblas_parse.h

with open("cblas_parse.h", "w") as fout:
    fout.write(token)
# -

# ### Bindgen

subprocess.run([
    "bindgen",
    "cblas_parse.h", "-o", "cblas.rs",
    "--allowlist-file", "cblas_parse.h",
    "--default-enum-style", "rust",
    "--no-layout-tests",
    "--use-core",
    "--merge-extern-blocks",
])

# ### Post-processing

with open("cblas.rs", "r") as f:
    token = f.read()

# +
# remove CBLAS_IFMT, which seems not useful?

token = "\n".join([i for i in token.split("\n") if "CBLAS_IFMT" not in i])

# +
# change CBLAS_INT to blas_int

token = replace_required(token, "CBLAS_INT", "blas_int")
token = token.replace("pub type blas_int = i32;", "")
assert_absent(r"pub type\s+(blas_int|CBLAS_INT)\s*=", token, "local blas_int type alias")

# +
# remove CBLAS enums

token = re.sub(r"\#\[repr[^=]*CBLAS_LAYOUT {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_TRANSPOSE {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_UPLO {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_DIAG {[^#]*?}", "", token)
token = re.sub(r"\#\[repr[^=]*CBLAS_SIDE {[^#]*?}", "", token)
assert_absent(
    r"pub (enum|struct|type)\s+CBLAS_(LAYOUT|TRANSPOSE|UPLO|DIAG|SIDE|ORDER)\b",
    token,
    "local CBLAS enum definition",
)

# +
# remove somehow redundant code

token = token.replace("::core::ffi::", "").replace("::core::option::", "")

token = """
pub(crate) use core::ffi::*;
pub use rstsr_cblas_base::*;

""" + "\n\n" + token
# -

# ### Dynamic-loading

# +
dir_relative = "cblas"

shutil.rmtree(dir_relative, ignore_errors=True)
os.makedirs(dir_relative)
for key, item in util_dyload.dyload_main(token).items():
    with open(f"{dir_relative}/{key}.rs", "w") as f:
        f.write(item)

# unified single-file module (the crate compiles this one; the five legacy
# files above remain only as symlink targets for the sibling crates until
# their batches migrate — see PLAN.md §4 of the 2026-12-06 binding-style grill).
# The loader is generated per module from LOADER_BY_MODULE: the per-module
# facts of today's templates (environment-variable suffix, display and link
# names, accepted library-name variants, probe symbol).
with open(f"{dir_relative}/mod.rs", "w") as f:
    f.write(util_dyload.dyload_main_unified(token, loader=LOADER_BY_MODULE[dir_relative]))
# -

# ## LAPACK handling

# ### Pre-processing

token = ""
with open("lapack.h", "r") as fin:
    token += fin.read()

# +
token = sub_required(r"#define\s+lapack_int\s+int32_t\b", "typedef int32_t lapack_int;", token)

# In C binding, fortran strlen end is probably not required
token = sub_required(r"#define\s+LAPACK_FORTRAN_STRLEN_END\b", "", token)
# -

with open("lapack_parse.h", "w") as fout:
    fout.write(token)

# ### Bindgen

subprocess.run([
    "bindgen",
    "lapack_parse.h", "-o", "lapack.rs",
    "--allowlist-file", "lapack_parse.h",
    "--no-layout-tests",
    "--use-core",
    "--merge-extern-blocks",
])

# ### Post-processing

with open("lapack.rs", "r") as f:
    token = f.read()

token = token.replace("pub type lapack_int = i32;", "")
assert_absent(r"pub type\s+lapack_int\s*=", token, "local lapack_int type alias")

# +
# remove LAPACK_IFMT, which seems not useful?

token = "\n".join([i for i in token.split("\n") if "LAPACK_IFMT" not in i])

# +
# remove somehow redundant code

token = token.replace("::core::ffi::", "").replace("::core::option::", "")

token = """
pub(crate) use core::ffi::*;
pub use rstsr_cblas_base::*;

""" + "\n\n" + token
# -

# ### Dynamic-loading

# +
dir_relative = "lapack"

shutil.rmtree(dir_relative, ignore_errors=True)
os.makedirs(dir_relative)
for key, item in util_dyload.dyload_main(token).items():
    with open(f"{dir_relative}/{key}.rs", "w") as f:
        f.write(item)

# unified single-file module (the crate compiles this one; the five legacy
# files above remain only as symlink targets for the sibling crates until
# their batches migrate — see PLAN.md §4 of the 2026-12-06 binding-style grill).
# The loader is generated per module from LOADER_BY_MODULE: the per-module
# facts of today's templates (environment-variable suffix, display and link
# names, accepted library-name variants, probe symbol).
with open(f"{dir_relative}/mod.rs", "w") as f:
    f.write(util_dyload.dyload_main_unified(token, loader=LOADER_BY_MODULE[dir_relative]))
# -

# ## LAPACKE handling

# ### Pre-processing

token = ""
with open("lapacke.h", "r") as fin:
    token += fin.read()

token = replace_required(token, '#include "lapack.h"', '#include "lapack_parse.h"')

with open("lapacke_parse.h", "w") as fout:
    fout.write(token)

# ### Bindgen

subprocess.run([
    "bindgen",
    "lapacke_parse.h", "-o", "lapacke.rs",
    "--allowlist-file", "lapacke_parse.h",
    "--default-enum-style", "rust",
    "--no-layout-tests",
    "--use-core",
    "--merge-extern-blocks",
])

# ### Post-processing

with open("lapacke.rs", "r") as f:
    token = f.read()

token = token.replace("pub type lapack_int = i32;", "")
assert_absent(r"pub type\s+lapack_int\s*=", token, "local lapack_int type alias")

# retype the LAPACKE constants: layout is c_int; error codes follow lapack_int
token = replace_required(token, "MAJOR: u32", "MAJOR: c_int")
token = replace_required(token, "ERROR: i32", "ERROR: lapack_int")

# +
# remove somehow redundant code

token = token.replace("::core::ffi::", "").replace("::core::option::", "")

token = """
pub(crate) use core::ffi::*;
pub use rstsr_cblas_base::*;

""" + "\n\n" + token
# -

# ### Dynamic-loading

# +
dir_relative = "lapacke"

shutil.rmtree(dir_relative, ignore_errors=True)
os.makedirs(dir_relative)
for key, item in util_dyload.dyload_main(token).items():
    with open(f"{dir_relative}/{key}.rs", "w") as f:
        f.write(item)

# unified single-file module (the crate compiles this one; the five legacy
# files above remain only as symlink targets for the sibling crates until
# their batches migrate — see PLAN.md §4 of the 2026-12-06 binding-style grill).
# The loader is generated per module from LOADER_BY_MODULE: the per-module
# facts of today's templates (environment-variable suffix, display and link
# names, accepted library-name variants, probe symbol).
with open(f"{dir_relative}/mod.rs", "w") as f:
    f.write(util_dyload.dyload_main_unified(token, loader=LOADER_BY_MODULE[dir_relative]))
# -

# ## LAPACKE_utils handling

# ### Pre-processing

token = ""
with open("lapacke_utils.h", "r") as fin:
    token += fin.read()

token = replace_required(token, '#include "lapacke.h"', '#include "lapacke_parse.h"')

with open("lapacke_utils_parse.h", "w") as fout:
    fout.write(token)

# ### Bindgen

subprocess.run([
    "bindgen",
    "lapacke_utils_parse.h", "-o", "lapacke_utils.rs",
    "--allowlist-file", "lapacke_utils_parse.h",
    "--default-enum-style", "rust",
    "--no-layout-tests",
    "--use-core",
    "--merge-extern-blocks",
])

# ### Post-processing

with open("lapacke_utils.rs", "r") as f:
    token = f.read()

token = token.replace("pub type lapack_int = i32;", "")
assert_absent(r"pub type\s+lapack_int\s*=", token, "local lapack_int type alias")

# +
# remove somehow redundant code

token = token.replace("::core::ffi::", "").replace("::core::option::", "")

token = """
pub(crate) use core::ffi::*;
pub use rstsr_cblas_base::*;

""" + "\n\n" + token
# -

# ### Dynamic-loading

# +
dir_relative = "lapacke_utils"

shutil.rmtree(dir_relative, ignore_errors=True)
os.makedirs(dir_relative)
for key, item in util_dyload.dyload_main(token).items():
    with open(f"{dir_relative}/{key}.rs", "w") as f:
        f.write(item)

# unified single-file module (the crate compiles this one; the five legacy
# files above remain only as symlink targets for the sibling crates until
# their batches migrate — see PLAN.md §4 of the 2026-12-06 binding-style grill).
# The loader is generated per module from LOADER_BY_MODULE: the per-module
# facts of today's templates (environment-variable suffix, display and link
# names, accepted library-name variants, probe symbol).
with open(f"{dir_relative}/mod.rs", "w") as f:
    f.write(util_dyload.dyload_main_unified(token, loader=LOADER_BY_MODULE[dir_relative]))
# -

# ## Check mode (`--check`)

# Regenerate everything above into the temporary directories and compare with
# the committed output; non-zero exit on drift. Generated files are formatted
# by `rustfmt` here (same edition and `rustfmt.toml` as the crate), matching
# the `cargo fmt` applied after a real run.

MODULES = ["blas", "cblas", "lapack", "lapacke", "lapacke_utils"]

if "--check" in sys.argv:
    drifted = []
    for name in MODULES:
        for entry in sorted(os.listdir(f"{path_temp}/{name}")):
            if entry == "mod_template.rs":
                continue  # legacy template, not part of the crate output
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
    shutil.copytree(f"{path_temp}/{name}", f"{path_out}/src/{name}", dirs_exist_ok=True)
    # the legacy files are no longer declared by any `mod.rs`, so the final
    # `cargo fmt` does not reach them: format every generated file explicitly
    for entry in sorted(os.listdir(f"{path_temp}/{name}")):
        if entry != "mod_template.rs":
            subprocess.run(
                ["rustfmt", "--edition", "2021", f"{path_out}/src/{name}/{entry}"], check=True
            )

# ## Cargo fmt

subprocess.run(["cargo", "fmt", "-p", "rstsr-lapack-ffi"])
