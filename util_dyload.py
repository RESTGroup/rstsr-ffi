"""
Python script to handle dynamic loading

This is a utility python package that may be used across FFI bindings, for RSTSR-FFI project only.

This package handles
- splitting `unsafe extern` block out from FFI file;
- creating library struct for dynamic loading;
- creating FFI-compatible functions for dynamic loading.
"""

import re

from tree_sitter import Language, Parser
import tree_sitter_rust


def dyload_parse_file(token):
    parser = Parser(Language(tree_sitter_rust.language()))
    token_transformed = token.replace("unsafe extern \"C\"", "extern \"C\"")
    parsed = parser.parse(bytes(token_transformed, "utf8"))
    parsed_ffi = []
    for node in parsed.root_node.children:
        if node.type == "foreign_mod_item":
            parsed_ffi.append(node)
    assert(len(parsed_ffi) == 1)
    return parsed, parsed_ffi[0]


def dyload_remove_extern(parsed, node_extern):
    return parsed.root_node.text.decode("utf8").replace(node_extern.text.decode("utf8"), "")


def dyload_get_ffi_fn(node):
    assert(node.type == "foreign_mod_item")
    return [node for node in node.children[-1].children if node.type == "function_signature_item"]


def dyload_fn_split(node):
    assert(node.type == "function_signature_item")
    keys = ["visibility_modifier", "identifier", "parameters", "return_type"]
    result = { key: None for key in keys }
    for (idx, child) in enumerate(node.children):
        if child.type == "->":
            result["return_type"] = node.children[idx + 1]
        elif child.type in keys:
            result[child.type] = child
    assert(result["identifier"] is not None)
    assert(result["parameters"] is not None)
    # `cfg` attributes are carried into every generated piece, so a function can be
    # gated by platform/feature consistently; other attributes stay in `ffi_extern` only.
    # (tree-sitter puts outer attributes on foreign items as preceding sibling nodes;
    # the child scan covers grammars that nest them.)
    result["cfg_attributes"] = []
    for child in node.children:
        if child.type == "attribute_item":
            result["cfg_attributes"].append(child.text.decode("utf8"))
    sibling = node.prev_sibling
    while sibling is not None and sibling.type == "attribute_item":
        result["cfg_attributes"].insert(0, sibling.text.decode("utf8"))
        sibling = sibling.prev_sibling
    # `link_name` overrides the symbol to look up, and a distribution may select the
    # symbol by cargo feature (`#[cfg_attr(feature = "ilp64", link_name = "...")]`).
    # Keep those pairs in `symbols`, out of `cfg_attributes`: `link_name` is invalid
    # on struct fields and on the wrapper functions.
    result["symbols"] = []
    result["links"] = []
    attributes = []
    for attr in result["cfg_attributes"]:
        match = _LINK_NAME_CONDITIONAL.fullmatch(attr)
        if match is not None:
            result["symbols"].append((match.group("cond"), match.group("sym")))
            result["links"].append(attr)
            continue
        match = _LINK_NAME.fullmatch(attr)
        if match is not None:
            result["symbols"].append((None, match.group("sym")))
            result["links"].append(attr)
            continue
        if attr.startswith(("#[cfg(", "#[cfg_attr(")):
            attributes.append(attr)
    result["cfg_attributes"] = attributes
    return result


# bindgen writes `#[link_name = "\u{1}_sym"]`; the `\u{1}_` prefix is its marker for
# "exact symbol, do not mangle", not part of the symbol itself.
_LINK_NAME = re.compile(r'#\[link_name = "(?:\\u\{1\}_)?(?P<sym>[^"]+)"\]')
_LINK_NAME_CONDITIONAL = re.compile(
    r'#\[cfg_attr\((?P<cond>.+?), link_name = "(?:\\u\{1\}_)?(?P<sym>[^"]+)"\)\]'
)


def _symbol_lookup(identifier, symbols):
    """One `get_symbol` field initializer per symbol name, cfg-gated when conditional."""
    if not symbols:
        return [f'{identifier}: get_symbol(&libs, b"{identifier}\\0").map(|sym| *sym),']
    if len(symbols) == 1 and symbols[0][0] is None:
        return [f'{identifier}: get_symbol(&libs, b"{symbols[0][1]}\\0").map(|sym| *sym),']
    assert all(cond is not None for cond, _ in symbols), (
        f"conditional and unconditional link names mixed for `{identifier}`"
    )
    return [
        f'#[cfg({cond})]\n{identifier}: get_symbol(&libs, b"{sym}\\0").map(|sym| *sym),'
        for cond, sym in symbols
    ]



