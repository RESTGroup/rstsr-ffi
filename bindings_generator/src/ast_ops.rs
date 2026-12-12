use anyhow::{bail, ensure, Result};
use proc_macro2::{Ident, Span};
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet};
use syn::visit_mut::{self, VisitMut};
use syn::{
    parse_quote, Attribute, Expr, ExprLit, FnArg, ForeignItem, ForeignItemFn, GenericArgument,
    Item, ItemUse, Lit, Meta, Pat, PatType, Path, PathArguments, PathSegment, ReturnType, Type,
    UseTree,
};

/// Strip leading `::core::ffi::` and `::core::option::` prefixes from paths in
/// the AST.
pub fn strip_core_prefixes(file: &mut syn::File) {
    strip_core_paths(file, true);
}

/// Strip leading `::core::ffi::` prefixes while keeping `::core::option::`.
pub fn strip_core_ffi_only(file: &mut syn::File) {
    strip_core_paths(file, false);
}

fn strip_core_paths(file: &mut syn::File, include_option: bool) {
    struct Stripper {
        include_option: bool,
    }
    impl VisitMut for Stripper {
        fn visit_path_mut(&mut self, path: &mut Path) {
            visit_mut::visit_path_mut(self, path);
            if path.leading_colon.is_some() && path.segments.len() == 3 {
                let s0 = &path.segments[0].ident;
                let s1 = &path.segments[1].ident;
                if s0 == "core" && (s1 == "ffi" || (self.include_option && s1 == "option")) {
                    let last = path.segments.pop().expect("len == 3").into_value();
                    path.leading_colon = None;
                    path.segments.clear();
                    path.segments.push(last);
                }
            }
        }
    }
    Stripper { include_option }.visit_file_mut(file);
}

/// Rename every identifier equal to `old` to `new`, failing if none matched.
pub fn rename_ident_required(file: &mut syn::File, old: &str, new: &str) -> Result<usize> {
    struct Renamer<'a> {
        old: &'a str,
        new: &'a str,
        count: usize,
    }
    impl VisitMut for Renamer<'_> {
        fn visit_ident_mut(&mut self, ident: &mut Ident) {
            if ident == self.old {
                *ident = Ident::new(self.new, ident.span());
                self.count += 1;
            }
        }
    }
    let mut r = Renamer { old, new, count: 0 };
    r.visit_file_mut(file);
    ensure!(r.count > 0, "expected at least one occurrence of identifier `{old}`");
    Ok(r.count)
}

/// Remove top-level `pub type <name> = ...;` items.
pub fn remove_type_alias(file: &mut syn::File, name: &str, required: bool) -> Result<usize> {
    let before = file.items.len();
    file.items.retain(|item| !matches!(item, Item::Type(t) if t.ident == name));
    let removed = before - file.items.len();
    if required {
        ensure!(removed > 0, "expected type alias `{name}` to be present");
    }
    Ok(removed)
}

/// Remove top-level `pub const ...` items matching `pred`.
pub fn remove_consts_matching(file: &mut syn::File, pred: impl Fn(&str) -> bool) -> usize {
    let before = file.items.len();
    file.items.retain(|item| !matches!(item, Item::Const(c) if pred(&c.ident.to_string())));
    before - file.items.len()
}

/// Remove top-level `pub enum <name>` items.
pub fn remove_enums(file: &mut syn::File, names: &[&str], required_each: bool) -> Result<()> {
    let mut counts: BTreeMap<&str, usize> = names.iter().map(|&n| (n, 0)).collect();
    file.items.retain(|item| {
        if let Item::Enum(e) = item {
            let s = e.ident.to_string();
            if let Some(c) = counts.get_mut(s.as_str()) {
                *c += 1;
                return false;
            }
        }
        true
    });
    if required_each {
        for (name, count) in counts {
            ensure!(count > 0, "expected enum `{name}` to be present");
        }
    }
    Ok(())
}

