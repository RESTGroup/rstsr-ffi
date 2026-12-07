# # Bindgen of Apple Accelerate

# This python file can also be opened by Jupyter notebook with jupytext extension.

# The vendored headers in `../header` are the binding input; they are copied from the macOS
# SDK (`../header/PROVENANCE.md`). Regeneration needs `bindgen` 0.73.2, the SDK sysroot
# for `<os/availability.h>`, and a python with `tree_sitter` installed (a venv is enough).

# The bindings target the new LAPACK interface (`ACCELERATE_NEW_LAPACK`), whose C identifiers
# equal the netlib ones; only the link names carry Apple's `$NEWLAPACK` suffix. The probes in
# `LOADER_BY_MODULE` still name the legacy identifiers and need the `$NEWLAPACK` form (LP64 or
# ILP64); fixing them and regenerating the committed output both wait for a macOS run.

import os
import re
import shutil
import subprocess
import sys
import filecmp

path_script = os.path.dirname(os.path.abspath(__file__))
path_out = os.path.dirname(path_script)
path_header = f"{path_out}/header"
path_temp = f"{path_script}/tmp"

sys.path.append(os.path.dirname(path_out))
import util_dyload

BINDGEN_VERSION = "0.73.2"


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


def assert_functions(token, module, expected, expected_link_names):
    names = re.findall(r"pub fn ([A-Za-z0-9_]+)", token)
    assert len(names) == expected, f"{module}: expected {expected} functions, got {len(names)}"
    assert len(set(names)) == expected, f"{module}: duplicate function identifiers"
    count = len(re.findall(r"#\[link_name", token))
    assert count == expected_link_names, (
        f"{module}: expected {expected_link_names} link names, got {count}"
    )


# Per-module dynamic-loading facts. The framework is not a `lib*` file, so the
# loader carries its absolute bundle paths; it also accepts `RSTSR_DYLOAD_*`.
_FRAMEWORK_CANDIDATES = """\
        candidates.extend(
            [
                "/System/Library/Frameworks/Accelerate.framework/Versions/A/Accelerate",
                "/System/Library/Frameworks/Accelerate.framework/Versions/Current/Accelerate",
                "/System/Library/Frameworks/Accelerate.framework/Accelerate",
                "/System/Library/Frameworks/Accelerate.framework/Frameworks/vecLib.framework/vecLib",
                "/System/Library/Frameworks/Accelerate.framework/Frameworks/vecLib.framework/Versions/A/vecLib",
            ]
            .map(|s| s.to_string()),
        );"""

LOADER_BY_MODULE = {
    "blas": dict(
        lib_name="ACCELERATE", show="Accelerate", link="Accelerate",
        variants=[], probes=["dgemm_"], keep_all=True,
        extra_candidates=_FRAMEWORK_CANDIDATES,
    ),
    "cblas": dict(
        lib_name="ACCELERATE", show="Accelerate", link="Accelerate",
        variants=[], probes=["cblas_dgemm"], keep_all=True,
        extra_candidates=_FRAMEWORK_CANDIDATES,
    ),
    "lapack": dict(
        lib_name="ACCELERATE", show="Accelerate", link="Accelerate",
        variants=[], probes=["dgesv_"], keep_all=True,
        extra_candidates=_FRAMEWORK_CANDIDATES,
    ),
    "thread_api": dict(
        lib_name="ACCELERATE", show="Accelerate", link="Accelerate",
        variants=[], probes=["BLASGetThreading"], keep_all=True,
        extra_candidates=_FRAMEWORK_CANDIDATES,
    ),
}

MODULES = ["blas", "cblas", "lapack", "thread_api"]

# ## Bindgen configuration

path_sdk = subprocess.check_output(["xcrun", "--show-sdk-path"], text=True).strip()
version = subprocess.check_output(["bindgen", "--version"], text=True).split()[-1]
assert version == BINDGEN_VERSION, f"bindgen {BINDGEN_VERSION} required, found {version}"

# bindgen resolves `#include "..."` relative to the including file, so the headers are copied
# into a scratch directory; regeneration never depends on the SDK's copy of these six files.
shutil.rmtree(path_temp, ignore_errors=True)
shutil.copytree(path_header, path_temp)


def run_bindgen(header, extra_args=()):
    # `--allowlist-file` keeps the items declared in the given header; without it, bindgen
    # 0.73 also emits the C99 `<complex.h>` inline functions (66 of them).
    return subprocess.check_output(
        [
            "bindgen",
            header,
            "--allowlist-file",
            header,
            "--no-layout-tests",
            "--use-core",
            "--merge-extern-blocks",
            *extra_args,
            "--",
            "-DACCELERATE_NEW_LAPACK",
            "-isysroot",
            path_sdk,
        ],
        text=True,
        cwd=path_temp,
    )


# Apple declares its own `CBLAS_*` enums; the shared base crate owns them, so a second copy
# would only be a re-export conflict. (Apple's `AtlasConj` value disappears with them; that
# value is rejected at runtime by the framework anyway.)
CBLAS_ENUMS = ["CBLAS_TRANSPOSE", "CBLAS_UPLO", "CBLAS_DIAG", "CBLAS_SIDE", "CBLAS_ORDER"]

# bindgen marks every foreign item with an exact symbol, which carries Apple's suffix.
LINK_NAME_PATTERN = re.compile(r'(?m)^(?P<indent>[ ]*)#\[link_name = "\\u\{1\}_(?P<sym>[^"]+)"\]$')