# Return-type tokens that bindgen (or the `sub_to_func` post-processing in some
# generators) may emit for C functions returning `void`. In Rust, `c_void` must
# not be used as a return type (clippy::c_void_returns): the correct
# representation of C `void` is the unit type `()` (omitting the return type).
# This pattern only matches bare `-> c_void` return types; pointer parameter
# types such as `*mut c_void` / `*const c_void` and pointer returns like
# `-> *mut c_void` are not affected.
_CVOID_RETURN = re.compile(r"\s*->\s*c_void\b")


def _strip_cvoid_returns(token):
    return _CVOID_RETURN.sub("", token)


def dyload_main(token, token_extra=None):
    # 1. obtain all stuffs for usual ffi use cases
    token = _strip_cvoid_returns(token)
    if token_extra is not None:
        token_extra = _strip_cvoid_returns(token_extra)
    parsed, node_extern = dyload_parse_file(token)
    token_ffi_base = dyload_remove_extern(parsed, node_extern)

    # 2. prepare necessary tokens for output
    token_ffi_extern = ""
    token_dyload_struct = ""
    token_dyload_initializer = ""
    token_dyload_compatible = ""
    
    nodes_fn = dyload_get_ffi_fn(node_extern)
    nodes_fn_extra = None
    if token_extra is not None:
        parser = Parser(Language(tree_sitter_rust.language()))
        parsed_extra = parser.parse(bytes(token_extra, "utf8"))
        nodes_fn_extra = dyload_get_ffi_fn(parsed_extra.root_node.children[0])
        nodes_fn = nodes_fn + nodes_fn_extra
    identifiers_fn = []

    # 3. iterate by functions
    for node_fn in nodes_fn:
        dict_fn = dyload_fn_split(node_fn)

        visibility_modifier = dict_fn["visibility_modifier"].text.decode("utf8")
        identifier = dict_fn["identifier"].text.decode("utf8")
        
        return_type_string = ""
        if dict_fn["return_type"] is not None:
            return_type_string = " -> " + dict_fn["return_type"].text.decode("utf8")

        nodes_para = [n for n in dict_fn["parameters"].children if n.type == "parameter"]
        parameters = "(" + ", ".join([n.text.decode("utf8") for n in nodes_para]) + ")"
        parameters_called = ", ".join([n.children[0].text.decode("utf8") for n in nodes_para])

        part_dyload_struct = f"""
            {visibility_modifier} {identifier}: Option<unsafe extern "C" fn{parameters}{return_type_string}>,
        """.strip()
        part_dyload_initializer = "\n".join(_symbol_lookup(identifier, dict_fn["symbols"]))
        part_dyload_compatible = f"""
            {visibility_modifier} unsafe fn {identifier}{parameters}{return_type_string} {{
                dyload_lib().{identifier}.unwrap()({parameters_called})
            }}
        """.strip()

        if dict_fn["cfg_attributes"]:
            attributes_prefix = "\n".join(dict_fn["cfg_attributes"]) + "\n"
            part_dyload_struct = attributes_prefix + part_dyload_struct
            part_dyload_initializer = attributes_prefix + part_dyload_initializer
            part_dyload_compatible = attributes_prefix + part_dyload_compatible

        token_dyload_struct += part_dyload_struct + "\n"
        token_dyload_initializer += part_dyload_initializer + "\n"
        token_dyload_compatible += part_dyload_compatible + "\n\n"
        identifiers_fn.append(identifier)

    # 4. finish all other stuffs
    
    # ffi_base.rs
    output_ffi_base = f"""
//! Base of current FFI.
//!
//! Declaration of types, enums, cargo feature controls, etc.
//!
//! This file is generated automatically.

{token_ffi_base}
    """

    output_ffi_extern = f"""
//! FFI function declarations for non-dynamic-loading.
//!
//! This file is generated automatically.

use super::*;

unsafe {node_extern.text.decode("utf8")}
    """
    if token_extra is not None:
        output_ffi_extern += f"unsafe {token_extra.strip()}"

    output_dyload_struct = f"""
//! Library struct definition for dynamic-loading.
//!
//! This file is generated automatically.

use super::*;

pub struct DyLoadLib {{
    pub __libraries: Vec<libloading::Library>,
    pub __libraries_path: Vec<String>,
    {token_dyload_struct}
}}
    """

    output_dyload_initializer = f"""
//! Library initializer implementation for dynamic-loading.
//!
//! This file is generated automatically.

// the whole symbol table is built on the stack once, by design; clippy renamed this lint both
// ways across nightlies, so allow both spellings and whichever warning the running one raises
#![allow(unknown_lints)]
#![allow(renamed_and_removed_lints)]
#![allow(clippy::large_unopt_stack_frames)]
#![allow(clippy::large_stack_frames)]

use super::*;
use libloading::{{Library, Symbol}};

unsafe fn get_symbol<'f, F>(libs: &'f [Library], name: &[u8]) -> Option<Symbol<'f, F>> {{
    libs.iter().find_map(|lib| lib.get::<F>(name).ok())
}}

impl DyLoadLib {{
    pub unsafe fn new(libs: Vec<libloading::Library>, libs_path: Vec<String>) -> DyLoadLib {{
        let mut result = DyLoadLib {{
            __libraries: vec![], // dummy here, set this field later
            __libraries_path: vec![], // dummy here, set this field later
            {token_dyload_initializer}
        }};
        result.__libraries = libs;
        result.__libraries_path = libs_path;
        result
    }}
}}
    """

    output_dyload_compatible = f"""
//! Compatible implementation for dynamic-loading.
//!
//! This requires custom `dyload_lib` definition in mod.rs, or visible from current layer of module.
//!
//! This file is generated automatically.

use super::*;

{token_dyload_compatible}
    """

    return {
        "ffi_base": output_ffi_base,
        "ffi_extern": output_ffi_extern,
        "dyload_struct": output_dyload_struct,
        "dyload_initializer": output_dyload_initializer,
        "dyload_compatible": output_dyload_compatible,
        "mod_template": DYLOAD_MOD_TEMPLATE,
    }