/// Remove top-level `pub struct <name>` items (and any `impl` blocks targeting
/// that struct).
pub fn remove_struct_and_impls(file: &mut syn::File, name: &str, required: bool) -> Result<usize> {
    let mut structs_removed = 0usize;
    file.items.retain(|item| match item {
        Item::Struct(s) if s.ident == name => {
            structs_removed += 1;
            false
        },
        Item::Impl(imp) => {
            if let Type::Path(tp) = imp.self_ty.as_ref() {
                if tp.path.segments.last().is_some_and(|seg| seg.ident == name) {
                    return false;
                }
            }
            true
        },
        _ => true,
    });
    if required {
        ensure!(structs_removed > 0, "expected struct `{name}` to be present");
    }
    Ok(structs_removed)
}

/// Remove `pub use self::<src> as <dst>;` re-exports.
pub fn remove_self_use_rename(
    file: &mut syn::File,
    src: &str,
    dst: &str,
    required: bool,
) -> Result<usize> {
    let before = file.items.len();
    file.items.retain(|item| !matches_self_use_rename(item, src, dst));
    let removed = before - file.items.len();
    if required {
        ensure!(removed > 0, "expected `use self::{src} as {dst};` to be present");
    }
    Ok(removed)
}

fn matches_self_use_rename(item: &Item, src: &str, dst: &str) -> bool {
    let Item::Use(ItemUse { tree, .. }) = item else {
        return false;
    };
    let UseTree::Path(p) = tree else {
        return false;
    };
    if p.ident != "self" {
        return false;
    }
    matches!(
        p.tree.as_ref(),
        UseTree::Rename(r) if r.ident == src && r.rename == dst
    )
}

/// Retype `pub const` items whose identifier ends with `suffix` and whose type
/// equals `from_ty`.
pub fn retype_consts_by_suffix(
    file: &mut syn::File,
    suffix: &str,
    from_ty: &str,
    to_ty: Type,
) -> Result<usize> {
    let mut count = 0usize;
    for item in &mut file.items {
        if let Item::Const(c) = item {
            let ident = c.ident.to_string();
            if ident.ends_with(suffix) && c.ty.to_token_stream().to_string().trim() == from_ty {
                *c.ty = to_ty.clone();
                count += 1;
            }
        }
    }
    ensure!(count > 0, "expected at least one const ending in `{suffix}` of type `{from_ty}`");
    Ok(count)
}

/// Attach `attr` to every named struct, type alias, foreign fn, or foreign
/// static, requiring exactly one match per name.
pub fn add_attr_to_named_items_exact(
    file: &mut syn::File,
    targets: &[&str],
    attr: Attribute,
) -> Result<()> {
    let mut counts: BTreeMap<&str, usize> = targets.iter().map(|&n| (n, 0)).collect();
    for item in &mut file.items {
        match item {
            Item::Struct(s) => {
                if let Some(c) = counts.get_mut(s.ident.to_string().as_str()) {
                    s.attrs.push(attr.clone());
                    *c += 1;
                }
            },
            Item::Type(t) => {
                if let Some(c) = counts.get_mut(t.ident.to_string().as_str()) {
                    t.attrs.push(attr.clone());
                    *c += 1;
                }
            },
            Item::Enum(e) => {
                if let Some(c) = counts.get_mut(e.ident.to_string().as_str()) {
                    e.attrs.push(attr.clone());
                    *c += 1;
                }
            },
            Item::ForeignMod(fmod) => {
                for fitem in &mut fmod.items {
                    match fitem {
                        ForeignItem::Fn(f) => {
                            if let Some(c) = counts.get_mut(f.sig.ident.to_string().as_str()) {
                                f.attrs.push(attr.clone());
                                *c += 1;
                            }
                        },
                        ForeignItem::Static(s) => {
                            if let Some(c) = counts.get_mut(s.ident.to_string().as_str()) {
                                s.attrs.push(attr.clone());
                                *c += 1;
                            }
                        },
                        _ => {},
                    }
                }
            },
            _ => {},
        }
    }
    for (name, count) in counts {
        ensure!(count == 1, "expected exactly 1 occurrence of `{name}` to gate, found {count}");
    }
    Ok(())
}