def ilp64_link_names(token, module):
    """One declaration set, two symbol widths: select the link name by cargo feature."""
    def repl(match):
        sym = match.group("sym")
        assert sym.endswith("$NEWLAPACK"), f"{module}: unexpected symbol {sym!r}"
        indent = match.group("indent")
        return (
            f'{indent}#[cfg_attr(feature = "ilp64", link_name = "\\u{{1}}_{sym}$ILP64")]\n'
            f'{indent}#[cfg_attr(not(feature = "ilp64"), link_name = "\\u{{1}}_{sym}")]'
        )

    count = len(re.findall(r"#\[link_name", token))
    assert count > 0, f"{module}: no link names to rewrite"
    token, n = LINK_NAME_PATTERN.subn(repl, token)
    assert n == count, f"{module}: link name rewrite mismatch"
    assert token.count("$NEWLAPACK$ILP64") == count, f"{module}: missing ILP64 symbols"
    return token, n


def finalize(token):
    """Drop the `::core::` prefixes bindgen writes, and expose the shared base types."""
    token = token.replace("::core::ffi::", "").replace("::core::option::", "")
    token = re.sub(r"(?m)^/\* automatically generated by rust-bindgen[^\n]*\n", "", token)
    return (
        """
pub(crate) use core::ffi::*;
pub use rstsr_cblas_base::*;

"""
        + token
    )


def write_module(name, token, expected_functions):
    """Write the three generated files of one module into the scratch tree."""
    directory = f"{path_temp}/{name}"
    shutil.rmtree(directory, ignore_errors=True)
    os.makedirs(directory)
    with open(f"{directory}/mod.rs", "w") as f:
        f.write(util_dyload.dyload_mod_rs())
    content = util_dyload.dyload_ffi_content(token)
    assert content.count("pub unsafe fn ") == expected_functions, name
    with open(f"{directory}/ffi_content.rs", "w") as f:
        f.write(content)
    with open(f"{directory}/loader.rs", "w") as f:
        f.write(util_dyload.dyload_loader(LOADER_BY_MODULE[name]))


# ## BLAS handling

token = run_bindgen("blas_new.h")
assert_functions(token, "blas", 151, 151)

token = replace_required(token, "__LAPACK_int", "blas_int")
token = sub_required(r"(?m)^pub type blas_int = [^\n]*\n", "", token)
assert_absent(r"pub type\s+blas_int\s*=", token, "local blas_int type alias")

token, n_symbols = ilp64_link_names(token, "blas")
write_module("blas", finalize(token), expected_functions=151)

# ## CBLAS handling

token = run_bindgen("cblas_new.h", ["--default-enum-style", "rust"])
assert_functions(token, "cblas", 159, 159)

token = replace_required(token, "__LAPACK_int", "blas_int")
token = sub_required(r"(?m)^pub type blas_int = [^\n]*\n", "", token)
assert_absent(r"pub type\s+blas_int\s*=", token, "local blas_int type alias")

for enum in CBLAS_ENUMS:
    token = sub_required(rf"#\[repr[^=]*{enum} \{{[^#]*?\}}\n?", "", token)
assert_absent(
    r"pub (enum|struct|type)\s+CBLAS_(ORDER|TRANSPOSE|UPLO|DIAG|SIDE)\b",
    token,
    "local CBLAS enum definition",
)

token, n_symbols = ilp64_link_names(token, "cblas")
write_module("cblas", finalize(token), expected_functions=159)

# ## LAPACK handling

token = run_bindgen("lapack.h")
assert_functions(token, "lapack", 2054, 2054)

# `__LAPACK_bool` is a four-byte Fortran logical; `lapack_int` is the same type, which keeps
# the callback typedefs interchangeable with the netlib bindings.
token = replace_required(token, "__LAPACK_int", "lapack_int")
token = replace_required(token, "__LAPACK_bool", "lapack_int")
token = sub_required(r"(?m)^pub type lapack_int = [^\n]*\n", "", token)
assert_absent(r"pub type\s+lapack_int\s*=", token, "local lapack_int type alias")
assert_absent(r"__LAPACK_(int|bool)\b", token, "Apple integer alias")
assert_absent(r"LAPACK_\w+_SELECT\w*\s*=", token, "unexpected netlib select alias")

token, n_symbols = ilp64_link_names(token, "lapack")
write_module("lapack", finalize(token), expected_functions=2054)

# ## Thread API handling

# `--default-enum-style rust` keeps Apple's enumerator names; the default const style
# would prepend the enum name a second time (`BLAS_THREADING_BLAS_THREADING_*`).
token = run_bindgen("thread_api.h", ["--default-enum-style", "rust"])
assert_functions(token, "thread_api", 2, 0)

assert_absent(r"MAC_OS_VERSION", token, "availability constant")
assert_absent(r"AVAILABILITY", token, "availability constant")
assert "pub enum BLAS_THREADING {" in token, "BLAS_THREADING enum missing"
for option in ["BLAS_THREADING_MULTI_THREADED", "BLAS_THREADING_SINGLE_THREADED",
               "BLAS_THREADING_MAX_OPTIONS"]:
    assert option in token, f"{option} missing"

# the thread API symbols have no `$NEWLAPACK` suffix, so ILP64 does not change them
token = finalize(token)
write_module("thread_api", token, expected_functions=2)

# ## Check mode (`--check`)

if "--check" in sys.argv:
    drifted = []
    for name in MODULES:
        for entry in ["mod.rs", "ffi_content.rs", "loader.rs"]:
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

# ## Cargo fmt

subprocess.run(["cargo", "fmt", "-p", "rstsr-accelerate-ffi"], check=True)