DYLOAD_MOD_TEMPLATE = """/* Tips for developers:
   You may substitute the `SUBSTITUTION` for your specific library.
*/

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(clippy::missing_safety_doc)]
#![allow(clippy::type_complexity)]
#![allow(clippy::too_many_arguments)]

pub const MOD_NAME: &str = module_path!();
pub const LIB_NAME: &str = SUBSTITUTION; // for code, e.g. "MKL"
pub const LIB_NAME_SHOW: &str = SUBSTITUTION; // for display, e.g. "oneMKL"
pub const LIB_NAME_LINK: &str = SUBSTITUTION; // for linking, e.g. "mkl_rt"

#[cfg(feature = "dynamic_loading")]
mod dynamic_loading_specific {
    use super::*;
    use libloading::Library;
    use std::fmt::Debug;
    use std::sync::OnceLock;

    fn get_lib_candidates() -> Vec<String> {
        use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
        let mut candidates = vec![];

        // user defined candidates
        for paths in [format!("RSTSR_DYLOAD_{LIB_NAME}").as_str(), "RSTSR_DYLOAD"] {
            if let Ok(path) = std::env::var(paths) {
                candidates.extend(path.split(":").map(|s| s.to_string()).collect::<Vec<_>>());
            }
        }

        candidates.extend(vec![
            format!("{DLL_PREFIX}{LIB_NAME_LINK}{DLL_SUFFIX}"),
            SUBSTITUTION, // more candidates can be added here
        ]);
        candidates
    }

    fn check_lib_loaded(lib: &DyLoadLib) -> bool {
        SUBSTITUTION // usually check some function is not `None`
                     // e.g. lib.cblas_dgemm.is_some()
    }

    fn panic_no_lib_found<S: Debug>(candidates: &[S], err_msg: &str) -> ! {
        panic!(
            r#"
This happens in module `{MOD_NAME}`.
Unable to dynamically load the {LIB_NAME_SHOW} (`{LIB_NAME_LINK}`) shared library.
Candidates: {candidates:#?}

Please check
- if dynamic-loading is not desired, please disable the `dynamic_loading` feature in your `Cargo.toml` (by something like --no-default-features).
- if you want to provide custom {LIB_NAME_SHOW} library, use environment variable `RSTSR_DYLOAD_{LIB_NAME}` or `RSTSR_DYLOAD` to specify the path to the library.
- if `lib{LIB_NAME_LINK}.so` (linux) or `lib{LIB_NAME_LINK}.dylib` (macOS) or `lib{LIB_NAME_LINK}.dll` (Windows) is installed on your system.
- if `LD_LIBRARY_PATH` (linux) or `DYLD_LIBRARY_PATH` (macOS) or `PATH` (Windows) environment variable is set correctly (any path that's visible to linker).
- this crate does not use things like `LD_PRELOAD` or `DYLD_INSERT_LIBRARIES` to load the library.
- this crate does not support static linking of libraries when dynamic-loading.

Error message(s):
{err_msg}
"#
        )
    }

    fn panic_condition_not_met<S: Debug>(candidates: &[S]) -> ! {
        panic!(
            r#"
This happens in module `{MOD_NAME}`.
Unable to dynamically load the {LIB_NAME_SHOW} (`{LIB_NAME_LINK}`) shared library, due to condition unfulfilled.
Condition: {SUBSTITUTION}
Found libraries: {candidates:#?}

Please check
- if dynamic-loading is not desired, please disable the `dynamic_loading` feature in your `Cargo.toml` (by something like --no-default-features).
- if you want to provide custom {LIB_NAME_SHOW} library, use environment variable `RSTSR_DYLOAD_{LIB_NAME}` or `RSTSR_DYLOAD` to specify the path to the library.
- sequence of libraries matters: `RSTSR_DYLOAD_{LIB_NAME}` will be tried first, then `RSTSR_DYLOAD`, then system dynamic library search paths.
"#
        )
    }

    pub unsafe fn dyload_lib() -> &'static DyLoadLib {
        static LIB: OnceLock<DyLoadLib> = OnceLock::new();

        LIB.get_or_init(|| {
            let candidates = get_lib_candidates();
            let (mut libraries, mut libraries_path) = (vec![], vec![]);
            let mut err_msg = String::new();
            for candidate in &candidates {
                match Library::new(candidate) {
                    Ok(l) => {
                        libraries.push(l);
                        libraries_path.push(candidate.to_string());
                    },
                    Err(e) => err_msg.push_str(&format!("Failed to load `{candidate}`: {e}\n")),
                }
            }
            let lib = DyLoadLib::new(libraries, libraries_path);
            if lib.__libraries.is_empty() {
                panic_no_lib_found(&candidates, &err_msg);
            }
            if !check_lib_loaded(&lib) {
                panic_condition_not_met(&lib.__libraries_path);
            }
            lib
        })
    }
}

#[cfg(feature = "dynamic_loading")]
pub use dynamic_loading_specific::*;

/* #region general configuration */

pub(crate) mod ffi_base;
pub use ffi_base::*;

#[cfg(not(feature = "dynamic_loading"))]
pub(crate) mod ffi_extern;
#[cfg(not(feature = "dynamic_loading"))]
pub use ffi_extern::*;

#[cfg(feature = "dynamic_loading")]
pub(crate) mod dyload_compatible;
#[cfg(feature = "dynamic_loading")]
pub(crate) mod dyload_initializer;
#[cfg(feature = "dynamic_loading")]
pub(crate) mod dyload_struct;

#[cfg(feature = "dynamic_loading")]
pub use dyload_compatible::*;
#[cfg(feature = "dynamic_loading")]
pub use dyload_struct::*;

/* #endregion */
"""