/// For Netlib F77 BLAS: for every `*sub_(..., out: *mut T)` foreign function,
/// append the corresponding function-returning `*_(...) -> T` declaration.
pub fn expand_f77_sub_to_func(file: &mut syn::File) -> Result<usize> {
    let mut added = 0usize;
    for item in &mut file.items {
        let Item::ForeignMod(fmod) = item else {
            continue;
        };
        let mut extra: Vec<ForeignItem> = Vec::new();
        for fitem in &fmod.items {
            let ForeignItem::Fn(func) = fitem else {
                continue;
            };
            let name = func.sig.ident.to_string();
            let Some(stem) = name.strip_suffix("sub_") else {
                continue;
            };
            ensure!(
                matches!(func.sig.output, ReturnType::Default),
                "expected void return on `{name}`"
            );
            let n_inputs = func.sig.inputs.len();
            ensure!(n_inputs >= 1, "expected at least one parameter on `{name}`");

            let last = &func.sig.inputs[n_inputs - 1];
            let FnArg::Typed(PatType { ty: last_ty, .. }) = last else {
                bail!("unexpected receiver parameter on `{name}`");
            };
            let Type::Ptr(ptr_ty) = last_ty.as_ref() else {
                bail!("expected pointer as last parameter of `{name}`");
            };
            let ret_elem = (*ptr_ty.elem).clone();

            let mut new_fn: ForeignItemFn = func.clone();
            new_fn.sig.ident = Ident::new(&format!("{stem}_"), func.sig.ident.span());
            new_fn.sig.inputs = func.sig.inputs.iter().take(n_inputs - 1).cloned().collect();
            new_fn.sig.output = ReturnType::Type(Default::default(), Box::new(ret_elem));
            extra.push(ForeignItem::Fn(new_fn));
            added += 1;
        }
        fmod.items.extend(extra);
    }
    ensure!(added > 0, "expected at least one `*sub_` function to expand");
    Ok(added)
}

/// Rewrite `__BindgenComplex<f32|f64>` -> `Complex<f32|f64>` and
/// `__BindgenFloat16` -> `f16`, and remove the helper struct definitions.
pub fn rewrite_bindgen_complex_and_f16(file: &mut syn::File) -> Result<()> {
    remove_struct_and_impls(file, "__BindgenComplex", true)?;
    remove_struct_and_impls(file, "__BindgenFloat16", true)?;

    struct Rewriter;
    impl VisitMut for Rewriter {
        fn visit_path_segment_mut(&mut self, seg: &mut PathSegment) {
            visit_mut::visit_path_segment_mut(self, seg);
            if seg.ident == "__BindgenComplex" {
                if let PathArguments::AngleBracketed(ref args) = seg.arguments {
                    if args.args.len() == 1 {
                        if let GenericArgument::Type(Type::Path(tp)) = &args.args[0] {
                            if tp.path.is_ident("f32") || tp.path.is_ident("f64") {
                                seg.ident = Ident::new("Complex", seg.ident.span());
                            }
                        }
                    }
                }
            } else if seg.ident == "__BindgenFloat16" {
                seg.ident = Ident::new("f16", seg.ident.span());
            }
        }
    }
    Rewriter.visit_file_mut(file);
    Ok(())
}

/// Check that no top-level item has a name matching `pred`.
pub fn assert_no_top_level_item(
    file: &syn::File,
    what: &str,
    pred: impl Fn(&str) -> bool,
) -> Result<()> {
    for item in &file.items {
        let name = match item {
            Item::Type(t) => Some(t.ident.to_string()),
            Item::Struct(s) => Some(s.ident.to_string()),
            Item::Enum(e) => Some(e.ident.to_string()),
            Item::Union(u) => Some(u.ident.to_string()),
            Item::Const(c) => Some(c.ident.to_string()),
            Item::Static(s) => Some(s.ident.to_string()),
            Item::Fn(f) => Some(f.sig.ident.to_string()),
            _ => None,
        };
        if let Some(n) = name {
            ensure!(!pred(&n), "{what} still present after post-processing: `{n}`");
        }
    }
    Ok(())
}