# ---------------------------------------------------------------------------
# unified emission (one module per directory), following the current cudarc
# `sys` style — decisions D3–D7 of the 2026-12-06 binding-style grill, with
# the owner's revisions: the bindings (`mod.rs`) are crate-independent and can
# be symlinked between crates, while the dynamic-loading facts (`loader.rs`:
# library names, candidates, probe, panic texts) are crate-specific and stay
# real files. Each crate's script generates both files for the modules it
# owns, and only `loader.rs` for a module whose `mod.rs` is a symlink.
#
# `dyload_main` above is kept unchanged: during the transition it still emits
# the five legacy files that the sibling crates' symlinks point into.

FEATURE_DYLOAD = "dynamic_loading"

# newline as a value, so generated-text templates stay readable
_NL = chr(10)

_ALLOW = (
    "#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code,"
    " unused_variables, unused_unsafe)]\n"
    "#![allow(clippy::missing_safety_doc, clippy::type_complexity, clippy::too_many_arguments)]\n"
)

_FFI_HEADER = """\
//! Generated by this crate's script; do not edit by hand.
//!
//! Crate-independent FFI content of a module: the types as bindgen wrote
//! them, then one `unsafe` wrapper per function — with feature
//! `dynamic_loading` each symbol is resolved lazily on first use, otherwise
//! the linked symbol is called — and one accessor per data global.
//! `mod.rs` (crate-owned glue) and `loader.rs` (crate-local) complete the
//! module; modules shared between crates symlink this file.
"""

_MOD_HEADER = """\
//! Generated by this crate's script; do not edit by hand.
//!
//! Crate-owned glue of a module: the module path, the shared FFI content
//! (`ffi_content.rs`) and the crate-local dynamic-loading loader
//! (`loader.rs`).
"""

_LINK_NAME_UNCONDITIONAL = re.compile(r'#\[link_name = "(?:\\u\{1\}_)?(?P<sym>[^"]+)"\]')
_LINK_NAME_CONDITIONAL = re.compile(
    r'#\[cfg_attr\((?P<cond>.+?), link_name = "(?:\\u\{1\}_)?(?P<sym>[^"]+)"\)\]'
)
_STATIC_DECL = re.compile(r"static\s+(?P<mutable>mut\s+)?(?P<id>\w+)\s*:\s*(?P<ty>[^;]+);", re.S)
_STATIC_VIS = re.compile(r"^\s*(?P<vis>pub(?:\([^)]*\))?)?\s*static\b")


def _preceding_attrs(node):
    """Attribute nodes directly preceding `node`, in original order."""
    attrs = []
    sibling = node.prev_sibling
    while sibling is not None and sibling.type == "attribute_item":
        attrs.insert(0, sibling.text.decode("utf8"))
        sibling = sibling.prev_sibling
    return attrs


def _split_attrs(attrs):
    """(cfg-only attributes, link_name attributes, [(condition, symbol)])."""
    cfgs, links, symbols = [], [], []
    for attr in attrs:
        match = _LINK_NAME_UNCONDITIONAL.fullmatch(attr)
        if match is not None:
            links.append(attr)
            symbols.append((None, match.group("sym")))
            continue
        match = _LINK_NAME_CONDITIONAL.fullmatch(attr)
        if match is not None:
            links.append(attr)
            symbols.append((match.group("cond"), match.group("sym")))
            continue
        if attr.startswith(("#[cfg(", "#[cfg_attr(")):
            cfgs.append(attr)
    return cfgs, links, symbols


def _adapter(dict_fn, block_cfgs):
    cfgs = block_cfgs + dict_fn["cfg_attributes"]
    links = dict_fn["links"]
    symbols = dict_fn["symbols"]
    identifier = dict_fn["identifier"].text.decode("utf8")
    parameters_extern = dict_fn["parameters"].text.decode("utf8")
    # a Rust `fn` cannot be variadic: the wrapper takes the named parameters only
    parameters = re.sub(r",\s*\.\.\.\s*\)$", ")", parameters_extern)
    args = ", ".join(n.children[0].text.decode("utf8") for n in dict_fn["parameters"].children if n.type == "parameter")
    ret = "" if dict_fn["return_type"] is None else " -> " + dict_fn["return_type"].text.decode("utf8")
    vis = "" if dict_fn["visibility_modifier"] is None else dict_fn["visibility_modifier"].text.decode("utf8") + " "
    if not symbols:
        lookups = [f'_p = unsafe {{ lookup("{identifier}") }};']
    elif len(symbols) == 1 and symbols[0][0] is None:
        lookups = [f'_p = unsafe {{ lookup("{symbols[0][1]}") }};']
    else:
        assert all(cond is not None for cond, _ in symbols), (
            f"conditional and unconditional link names mixed for `{identifier}`"
        )
        lookups = [
            f"#[cfg({cond})]\n            {{\n                _p = unsafe {{ lookup(\"{sym}\") }};\n            }}"
            for cond, sym in symbols
        ]
        # without a matching `cfg_attr`, `link_name` falls back to the identifier
        conds = ", ".join(cond for cond, _ in symbols)
        lookups.append(
            f'#[cfg(not(any({conds})))]\n            {{\n                _p = unsafe {{ lookup("{identifier}") }};\n            }}'
        )
    call = f"unsafe {{ _f({args}) }}" + ("" if dict_fn["return_type"] is not None else ";")
    joined_lookups = "\n            ".join(lookups)
    lines = "".join(attr + "\n" for attr in cfgs)
    return (
        f"{lines}{vis}unsafe fn {identifier}{parameters}{ret} {{\n"
        f'    #[cfg(feature = "{FEATURE_DYLOAD}")]\n'
        "    {\n"
        f'        type _F = unsafe extern "C" fn{parameters}{ret};\n'
        "        static _S: core::sync::atomic::AtomicPtr<()> =\n"
        "            core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());\n"
        "        let mut _p = _S.load(core::sync::atomic::Ordering::Acquire);\n"
        "        if _p.is_null() {\n"
        f"            {joined_lookups}\n"
        "            _S.store(_p, core::sync::atomic::Ordering::Release);\n"
        "        }\n"
        "        let _f: _F = unsafe { core::mem::transmute(_p) };\n"
        f"        {call}\n"
        "    }\n"
        f'    #[cfg(not(feature = "{FEATURE_DYLOAD}"))]\n'
        "    {\n"
        '        unsafe extern "C" {\n'
        + "".join(f"            {attr}\n" for attr in links)
        + f"            {vis}fn {identifier}{parameters_extern}{ret};\n"
        "        }\n"
        f"        unsafe {{ {identifier}({args}) }}"
        + ("" if dict_fn["return_type"] is not None else ";")
        + "\n"
        "    }\n"
        "}\n"
    )


def _accessor(node, block_cfgs):
    text = node.text.decode("utf8")
    cfgs, links, symbols = _split_attrs(_preceding_attrs(node))
    cfgs = block_cfgs + cfgs
    decl = _STATIC_DECL.search(text)
    identifier, ty = decl.group("id"), decl.group("ty").strip()
    mutable = decl.group("mutable") is not None
    vis_match = _STATIC_VIS.match(text)
    vis = "" if vis_match.group("vis") is None else vis_match.group("vis") + " "
    symbol = identifier if not symbols else symbols[0][1]
    ptr = "*mut" if mutable else "*const"
    addr = "addr_of_mut!" if mutable else "addr_of!"
    static_kw = "static mut" if mutable else "static"
    lines = "".join(attr + "\n" for attr in cfgs)
    return (
        f"{lines}{vis}unsafe fn {identifier}() -> {ptr} {ty} {{\n"
        f'    #[cfg(feature = "{FEATURE_DYLOAD}")]\n'
        f'    {{ (unsafe {{ lookup_ptr("{symbol}") }}) as {ptr} {ty} }}\n'
        f'    #[cfg(not(feature = "{FEATURE_DYLOAD}"))]\n'
        "    {\n"
        '        unsafe extern "C" {\n'
        + "".join(f"            {attr}\n" for attr in links)
        + f"            {vis}{static_kw} {identifier}: {ty};\n"
        "        }\n"
        f"        unsafe {{ core::ptr::{addr}({identifier}) }}\n"
        "    }\n"
        "}\n"
    )