/// Check that no identifier anywhere in the AST matches `pred`.
pub fn assert_no_ident_anywhere(
    file: &mut syn::File,
    what: &str,
    pred: impl Fn(&str) -> bool,
) -> Result<()> {
    struct Checker<F> {
        pred: F,
        found: Option<String>,
    }
    impl<F: Fn(&str) -> bool> VisitMut for Checker<F> {
        fn visit_ident_mut(&mut self, ident: &mut Ident) {
            if self.found.is_none() {
                let s = ident.to_string();
                if (self.pred)(&s) {
                    self.found = Some(s);
                }
            }
        }
    }
    let mut checker = Checker { pred, found: None };
    checker.visit_file_mut(file);
    if let Some(found) = checker.found {
        bail!("{what} still present after post-processing: `{found}`");
    }
    Ok(())
}

/// Check whether a type is bare `c_void` (or `core::ffi::c_void` /
/// `::core::ffi::c_void`).
pub fn is_c_void_type(ty: &Type) -> bool {
    let Type::Path(tp) = ty else {
        return false;
    };
    if tp.qself.is_some() {
        return false;
    }
    let segs: Vec<String> = tp.path.segments.iter().map(|s| s.ident.to_string()).collect();
    matches!(
        segs.iter().map(String::as_str).collect::<Vec<_>>().as_slice(),
        ["c_void"] | ["core", "ffi", "c_void"] | ["ffi", "c_void"]
    )
}

/// Extract the exact symbol string from `#[link_name = "..."]`, stripping
/// bindgen's `\u{1}_` prefix.
pub fn parse_link_name_attr(attr: &Attribute) -> Option<String> {
    if !attr.path().is_ident("link_name") {
        return None;
    }
    let Meta::NameValue(nv) = &attr.meta else {
        return None;
    };
    let Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) = &nv.value else {
        return None;
    };
    let val = s.value();
    Some(val.strip_prefix("\u{1}_").unwrap_or(&val).to_string())
}

/// Extract `(cond_tokens, symbol)` from `#[cfg_attr(<cond>, link_name =
/// "...")]`.
pub fn parse_cfg_link_name_attr(attr: &Attribute) -> Option<(proc_macro2::TokenStream, String)> {
    if !attr.path().is_ident("cfg_attr") {
        return None;
    }
    let Meta::List(list) = &attr.meta else {
        return None;
    };
    // Parse `<cond>, link_name = "<sym>"` using syn's punctuated Meta list.
    let parsed: syn::punctuated::Punctuated<Meta, syn::Token![,]> =
        list.parse_args_with(syn::punctuated::Punctuated::parse_terminated).ok()?;
    if parsed.len() != 2 {
        return None;
    }
    let cond = parsed[0].to_token_stream();
    let Meta::NameValue(nv) = &parsed[1] else {
        return None;
    };
    if !nv.path.is_ident("link_name") {
        return None;
    }
    let Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) = &nv.value else {
        return None;
    };
    let val = s.value();
    let sym = val.strip_prefix("\u{1}_").unwrap_or(&val).to_string();
    Some((cond, sym))
}

/// Verify Accelerate function and `#[link_name]` counts on raw bindgen output.
pub fn assert_accelerate_counts(
    file: &syn::File,
    module: &str,
    expected_fns: usize,
    expected_links: usize,
) -> Result<()> {
    let mut names = BTreeSet::new();
    let mut fn_count = 0usize;
    let mut link_count = 0usize;
    for item in &file.items {
        if let Item::ForeignMod(fmod) = item {
            for fitem in &fmod.items {
                if let ForeignItem::Fn(f) = fitem {
                    fn_count += 1;
                    let name = f.sig.ident.to_string();
                    ensure!(names.insert(name.clone()), "{module}: duplicate function `{name}`");
                    for attr in &f.attrs {
                        if attr.path().is_ident("link_name") {
                            link_count += 1;
                        }
                    }
                }
            }
        }
    }
    ensure!(
        fn_count == expected_fns,
        "{module}: expected {expected_fns} functions, got {fn_count}"
    );
    ensure!(
        link_count == expected_links,
        "{module}: expected {expected_links} link names, got {link_count}"
    );
    Ok(())
}