def dyload_ffi_content(token, token_extra=None):
    """Emit the crate-independent `ffi_content.rs` (bindings) of one module.

    `mod.rs` declares this file as a child module and re-exports it; the
    crate-specific dynamic-loading facts are emitted separately by
    `dyload_loader`, so the same file can be symlinked by every crate that
    shares the module.
    """
    token = _strip_cvoid_returns(token)
    if token_extra is not None:
        token_extra = _strip_cvoid_returns(token_extra)
    parser = Parser(Language(tree_sitter_rust.language()))

    def emit(text):
        source = text
        parsed = parser.parse(bytes(source, "utf8"))
        pieces, pos, counters = [], 0, {"fn": 0, "static": 0}
        for block in [n for n in parsed.root_node.children if n.type == "foreign_mod_item"]:
            block_cfgs = [
                a for a in _preceding_attrs(block) if a.startswith(("#[cfg(", "#[cfg_attr("))
            ]
            pieces.append(source[pos:block.start_byte])
            # the copied prefix already carries the block attributes
            first_item = True
            for node in block.children[-1].children:
                if node.type == "function_signature_item":
                    pieces.append(_adapter(dyload_fn_split(node), [] if first_item else block_cfgs))
                    counters["fn"] += 1
                    first_item = False
                elif node.type == "static_item":
                    pieces.append(_accessor(node, [] if first_item else block_cfgs))
                    counters["static"] += 1
                    first_item = False
            pos = block.end_byte
        pieces.append(source[pos:])
        # the copied bindgen output may carry `use super::*;`; this file
        # imports the loader entry points it needs explicitly instead
        body = "".join(pieces).replace("use super::*;" + _NL, "")
        return body, counters

    body, counters = emit(token)
    if token_extra is not None:
        extra_body, extra_counters = emit(token_extra)
        body = body.rstrip(_NL) + _NL + _NL + extra_body.lstrip(_NL)
        counters = {k: counters[k] + extra_counters[k] for k in counters}

    text = _FFI_HEADER + _ALLOW + _NL
    if counters["fn"]:
        text += f'#[cfg(feature = "{FEATURE_DYLOAD}")]{_NL}use super::lookup;{_NL}'
    if counters["static"]:
        text += f'#[cfg(feature = "{FEATURE_DYLOAD}")]{_NL}use super::lookup_ptr;{_NL}'
    if counters["fn"] or counters["static"]:
        text += _NL
    text += body.lstrip(_NL)
    return text


def dyload_mod_rs():
    """Emit the crate-owned `mod.rs` glue of one module."""
    return _MOD_HEADER + _NL + _MOD_HOOKS


_MOD_HOOKS = """\
/// Module path of this binding, for diagnostics.
pub const MOD_NAME: &str = module_path!();

mod ffi_content;
pub use ffi_content::*;

mod loader;
pub use loader::{LIB_NAME, LIB_NAME_SHOW, LIB_NAME_LINK};

#[cfg(feature = "dynamic_loading")]
pub use loader::{loaded_library_paths, lookup, lookup_ptr, try_lookup_ptr};
"""


_LOADER_FILE_TEMPLATE = """\
//! Generated by this crate's script; do not edit by hand.
//!
//! Crate-specific dynamic-loading facts for this module: the library names,
//! the candidate list, the probe symbol and the panic texts. The bindings in
//! `ffi_content.rs` are crate-independent and shared with the sibling crates.
#![allow(dead_code)]

/// Library name for code and the `RSTSR_DYLOAD_<LIB_NAME>` variable.
pub const LIB_NAME: &str = "@LIB_NAME@";
/// Library name for display, in panic messages.
pub const LIB_NAME_SHOW: &str = "@SHOW@";
/// Library name for linking.
pub const LIB_NAME_LINK: &str = "@LINK@";

#[cfg(feature = "dynamic_loading")]
pub mod imp {
    use super::super::MOD_NAME;
    use super::{LIB_NAME, LIB_NAME_LINK, LIB_NAME_SHOW};
    use libloading::Library;
    use std::fmt::Debug;
    use std::sync::OnceLock;

    /// Probe symbol checked once, when the module's libraries load.
    const PROBE: &str = "@PROBE@";

    /// Loaded libraries, in candidate order; empty before the first lookup.
    static LIBS: OnceLock<Vec<(Library, String)>> = OnceLock::new();

    /// Candidates: the `RSTSR_DYLOAD_*` variables first, then the
    /// library-name variants, in this order.
    fn candidates() -> Vec<String> {
@DLL_IMPORT@        let mut candidates = vec![];
        for paths in [format!("RSTSR_DYLOAD_{LIB_NAME}").as_str(), "RSTSR_DYLOAD"] {
            if let Ok(path) = std::env::var(paths) {
                candidates.extend(path.split(":").map(|s| s.to_string()).collect::<Vec<_>>());
            }
        }

        // other candidates configuration
@INT_VARS@        candidates.extend(vec![
@VARIANTS@
        ]);
@EXTRA@
        candidates
    }

    /// Load @RULE@. The probe symbol must resolve, or loading fails here.
    fn libs() -> &'static [(Library, String)] {
        LIBS.get_or_init(|| {
            let candidates = candidates();
            let (mut libs, mut err_msg) = (Vec::new(), String::new());
            for candidate in &candidates {
                match unsafe { Library::new(candidate) } {
                    Ok(lib) => {
                        libs.push((lib, candidate.to_string()));
@BREAK@
                    },
                    Err(e) => err_msg.push_str(&format!("Failed to load `{candidate}`: {e}\n")),
                }
            }
            if libs.is_empty() {
                panic_no_lib_found(&candidates, &err_msg);
            }
            if !probe_loaded(&libs) {
                let found = libs.iter().map(|(_, path)| path.as_str()).collect::<Vec<_>>();
                panic_condition_not_met(&found);
            }
            libs
        })
    }

    /// Whether the probe symbol resolves in any loaded library.
    fn probe_loaded(libs: &[(Library, String)]) -> bool {
        type AnyFn = unsafe extern "C" fn();
        libs.iter().any(|(lib, _)| unsafe { lib.get::<AnyFn>(PROBE.as_bytes()) }.is_ok())
    }

    /// Paths of the libraries loaded so far; empty before the first lookup.
    pub fn loaded_library_paths() -> Vec<&'static str> {
        LIBS.get()
            .map(|libs| libs.iter().map(|(_, path)| path.as_str()).collect())
            .unwrap_or_default()
    }

    /// Resolve a function symbol; panics if no loaded library defines it.
    pub fn lookup(name: &str) -> *mut () {
        type AnyFn = unsafe extern "C" fn();
        for (lib, _) in libs() {
            if let Ok(sym) = unsafe { lib.get::<AnyFn>(name.as_bytes()) } {
                return *sym as *mut ();
            }
        }
        panic_missing_symbol(name)
    }

    /// Resolve any symbol to its address; `None` if no loaded library defines it.
    pub fn try_lookup_ptr(name: &str) -> Option<*mut core::ffi::c_void> {
        for (lib, _) in libs() {
            if let Ok(sym) = unsafe { lib.get::<*mut core::ffi::c_void>(name.as_bytes()) } {
                return Some(*sym);
            }
        }
        None
    }

    /// Resolve a data symbol; panics if no loaded library defines it.
    pub fn lookup_ptr(name: &str) -> *mut core::ffi::c_void {
        match try_lookup_ptr(name) {
            Some(ptr) => ptr,
            None => panic_missing_symbol(name),
        }
    }

    fn panic_missing_symbol(name: &str) -> ! {
        panic!(
            r#"
This happens in module `{MOD_NAME}`.
Missing symbol `{name}` in {LIB_NAME_SHOW} (`{LIB_NAME_LINK}`).
Loaded libraries: {:?}

Please check
- if the {LIB_NAME_SHOW} library in use provides this symbol (symbols differ between versions and distributions).
- if `RSTSR_DYLOAD_{LIB_NAME}` or `RSTSR_DYLOAD` points to the intended library; @RULE_SYMBOL@.
- if dynamic-loading is not desired, please disable the `dynamic_loading` feature in your `Cargo.toml` (by something like --no-default-features).
"#,
            loaded_library_paths()
        )
    }

    fn panic_no_lib_found<S: Debug>(candidates: &[S], err_msg: &str) -> ! {
        panic!(
            r#"
This happens in module `{MOD_NAME}`.
Unable to dynamically load the {LIB_NAME_SHOW} (`{LIB_NAME_LINK}`) shared library.
Candidates: {candidates:#?}

Please check
- if dynamic-loading is not desired, please disable the `dynamic_loading` feature in your `Cargo.toml` (by something like --no-default-features).
- if you want to provide custom {LIB_NAME_SHOW} library, use environment variable `RSTSR_DYLOAD_{LIB_NAME}` or `RSTSR_DYLOAD` to specify the path to the library.
- if `lib{LIB_NAME_LINK}.so` (linux) or `lib{LIB_NAME_LINK}.dylib` (macOS) or `lib{LIB_NAME_LINK}.dll` (Windows) is installed on your system.
- if `LD_LIBRARY_PATH` (linux) or `DYLD_LIBRARY_PATH` (macOS) or `PATH` (Windows) environment variable is set correctly (any path that's visible to linker).
- this crate does not use things like `LD_PRELOAD` or `DYLD_INSERT_LIBRARIES` to load the library.
- this crate does not support static linking of libraries when dynamic-loading.

Error message(s):
{err_msg}
"#
        )
    }

    fn panic_condition_not_met(found: &[&str]) -> ! {
        panic!(
            r#"
This happens in module `{MOD_NAME}`.
Unable to dynamically load the {LIB_NAME_SHOW} (`{LIB_NAME_LINK}`) shared library, due to condition unfulfilled.
Condition: `{PROBE}` not found.
Found libraries: {found:#?}

Please check
- if dynamic-loading is not desired, please disable the `dynamic_loading` feature in your `Cargo.toml` (by something like --no-default-features).
- if you want to provide custom {LIB_NAME_SHOW} library, use environment variable `RSTSR_DYLOAD_{LIB_NAME}` or `RSTSR_DYLOAD` to specify the path to the library.
- sequence of libraries matters: `RSTSR_DYLOAD_{LIB_NAME}` will be tried first, then `RSTSR_DYLOAD`, then system dynamic library search paths.
"#
        )
    }
}

#[cfg(feature = "dynamic_loading")]
pub use imp::{loaded_library_paths, lookup, lookup_ptr, try_lookup_ptr};
"""