/// Rewrite Accelerate's `#[link_name = "\u{1}_sym$NEWLAPACK"]` into paired
/// `ilp64` `cfg_attr`s.
pub fn rewrite_accelerate_ilp64_link_names(file: &mut syn::File, module: &str) -> Result<usize> {
    let mut rewritten = 0usize;
    for item in &mut file.items {
        let Item::ForeignMod(fmod) = item else {
            continue;
        };
        for fitem in &mut fmod.items {
            let ForeignItem::Fn(func) = fitem else {
                continue;
            };
            let mut new_attrs = Vec::with_capacity(func.attrs.len() + 1);
            for attr in func.attrs.drain(..) {
                if let Some(sym) = parse_link_name_attr(&attr) {
                    ensure!(
                        sym.ends_with("$NEWLAPACK"),
                        "{module}: unexpected Accelerate symbol `{sym}`"
                    );
                    let ilp64_lit = format!("\u{1}_{sym}$ILP64");
                    let lp64_lit = format!("\u{1}_{sym}");
                    new_attrs
                        .push(parse_quote!(#[cfg_attr(feature = "ilp64", link_name = #ilp64_lit)]));
                    new_attrs.push(
                        parse_quote!(#[cfg_attr(not(feature = "ilp64"), link_name = #lp64_lit)]),
                    );
                    rewritten += 1;
                } else {
                    new_attrs.push(attr);
                }
            }
            func.attrs = new_attrs;
        }
    }
    ensure!(rewritten > 0, "{module}: no link names rewritten");
    Ok(rewritten)
}

/// Extract parameter identifier from a typed foreign function argument.
pub fn fn_arg_ident(arg: &FnArg) -> Result<Ident> {
    match arg {
        FnArg::Typed(PatType { pat, .. }) => match pat.as_ref() {
            Pat::Ident(pi) => Ok(pi.ident.clone()),
            other => bail!("unsupported parameter pattern: {}", other.to_token_stream()),
        },
        FnArg::Receiver(_) => bail!("unexpected `self` receiver in extern function"),
    }
}

/// True if string matches Python's `str.isupper()` (at least one cased char and
/// all cased chars uppercase).
pub fn is_python_upper(s: &str) -> bool {
    let mut has_cased = false;
    for ch in s.chars() {
        if ch.is_lowercase() {
            return false;
        }
        if ch.is_uppercase() {
            has_cased = true;
        }
    }
    has_cased
}

/// Convenience helper for building an `Ident` at call_site span.
pub fn ident(name: &str) -> Ident {
    Ident::new(name, Span::call_site())
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::ToTokens;

    #[test]
    fn strip_core_prefixes_preserves_generics_and_unsafe_fn() {
        let mut file: syn::File = syn::parse_quote! {
            pub type cb = ::core::option::Option<
                unsafe extern "C" fn(a: *const ::core::ffi::c_char) -> ::core::ffi::c_int,
            >;
        };
        strip_core_prefixes(&mut file);
        let s = file.to_token_stream().to_string();
        assert!(!s.contains(":: core :: ffi"));
        assert!(!s.contains(":: core :: option"));
        assert!(s.contains("unsafe extern \"C\" fn"));
    }

    #[test]
    fn expand_f77_sub_to_func_adds_value_returning_companion() {
        let mut file: syn::File = syn::parse_quote! {
            unsafe extern "C" {
                pub fn dnrm2sub_(n: *const blas_int, x: *const f64, incx: *const blas_int, out: *mut f64);
                pub fn dgemm_(m: *const blas_int);
            }
        };
        let added = expand_f77_sub_to_func(&mut file).unwrap();
        assert_eq!(added, 1);
        let s = file.to_token_stream().to_string();
        assert!(s.contains("pub fn dnrm2_ (n : * const blas_int , x : * const f64 , incx : * const blas_int) -> f64"));
    }

    #[test]
    fn accelerate_link_name_rewrite_handles_u0001_prefix() {
        let mut file: syn::File = syn::parse_quote! {
            unsafe extern "C" {
                #[link_name = "\u{1}_dgemm$NEWLAPACK"]
                pub fn dgemm_();
            }
        };
        let n = rewrite_accelerate_ilp64_link_names(&mut file, "blas").unwrap();
        assert_eq!(n, 1);
        let s = file.to_token_stream().to_string();
        assert!(s.contains("dgemm$NEWLAPACK$ILP64"));
        assert!(s.contains("feature = \"ilp64\""));
    }
}