def _loader_rust(loader):
    """Render the crate-specific `loader.rs` file from the parameter table."""
    variants = []
    dll_import = (
        "        use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};\n"
        if loader["variants"] or "DLL_PREFIX" in (loader.get("extra_candidates") or "")
        else ""
    )
    int_vars = """\
        let int_type = if cfg!(feature = "ilp64") { "64" } else { "32" };
        let int_name = if cfg!(feature = "ilp64") { "ilp64" } else { "lp64" };
""" if loader["variants"] else ""
    for name in loader["variants"]:
        variants.append(f'            format!("{{DLL_PREFIX}}{name}{{int_type}}{{DLL_SUFFIX}}"),')
        variants.append(f'            format!("{{DLL_PREFIX}}{name}_{{int_type}}{{DLL_SUFFIX}}"),')
        variants.append(f'            format!("{{DLL_PREFIX}}{name}-{{int_type}}{{DLL_SUFFIX}}"),')
        variants.append(f'            format!("{{DLL_PREFIX}}{name}_{{int_name}}{{DLL_SUFFIX}}"),')
        variants.append(f'            format!("{{DLL_PREFIX}}{name}-{{int_name}}{{DLL_SUFFIX}}"),')
        variants.append(f'            format!("{{DLL_PREFIX}}{name}{{DLL_SUFFIX}}"),')
    extra = ""
    if loader.get("versioned"):
        # some distributions install only the versioned SONAME
        extra = """\
        // versioned SONAME: conda/homebrew and Linux distros often ship
        // only the versioned file (`libopenblas.0.dylib` /
        // `libopenblas.so.0`) with no unversioned symlink.
        if cfg!(target_os = "macos") {
            candidates.push(format!("{DLL_PREFIX}{LIB_NAME_LINK}.0{DLL_SUFFIX}"));
        } else if cfg!(target_os = "linux") {
            candidates.push(format!("{DLL_PREFIX}{LIB_NAME_LINK}{DLL_SUFFIX}.0"));
        }"""
    if loader.get("extra_candidates"):
        extra = extra + ("\n" if extra else "") + loader["extra_candidates"]
    keep_all = loader.get("keep_all", True)
    return (
        _LOADER_FILE_TEMPLATE.replace("@PROBE@", loader["probe"])
        .replace("@DLL_IMPORT@", dll_import)
        .replace("@INT_VARS@", int_vars)
        .replace("@VARIANTS@", "\n".join(variants))
        .replace("@EXTRA@", extra)
        .replace("@LIB_NAME@", loader["lib_name"])
        .replace("@SHOW@", loader["show"])
        .replace("@LINK@", loader["link"])
        .replace("@RULE@", "every candidate that loads" if keep_all else "only the first candidate that loads")
        .replace("@RULE_SYMBOL@", "the first library defining a symbol wins" if keep_all else "only the first candidate that loads is used")
        .replace(
            "@BREAK@",
            "" if keep_all else "                        break; // multiple libraries not allowed here",
        )
    )


def dyload_loader(loader):
    """Emit the crate-specific `loader.rs` for one module."""
    return _loader_rust(loader)
