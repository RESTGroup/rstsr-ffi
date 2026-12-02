//! Compatible implementation for dynamic-loading.
//!
//! This requires custom `dyload_lib` definition in mod.rs, or visible from
//! current layer of module.
//!
//! This file is generated automatically.

use super::*;

pub unsafe fn chla_transtype_(
    ret_val: *mut c_char,
    ret_value_len: lapack_int,
    trans: *const lapack_int,
) {
    dyload_lib().chla_transtype_.unwrap()(ret_val, ret_value_len, trans)
}

pub unsafe fn sisnan_(sin: *const f32) -> lapack_int {
    dyload_lib().sisnan_.unwrap()(sin)
}

pub unsafe fn disnan_(din: *const f64) -> lapack_int {
    dyload_lib().disnan_.unwrap()(din)
}

pub unsafe fn ilatrans_(trans: *const c_char) -> lapack_int {
    dyload_lib().ilatrans_.unwrap()(trans)
}

pub unsafe fn ilaprec_(prec: *const c_char) -> lapack_int {
    dyload_lib().ilaprec_.unwrap()(prec)
}

pub unsafe fn ilauplo_(uplo: *const c_char) -> lapack_int {
    dyload_lib().ilauplo_.unwrap()(uplo)
}

pub unsafe fn iladiag_(diag: *const c_char) -> lapack_int {
    dyload_lib().iladiag_.unwrap()(diag)
}

pub unsafe fn slamch_(cmach: *const c_char) -> f32 {
    dyload_lib().slamch_.unwrap()(cmach)
}

pub unsafe fn dlamch_(cmach: *const c_char) -> f64 {
    dyload_lib().dlamch_.unwrap()(cmach)
}

pub unsafe fn slabad_(small: *mut f32, large: *mut f32) {
    dyload_lib().slabad_.unwrap()(small, large)
}

pub unsafe fn scombssq_(v1: *mut f32, v2: *const f32) {
    dyload_lib().scombssq_.unwrap()(v1, v2)
}

pub unsafe fn dcombssq_(v1: *mut f64, v2: *const f64) {
    dyload_lib().dcombssq_.unwrap()(v1, v2)
}

pub unsafe fn dlabad_(small: *mut f64, large: *mut f64) {
    dyload_lib().dlabad_.unwrap()(small, large)
}

pub unsafe fn slaisnan_(sin1: *const f32, sin2: *const f32) -> lapack_int {
    dyload_lib().slaisnan_.unwrap()(sin1, sin2)
}

pub unsafe fn dlaisnan_(din1: *const f64, din2: *const f64) -> lapack_int {
    dyload_lib().dlaisnan_.unwrap()(din1, din2)
}

pub unsafe fn slamc3_(a: *const f32, b: *const f32) -> f32 {
    dyload_lib().slamc3_.unwrap()(a, b)
}

pub unsafe fn slapy2_(x: *const f32, y: *const f32) -> f32 {
    dyload_lib().slapy2_.unwrap()(x, y)
}

pub unsafe fn dlamc3_(a: *const f64, b: *const f64) -> f64 {
    dyload_lib().dlamc3_.unwrap()(a, b)
}

pub unsafe fn dlapy2_(x: *const f64, y: *const f64) -> f64 {
    dyload_lib().dlapy2_.unwrap()(x, y)
}

pub unsafe fn cladiv_(
    ret: *mut __LAPACK_float_complex,
    x: *const __LAPACK_float_complex,
    y: *const __LAPACK_float_complex,
) {
    dyload_lib().cladiv_.unwrap()(ret, x, y)
}

pub unsafe fn zladiv_(
    ret: *mut __LAPACK_double_complex,
    x: *const __LAPACK_double_complex,
    y: *const __LAPACK_double_complex,
) {
    dyload_lib().zladiv_.unwrap()(ret, x, y)
}

pub unsafe fn slamc4_(emin: *mut lapack_int, start: *const f32, base: *const lapack_int) {
    dyload_lib().slamc4_.unwrap()(emin, start, base)
}

pub unsafe fn slasq2_(n: *const lapack_int, z: *mut f32, info: *mut lapack_int) {
    dyload_lib().slasq2_.unwrap()(n, z, info)
}

pub unsafe fn clacgv_(
    n: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    incx: *const lapack_int,
) {
    dyload_lib().clacgv_.unwrap()(n, x, incx)
}

pub unsafe fn slaruv_(iseed: *mut lapack_int, n: *const lapack_int, x: *mut f32) {
    dyload_lib().slaruv_.unwrap()(iseed, n, x)
}

pub unsafe fn dlamc4_(emin: *mut lapack_int, start: *const f64, base: *const lapack_int) {
    dyload_lib().dlamc4_.unwrap()(emin, start, base)
}

pub unsafe fn dlasq2_(n: *const lapack_int, z: *mut f64, info: *mut lapack_int) {
    dyload_lib().dlasq2_.unwrap()(n, z, info)
}

pub unsafe fn dlaruv_(iseed: *mut lapack_int, n: *const lapack_int, x: *mut f64) {
    dyload_lib().dlaruv_.unwrap()(iseed, n, x)
}

pub unsafe fn ilaver_(
    vers_major: *mut lapack_int,
    vers_minor: *mut lapack_int,
    vers_patch: *mut lapack_int,
) {
    dyload_lib().ilaver_.unwrap()(vers_major, vers_minor, vers_patch)
}

pub unsafe fn zlacgv_(
    n: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    incx: *const lapack_int,
) {
    dyload_lib().zlacgv_.unwrap()(n, x, incx)
}

pub unsafe fn lsamen_(n: *const lapack_int, ca: *const c_char, cb: *const c_char) -> lapack_int {
    dyload_lib().lsamen_.unwrap()(n, ca, cb)
}

pub unsafe fn icmax1_(
    n: *const lapack_int,
    cx: *const __LAPACK_float_complex,
    incx: *const lapack_int,
) -> lapack_int {
    dyload_lib().icmax1_.unwrap()(n, cx, incx)
}

pub unsafe fn ieeeck_(ispec: *const lapack_int, zero: *const f32, one: *const f32) -> lapack_int {
    dyload_lib().ieeeck_.unwrap()(ispec, zero, one)
}

pub unsafe fn izmax1_(
    n: *const lapack_int,
    zx: *const __LAPACK_double_complex,
    incx: *const lapack_int,
) -> lapack_int {
    dyload_lib().izmax1_.unwrap()(n, zx, incx)
}

pub unsafe fn scsum1_(
    n: *const lapack_int,
    cx: *const __LAPACK_float_complex,
    incx: *const lapack_int,
) -> f32 {
    dyload_lib().scsum1_.unwrap()(n, cx, incx)
}

pub unsafe fn slapy3_(x: *const f32, y: *const f32, z: *const f32) -> f32 {
    dyload_lib().slapy3_.unwrap()(x, y, z)
}

pub unsafe fn slarmm_(anorm: *const f32, bnorm: *const f32, cnorm: *const f32) -> f32 {
    dyload_lib().slarmm_.unwrap()(anorm, bnorm, cnorm)
}

pub unsafe fn dlapy3_(x: *const f64, y: *const f64, z: *const f64) -> f64 {
    dyload_lib().dlapy3_.unwrap()(x, y, z)
}

pub unsafe fn dlarmm_(anorm: *const f64, bnorm: *const f64, cnorm: *const f64) -> f64 {
    dyload_lib().dlarmm_.unwrap()(anorm, bnorm, cnorm)
}

pub unsafe fn dzsum1_(
    n: *const lapack_int,
    cx: *const __LAPACK_double_complex,
    incx: *const lapack_int,
) -> f64 {
    dyload_lib().dzsum1_.unwrap()(n, cx, incx)
}

pub unsafe fn slamc1_(
    beta: *mut lapack_int,
    t: *mut lapack_int,
    rnd: *mut lapack_int,
    ieee1: *mut lapack_int,
) {
    dyload_lib().slamc1_.unwrap()(beta, t, rnd, ieee1)
}

pub unsafe fn slasrt_(id: *const c_char, n: *const lapack_int, d: *mut f32, info: *mut lapack_int) {
    dyload_lib().slasrt_.unwrap()(id, n, d, info)
}

pub unsafe fn csrscl_(
    n: *const lapack_int,
    sa: *const f32,
    sx: *mut __LAPACK_float_complex,
    incx: *const lapack_int,
) {
    dyload_lib().csrscl_.unwrap()(n, sa, sx, incx)
}

pub unsafe fn cla_wwaddw_(
    n: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    y: *mut __LAPACK_float_complex,
    w: *const __LAPACK_float_complex,
) {
    dyload_lib().cla_wwaddw_.unwrap()(n, x, y, w)
}

pub unsafe fn slarnv_(
    idist: *const lapack_int,
    iseed: *mut lapack_int,
    n: *const lapack_int,
    x: *mut f32,
) {
    dyload_lib().slarnv_.unwrap()(idist, iseed, n, x)
}

pub unsafe fn ssterf_(n: *const lapack_int, d: *mut f32, e: *mut f32, info: *mut lapack_int) {
    dyload_lib().ssterf_.unwrap()(n, d, e, info)
}

pub unsafe fn slarrr_(n: *const lapack_int, d: *const f32, e: *const f32, info: *mut lapack_int) {
    dyload_lib().slarrr_.unwrap()(n, d, e, info)
}

pub unsafe fn cpptrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cpptrf_.unwrap()(uplo, n, ap, info)
}

pub unsafe fn clarnv_(
    idist: *const lapack_int,
    iseed: *mut lapack_int,
    n: *const lapack_int,
    x: *mut __LAPACK_float_complex,
) {
    dyload_lib().clarnv_.unwrap()(idist, iseed, n, x)
}

pub unsafe fn cpptri_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cpptri_.unwrap()(uplo, n, ap, info)
}

pub unsafe fn spttrf_(n: *const lapack_int, d: *mut f32, e: *mut f32, info: *mut lapack_int) {
    dyload_lib().spttrf_.unwrap()(n, d, e, info)
}

pub unsafe fn cpttrf_(
    n: *const lapack_int,
    d: *mut f32,
    e: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cpttrf_.unwrap()(n, d, e, info)
}

pub unsafe fn dlamc1_(
    beta: *mut lapack_int,
    t: *mut lapack_int,
    rnd: *mut lapack_int,
    ieee1: *mut lapack_int,
) {
    dyload_lib().dlamc1_.unwrap()(beta, t, rnd, ieee1)
}

pub unsafe fn dlasrt_(id: *const c_char, n: *const lapack_int, d: *mut f64, info: *mut lapack_int) {
    dyload_lib().dlasrt_.unwrap()(id, n, d, info)
}

pub unsafe fn dlarnv_(
    idist: *const lapack_int,
    iseed: *mut lapack_int,
    n: *const lapack_int,
    x: *mut f64,
) {
    dyload_lib().dlarnv_.unwrap()(idist, iseed, n, x)
}

pub unsafe fn dsterf_(n: *const lapack_int, d: *mut f64, e: *mut f64, info: *mut lapack_int) {
    dyload_lib().dsterf_.unwrap()(n, d, e, info)
}

pub unsafe fn drscl_(n: *const lapack_int, sa: *const f64, sx: *mut f64, incx: *const lapack_int) {
    dyload_lib().drscl_.unwrap()(n, sa, sx, incx)
}

pub unsafe fn dla_wwaddw_(n: *const lapack_int, x: *mut f64, y: *mut f64, w: *const f64) {
    dyload_lib().dla_wwaddw_.unwrap()(n, x, y, w)
}

pub unsafe fn dlarrr_(n: *const lapack_int, d: *const f64, e: *const f64, info: *mut lapack_int) {
    dyload_lib().dlarrr_.unwrap()(n, d, e, info)
}

pub unsafe fn dpptrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dpptrf_.unwrap()(uplo, n, ap, info)
}

pub unsafe fn dpptri_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dpptri_.unwrap()(uplo, n, ap, info)
}

pub unsafe fn dpttrf_(n: *const lapack_int, d: *mut f64, e: *mut f64, info: *mut lapack_int) {
    dyload_lib().dpttrf_.unwrap()(n, d, e, info)
}

pub unsafe fn srscl_(n: *const lapack_int, sa: *const f32, sx: *mut f32, incx: *const lapack_int) {
    dyload_lib().srscl_.unwrap()(n, sa, sx, incx)
}

pub unsafe fn sla_wwaddw_(n: *const lapack_int, x: *mut f32, y: *mut f32, w: *const f32) {
    dyload_lib().sla_wwaddw_.unwrap()(n, x, y, w)
}

pub unsafe fn spptrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().spptrf_.unwrap()(uplo, n, ap, info)
}

pub unsafe fn spptri_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().spptri_.unwrap()(uplo, n, ap, info)
}

pub unsafe fn zdrscl_(
    n: *const lapack_int,
    sa: *const f64,
    sx: *mut __LAPACK_double_complex,
    incx: *const lapack_int,
) {
    dyload_lib().zdrscl_.unwrap()(n, sa, sx, incx)
}

pub unsafe fn zla_wwaddw_(
    n: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    y: *mut __LAPACK_double_complex,
    w: *const __LAPACK_double_complex,
) {
    dyload_lib().zla_wwaddw_.unwrap()(n, x, y, w)
}

pub unsafe fn zpptrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zpptrf_.unwrap()(uplo, n, ap, info)
}

pub unsafe fn zlarnv_(
    idist: *const lapack_int,
    iseed: *mut lapack_int,
    n: *const lapack_int,
    x: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlarnv_.unwrap()(idist, iseed, n, x)
}

pub unsafe fn zpptri_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zpptri_.unwrap()(uplo, n, ap, info)
}

pub unsafe fn zpttrf_(
    n: *const lapack_int,
    d: *mut f64,
    e: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zpttrf_.unwrap()(n, d, e, info)
}

pub unsafe fn ilaclc_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
) -> lapack_int {
    dyload_lib().ilaclc_.unwrap()(m, n, a, lda)
}

pub unsafe fn ilaclr_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
) -> lapack_int {
    dyload_lib().ilaclr_.unwrap()(m, n, a, lda)
}

pub unsafe fn iladlc_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
) -> lapack_int {
    dyload_lib().iladlc_.unwrap()(m, n, a, lda)
}

pub unsafe fn iladlr_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
) -> lapack_int {
    dyload_lib().iladlr_.unwrap()(m, n, a, lda)
}

pub unsafe fn ilaslc_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
) -> lapack_int {
    dyload_lib().ilaslc_.unwrap()(m, n, a, lda)
}

pub unsafe fn ilaslr_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
) -> lapack_int {
    dyload_lib().ilaslr_.unwrap()(m, n, a, lda)
}

pub unsafe fn ilazlc_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
) -> lapack_int {
    dyload_lib().ilazlc_.unwrap()(m, n, a, lda)
}

pub unsafe fn ilazlr_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
) -> lapack_int {
    dyload_lib().ilazlr_.unwrap()(m, n, a, lda)
}

pub unsafe fn slanst_(
    norm: *const c_char,
    n: *const lapack_int,
    d: *const f32,
    e: *const f32,
) -> f32 {
    dyload_lib().slanst_.unwrap()(norm, n, d, e)
}

pub unsafe fn clanht_(
    norm: *const c_char,
    n: *const lapack_int,
    d: *const f32,
    e: *const __LAPACK_float_complex,
) -> f32 {
    dyload_lib().clanht_.unwrap()(norm, n, d, e)
}

pub unsafe fn dlanst_(
    norm: *const c_char,
    n: *const lapack_int,
    d: *const f64,
    e: *const f64,
) -> f64 {
    dyload_lib().dlanst_.unwrap()(norm, n, d, e)
}

pub unsafe fn zlanht_(
    norm: *const c_char,
    n: *const lapack_int,
    d: *const f64,
    e: *const __LAPACK_double_complex,
) -> f64 {
    dyload_lib().zlanht_.unwrap()(norm, n, d, e)
}

pub unsafe fn slartgp_(f: *const f32, g: *const f32, cs: *mut f32, sn: *mut f32, r: *mut f32) {
    dyload_lib().slartgp_.unwrap()(f, g, cs, sn, r)
}

pub unsafe fn slartgs_(
    x: *const f32,
    y: *const f32,
    sigma: *const f32,
    cs: *mut f32,
    sn: *mut f32,
) {
    dyload_lib().slartgs_.unwrap()(x, y, sigma, cs, sn)
}

pub unsafe fn slas2_(
    f: *const f32,
    g: *const f32,
    h: *const f32,
    ssmin: *mut f32,
    ssmax: *mut f32,
) {
    dyload_lib().slas2_.unwrap()(f, g, h, ssmin, ssmax)
}

pub unsafe fn slartg_(f: *const f32, g: *const f32, cs: *mut f32, sn: *mut f32, r: *mut f32) {
    dyload_lib().slartg_.unwrap()(f, g, cs, sn, r)
}

pub unsafe fn slasq1_(
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slasq1_.unwrap()(n, d, e, work, info)
}

pub unsafe fn clartg_(
    f: *const __LAPACK_float_complex,
    g: *const __LAPACK_float_complex,
    cs: *mut f32,
    sn: *mut __LAPACK_float_complex,
    r: *mut __LAPACK_float_complex,
) {
    dyload_lib().clartg_.unwrap()(f, g, cs, sn, r)
}

pub unsafe fn classq_(
    n: *const lapack_int,
    x: *const __LAPACK_float_complex,
    incx: *const lapack_int,
    scale: *mut f32,
    sumsq: *mut f32,
) {
    dyload_lib().classq_.unwrap()(n, x, incx, scale, sumsq)
}

pub unsafe fn clascl2_(
    m: *const lapack_int,
    n: *const lapack_int,
    d: *const f32,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
) {
    dyload_lib().clascl2_.unwrap()(m, n, d, x, ldx)
}

pub unsafe fn clarfg_(
    n: *const lapack_int,
    alpha: *mut __LAPACK_float_complex,
    x: *mut __LAPACK_float_complex,
    incx: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
) {
    dyload_lib().clarfg_.unwrap()(n, alpha, x, incx, tau)
}

pub unsafe fn slassq_(
    n: *const lapack_int,
    x: *const f32,
    incx: *const lapack_int,
    scale: *mut f32,
    sumsq: *mut f32,
) {
    dyload_lib().slassq_.unwrap()(n, x, incx, scale, sumsq)
}

pub unsafe fn clarfgp_(
    n: *const lapack_int,
    alpha: *mut __LAPACK_float_complex,
    x: *mut __LAPACK_float_complex,
    incx: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
) {
    dyload_lib().clarfgp_.unwrap()(n, alpha, x, incx, tau)
}

pub unsafe fn slae2_(a: *const f32, b: *const f32, c: *const f32, rt1: *mut f32, rt2: *mut f32) {
    dyload_lib().slae2_.unwrap()(a, b, c, rt1, rt2)
}

pub unsafe fn cpotrf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpotrf2_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn cpotrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpotrf_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn chptrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chptrf_.unwrap()(uplo, n, ap, ipiv, info)
}

pub unsafe fn clacon_(
    n: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    x: *mut __LAPACK_float_complex,
    est: *mut f32,
    kase: *mut lapack_int,
) {
    dyload_lib().clacon_.unwrap()(n, v, x, est, kase)
}

pub unsafe fn clarfp_(
    n: *const lapack_int,
    alpha: *mut __LAPACK_float_complex,
    x: *mut __LAPACK_float_complex,
    incx: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
) {
    dyload_lib().clarfp_.unwrap()(n, alpha, x, incx, tau)
}

pub unsafe fn clarscl2_(
    m: *const lapack_int,
    n: *const lapack_int,
    d: *const f32,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
) {
    dyload_lib().clarscl2_.unwrap()(m, n, d, x, ldx)
}

pub unsafe fn clauu2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clauu2_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn clauum_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clauum_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn cpotf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpotf2_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn cpftrf_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cpftrf_.unwrap()(transr, uplo, n, a, info)
}

pub unsafe fn cpftri_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cpftri_.unwrap()(transr, uplo, n, a, info)
}

pub unsafe fn cpotri_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpotri_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn ctptri_(
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ctptri_.unwrap()(uplo, diag, n, ap, info)
}

pub unsafe fn csptrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csptrf_.unwrap()(uplo, n, ap, ipiv, info)
}

pub unsafe fn dlartgp_(f: *const f64, g: *const f64, cs: *mut f64, sn: *mut f64, r: *mut f64) {
    dyload_lib().dlartgp_.unwrap()(f, g, cs, sn, r)
}

pub unsafe fn dlartgs_(
    x: *const f64,
    y: *const f64,
    sigma: *const f64,
    cs: *mut f64,
    sn: *mut f64,
) {
    dyload_lib().dlartgs_.unwrap()(x, y, sigma, cs, sn)
}

pub unsafe fn dlas2_(
    f: *const f64,
    g: *const f64,
    h: *const f64,
    ssmin: *mut f64,
    ssmax: *mut f64,
) {
    dyload_lib().dlas2_.unwrap()(f, g, h, ssmin, ssmax)
}

pub unsafe fn dlassq_(
    n: *const lapack_int,
    x: *const f64,
    incx: *const lapack_int,
    scale: *mut f64,
    sumsq: *mut f64,
) {
    dyload_lib().dlassq_.unwrap()(n, x, incx, scale, sumsq)
}

pub unsafe fn dlartg_(f: *const f64, g: *const f64, cs: *mut f64, sn: *mut f64, r: *mut f64) {
    dyload_lib().dlartg_.unwrap()(f, g, cs, sn, r)
}

pub unsafe fn dlasq1_(
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlasq1_.unwrap()(n, d, e, work, info)
}

pub unsafe fn dlae2_(a: *const f64, b: *const f64, c: *const f64, rt1: *mut f64, rt2: *mut f64) {
    dyload_lib().dlae2_.unwrap()(a, b, c, rt1, rt2)
}

pub unsafe fn dlascl2_(
    m: *const lapack_int,
    n: *const lapack_int,
    d: *const f64,
    x: *mut f64,
    ldx: *const lapack_int,
) {
    dyload_lib().dlascl2_.unwrap()(m, n, d, x, ldx)
}

pub unsafe fn dlarfg_(
    n: *const lapack_int,
    alpha: *mut f64,
    x: *mut f64,
    incx: *const lapack_int,
    tau: *mut f64,
) {
    dyload_lib().dlarfg_.unwrap()(n, alpha, x, incx, tau)
}

pub unsafe fn dlarfgp_(
    n: *const lapack_int,
    alpha: *mut f64,
    x: *mut f64,
    incx: *const lapack_int,
    tau: *mut f64,
) {
    dyload_lib().dlarfgp_.unwrap()(n, alpha, x, incx, tau)
}

pub unsafe fn dlarfp_(
    n: *const lapack_int,
    alpha: *mut f64,
    x: *mut f64,
    incx: *const lapack_int,
    tau: *mut f64,
) {
    dyload_lib().dlarfp_.unwrap()(n, alpha, x, incx, tau)
}

pub unsafe fn dlarscl2_(
    m: *const lapack_int,
    n: *const lapack_int,
    d: *const f64,
    x: *mut f64,
    ldx: *const lapack_int,
) {
    dyload_lib().dlarscl2_.unwrap()(m, n, d, x, ldx)
}

pub unsafe fn dlauu2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlauu2_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn dlauum_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlauum_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn dpotf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpotf2_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn dpotrf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpotrf2_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn dpotrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpotrf_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn dpftrf_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dpftrf_.unwrap()(transr, uplo, n, a, info)
}

pub unsafe fn dpftri_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dpftri_.unwrap()(transr, uplo, n, a, info)
}

pub unsafe fn dpotri_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpotri_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn dtptri_(
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtptri_.unwrap()(uplo, diag, n, ap, info)
}

pub unsafe fn spotrf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spotrf2_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn spotrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spotrf_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn dsptrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsptrf_.unwrap()(uplo, n, ap, ipiv, info)
}

pub unsafe fn slascl2_(
    m: *const lapack_int,
    n: *const lapack_int,
    d: *const f32,
    x: *mut f32,
    ldx: *const lapack_int,
) {
    dyload_lib().slascl2_.unwrap()(m, n, d, x, ldx)
}

pub unsafe fn slarfg_(
    n: *const lapack_int,
    alpha: *mut f32,
    x: *mut f32,
    incx: *const lapack_int,
    tau: *mut f32,
) {
    dyload_lib().slarfg_.unwrap()(n, alpha, x, incx, tau)
}

pub unsafe fn slarfgp_(
    n: *const lapack_int,
    alpha: *mut f32,
    x: *mut f32,
    incx: *const lapack_int,
    tau: *mut f32,
) {
    dyload_lib().slarfgp_.unwrap()(n, alpha, x, incx, tau)
}

pub unsafe fn slarfp_(
    n: *const lapack_int,
    alpha: *mut f32,
    x: *mut f32,
    incx: *const lapack_int,
    tau: *mut f32,
) {
    dyload_lib().slarfp_.unwrap()(n, alpha, x, incx, tau)
}

pub unsafe fn slarscl2_(
    m: *const lapack_int,
    n: *const lapack_int,
    d: *const f32,
    x: *mut f32,
    ldx: *const lapack_int,
) {
    dyload_lib().slarscl2_.unwrap()(m, n, d, x, ldx)
}

pub unsafe fn slauu2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slauu2_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn slauum_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slauum_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn spotf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spotf2_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn spftrf_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().spftrf_.unwrap()(transr, uplo, n, a, info)
}

pub unsafe fn spftri_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().spftri_.unwrap()(transr, uplo, n, a, info)
}

pub unsafe fn spotri_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spotri_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn stptri_(
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().stptri_.unwrap()(uplo, diag, n, ap, info)
}

pub unsafe fn ssptrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssptrf_.unwrap()(uplo, n, ap, ipiv, info)
}

pub unsafe fn zlassq_(
    n: *const lapack_int,
    x: *const __LAPACK_double_complex,
    incx: *const lapack_int,
    scale: *mut f64,
    sumsq: *mut f64,
) {
    dyload_lib().zlassq_.unwrap()(n, x, incx, scale, sumsq)
}

pub unsafe fn zpotrf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpotrf2_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn zpotrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpotrf_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn zlartg_(
    f: *const __LAPACK_double_complex,
    g: *const __LAPACK_double_complex,
    cs: *mut f64,
    sn: *mut __LAPACK_double_complex,
    r: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlartg_.unwrap()(f, g, cs, sn, r)
}

pub unsafe fn zlascl2_(
    m: *const lapack_int,
    n: *const lapack_int,
    d: *const f64,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
) {
    dyload_lib().zlascl2_.unwrap()(m, n, d, x, ldx)
}

pub unsafe fn zlarfg_(
    n: *const lapack_int,
    alpha: *mut __LAPACK_double_complex,
    x: *mut __LAPACK_double_complex,
    incx: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlarfg_.unwrap()(n, alpha, x, incx, tau)
}

pub unsafe fn zlarfgp_(
    n: *const lapack_int,
    alpha: *mut __LAPACK_double_complex,
    x: *mut __LAPACK_double_complex,
    incx: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlarfgp_.unwrap()(n, alpha, x, incx, tau)
}

pub unsafe fn zhptrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhptrf_.unwrap()(uplo, n, ap, ipiv, info)
}

pub unsafe fn zlacon_(
    n: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    x: *mut __LAPACK_double_complex,
    est: *mut f64,
    kase: *mut lapack_int,
) {
    dyload_lib().zlacon_.unwrap()(n, v, x, est, kase)
}

pub unsafe fn zlarfp_(
    n: *const lapack_int,
    alpha: *mut __LAPACK_double_complex,
    x: *mut __LAPACK_double_complex,
    incx: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlarfp_.unwrap()(n, alpha, x, incx, tau)
}

pub unsafe fn zlarscl2_(
    m: *const lapack_int,
    n: *const lapack_int,
    d: *const f64,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
) {
    dyload_lib().zlarscl2_.unwrap()(m, n, d, x, ldx)
}

pub unsafe fn zlauu2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlauu2_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn zlauum_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlauum_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn zpotf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpotf2_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn zpftrf_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zpftrf_.unwrap()(transr, uplo, n, a, info)
}

pub unsafe fn zpftri_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zpftri_.unwrap()(transr, uplo, n, a, info)
}

pub unsafe fn zpotri_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpotri_.unwrap()(uplo, n, a, lda, info)
}

pub unsafe fn ztptri_(
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ztptri_.unwrap()(uplo, diag, n, ap, info)
}

pub unsafe fn zsptrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsptrf_.unwrap()(uplo, n, ap, ipiv, info)
}

pub unsafe fn clanhs_(
    norm: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().clanhs_.unwrap()(norm, n, a, lda, work)
}

pub unsafe fn clangt_(
    norm: *const c_char,
    n: *const lapack_int,
    dl: *const __LAPACK_float_complex,
    d: *const __LAPACK_float_complex,
    du: *const __LAPACK_float_complex,
) -> f32 {
    dyload_lib().clangt_.unwrap()(norm, n, dl, d, du)
}

pub unsafe fn clanhp_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    work: *mut f32,
) -> f32 {
    dyload_lib().clanhp_.unwrap()(norm, uplo, n, ap, work)
}

pub unsafe fn clansp_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    work: *mut f32,
) -> f32 {
    dyload_lib().clansp_.unwrap()(norm, uplo, n, ap, work)
}

pub unsafe fn slanhs_(
    norm: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().slanhs_.unwrap()(norm, n, a, lda, work)
}

pub unsafe fn slangt_(
    norm: *const c_char,
    n: *const lapack_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
) -> f32 {
    dyload_lib().slangt_.unwrap()(norm, n, dl, d, du)
}

pub unsafe fn slansp_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f32,
    work: *mut f32,
) -> f32 {
    dyload_lib().slansp_.unwrap()(norm, uplo, n, ap, work)
}

pub unsafe fn dlanhs_(
    norm: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().dlanhs_.unwrap()(norm, n, a, lda, work)
}

pub unsafe fn dlangt_(
    norm: *const c_char,
    n: *const lapack_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
) -> f64 {
    dyload_lib().dlangt_.unwrap()(norm, n, dl, d, du)
}

pub unsafe fn dlansp_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f64,
    work: *mut f64,
) -> f64 {
    dyload_lib().dlansp_.unwrap()(norm, uplo, n, ap, work)
}

pub unsafe fn zlanhs_(
    norm: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlanhs_.unwrap()(norm, n, a, lda, work)
}

pub unsafe fn zlangt_(
    norm: *const c_char,
    n: *const lapack_int,
    dl: *const __LAPACK_double_complex,
    d: *const __LAPACK_double_complex,
    du: *const __LAPACK_double_complex,
) -> f64 {
    dyload_lib().zlangt_.unwrap()(norm, n, dl, d, du)
}

pub unsafe fn zlanhp_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlanhp_.unwrap()(norm, uplo, n, ap, work)
}

pub unsafe fn zlansp_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlansp_.unwrap()(norm, uplo, n, ap, work)
}

pub unsafe fn slamc5_(
    beta: *const lapack_int,
    p: *const lapack_int,
    emin: *const lapack_int,
    ieee: *const lapack_int,
    emax: *mut lapack_int,
    rmax: *mut f32,
) {
    dyload_lib().slamc5_.unwrap()(beta, p, emin, ieee, emax, rmax)
}

pub unsafe fn clacn2_(
    n: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    x: *mut __LAPACK_float_complex,
    est: *mut f32,
    kase: *mut lapack_int,
    isave: *mut lapack_int,
) {
    dyload_lib().clacn2_.unwrap()(n, v, x, est, kase, isave)
}

pub unsafe fn sladiv1_(
    a: *mut f32,
    b: *const f32,
    c: *const f32,
    d: *const f32,
    p: *mut f32,
    q: *mut f32,
) {
    dyload_lib().sladiv1_.unwrap()(a, b, c, d, p, q)
}

pub unsafe fn sladiv_(
    a: *const f32,
    b: *const f32,
    c: *const f32,
    d: *const f32,
    p: *mut f32,
    q: *mut f32,
) {
    dyload_lib().sladiv_.unwrap()(a, b, c, d, p, q)
}

pub unsafe fn cla_lin_berr_(
    n: *const lapack_int,
    nz: *const lapack_int,
    nrhs: *const lapack_int,
    res: *const __LAPACK_float_complex,
    ayb: *const f32,
    berr: *mut f32,
) {
    dyload_lib().cla_lin_berr_.unwrap()(n, nz, nrhs, res, ayb, berr)
}

pub unsafe fn claqr1_(
    n: *const lapack_int,
    h: *const __LAPACK_float_complex,
    ldh: *const lapack_int,
    s1: *const __LAPACK_float_complex,
    s2: *const __LAPACK_float_complex,
    v: *mut __LAPACK_float_complex,
) {
    dyload_lib().claqr1_.unwrap()(n, h, ldh, s1, s2, v)
}

pub unsafe fn clapmr_(
    forwrd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    k: *mut lapack_int,
) {
    dyload_lib().clapmr_.unwrap()(forwrd, m, n, x, ldx, k)
}

pub unsafe fn slamrg_(
    n1: *const lapack_int,
    n2: *const lapack_int,
    a: *const f32,
    strd1: *const lapack_int,
    strd2: *const lapack_int,
    index: *mut lapack_int,
) {
    dyload_lib().slamrg_.unwrap()(n1, n2, a, strd1, strd2, index)
}

pub unsafe fn ctzrqf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ctzrqf_.unwrap()(m, n, a, lda, tau, info)
}

pub unsafe fn cgetrf2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgetrf2_.unwrap()(m, n, a, lda, ipiv, info)
}

pub unsafe fn cgetrf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgetrf_.unwrap()(m, n, a, lda, ipiv, info)
}

pub unsafe fn clapmt_(
    forwrd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    k: *mut lapack_int,
) {
    dyload_lib().clapmt_.unwrap()(forwrd, m, n, x, ldx, k)
}

pub unsafe fn cgetc2_(
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    jpiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgetc2_.unwrap()(n, a, lda, ipiv, jpiv, info)
}

pub unsafe fn cgetf2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgetf2_.unwrap()(m, n, a, lda, ipiv, info)
}

pub unsafe fn ctrti2_(
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctrti2_.unwrap()(uplo, diag, n, a, lda, info)
}

pub unsafe fn ctrtri_(
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctrtri_.unwrap()(uplo, diag, n, a, lda, info)
}

pub unsafe fn clapll_(
    n: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    incx: *const lapack_int,
    y: *mut __LAPACK_float_complex,
    incy: *const lapack_int,
    ssmin: *mut f32,
) {
    dyload_lib().clapll_.unwrap()(n, x, incx, y, incy, ssmin)
}

pub unsafe fn slaed5_(
    i: *const lapack_int,
    d: *const f32,
    z: *const f32,
    delta: *mut f32,
    rho: *const f32,
    dlam: *mut f32,
) {
    dyload_lib().slaed5_.unwrap()(i, d, z, delta, rho, dlam)
}

pub unsafe fn cpbstf_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpbstf_.unwrap()(uplo, n, kd, ab, ldab, info)
}

pub unsafe fn chetf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetf2_.unwrap()(uplo, n, a, lda, ipiv, info)
}

pub unsafe fn chetf2_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetf2_rook_.unwrap()(uplo, n, a, lda, ipiv, info)
}

pub unsafe fn cheswapr_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    i1: *const lapack_int,
    i2: *const lapack_int,
) {
    dyload_lib().cheswapr_.unwrap()(uplo, n, a, lda, i1, i2)
}

pub unsafe fn chpgst_(
    itype: *const lapack_int,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    bp: *const __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().chpgst_.unwrap()(itype, uplo, n, ap, bp, info)
}

pub unsafe fn chptri_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().chptri_.unwrap()(uplo, n, ap, ipiv, work, info)
}

pub unsafe fn claunhr_col_getrfnp2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    d: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().claunhr_col_getrfnp2_.unwrap()(m, n, a, lda, d, info)
}

pub unsafe fn claunhr_col_getrfnp_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    d: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().claunhr_col_getrfnp_.unwrap()(m, n, a, lda, d, info)
}

pub unsafe fn cpbtf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpbtf2_.unwrap()(uplo, n, kd, ab, ldab, info)
}

pub unsafe fn cpbtrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpbtrf_.unwrap()(uplo, n, kd, ab, ldab, info)
}

pub unsafe fn ctftri_(
    transr: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ctftri_.unwrap()(transr, uplo, diag, n, a, info)
}

pub unsafe fn cspr_(
    uplo: *const c_char,
    n: *const lapack_int,
    alpha: *const __LAPACK_float_complex,
    x: *const __LAPACK_float_complex,
    incx: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
) {
    dyload_lib().cspr_.unwrap()(uplo, n, alpha, x, incx, ap)
}

pub unsafe fn csptri_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().csptri_.unwrap()(uplo, n, ap, ipiv, work, info)
}

pub unsafe fn csytf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytf2_.unwrap()(uplo, n, a, lda, ipiv, info)
}

pub unsafe fn csytf2_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytf2_rook_.unwrap()(uplo, n, a, lda, ipiv, info)
}

pub unsafe fn csyswapr_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    i1: *const lapack_int,
    i2: *const lapack_int,
) {
    dyload_lib().csyswapr_.unwrap()(uplo, n, a, lda, i1, i2)
}

pub unsafe fn ctfttp_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    arf: *const __LAPACK_float_complex,
    ap: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ctfttp_.unwrap()(transr, uplo, n, arf, ap, info)
}

pub unsafe fn ctpttf_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    arf: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ctpttf_.unwrap()(transr, uplo, n, ap, arf, info)
}

pub unsafe fn ctpttr_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctpttr_.unwrap()(uplo, n, ap, a, lda, info)
}

pub unsafe fn ctrttp_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ctrttp_.unwrap()(uplo, n, a, lda, ap, info)
}

pub unsafe fn dlamc5_(
    beta: *const lapack_int,
    p: *const lapack_int,
    emin: *const lapack_int,
    ieee: *const lapack_int,
    emax: *mut lapack_int,
    rmax: *mut f64,
) {
    dyload_lib().dlamc5_.unwrap()(beta, p, emin, ieee, emax, rmax)
}

pub unsafe fn dlamrg_(
    n1: *const lapack_int,
    n2: *const lapack_int,
    a: *const f64,
    dtrd1: *const lapack_int,
    dtrd2: *const lapack_int,
    index: *mut lapack_int,
) {
    dyload_lib().dlamrg_.unwrap()(n1, n2, a, dtrd1, dtrd2, index)
}

pub unsafe fn ddisna_(
    job: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    d: *const f64,
    sep: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().ddisna_.unwrap()(job, m, n, d, sep, info)
}

pub unsafe fn dla_lin_berr_(
    n: *const lapack_int,
    nz: *const lapack_int,
    nrhs: *const lapack_int,
    res: *const f64,
    ayb: *const f64,
    berr: *mut f64,
) {
    dyload_lib().dla_lin_berr_.unwrap()(n, nz, nrhs, res, ayb, berr)
}

pub unsafe fn dladiv1_(
    a: *mut f64,
    b: *const f64,
    c: *const f64,
    d: *const f64,
    p: *mut f64,
    q: *mut f64,
) {
    dyload_lib().dladiv1_.unwrap()(a, b, c, d, p, q)
}

pub unsafe fn dladiv_(
    a: *const f64,
    b: *const f64,
    c: *const f64,
    d: *const f64,
    p: *mut f64,
    q: *mut f64,
) {
    dyload_lib().dladiv_.unwrap()(a, b, c, d, p, q)
}

pub unsafe fn dtzrqf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtzrqf_.unwrap()(m, n, a, lda, tau, info)
}

pub unsafe fn dgetrf2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgetrf2_.unwrap()(m, n, a, lda, ipiv, info)
}

pub unsafe fn dgetrf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgetrf_.unwrap()(m, n, a, lda, ipiv, info)
}

pub unsafe fn dlapmt_(
    forwrd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    k: *mut lapack_int,
) {
    dyload_lib().dlapmt_.unwrap()(forwrd, m, n, x, ldx, k)
}

pub unsafe fn dgetc2_(
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    jpiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgetc2_.unwrap()(n, a, lda, ipiv, jpiv, info)
}

pub unsafe fn dgetf2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgetf2_.unwrap()(m, n, a, lda, ipiv, info)
}

pub unsafe fn dtrti2_(
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtrti2_.unwrap()(uplo, diag, n, a, lda, info)
}

pub unsafe fn dtrtri_(
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtrtri_.unwrap()(uplo, diag, n, a, lda, info)
}

pub unsafe fn dlapll_(
    n: *const lapack_int,
    x: *mut f64,
    incx: *const lapack_int,
    y: *mut f64,
    incy: *const lapack_int,
    ssmin: *mut f64,
) {
    dyload_lib().dlapll_.unwrap()(n, x, incx, y, incy, ssmin)
}

pub unsafe fn dlacon_(
    n: *const lapack_int,
    v: *mut f64,
    x: *mut f64,
    isgn: *mut lapack_int,
    est: *mut f64,
    kase: *mut lapack_int,
) {
    dyload_lib().dlacon_.unwrap()(n, v, x, isgn, est, kase)
}

pub unsafe fn dlaed5_(
    i: *const lapack_int,
    d: *const f64,
    z: *const f64,
    delta: *mut f64,
    rho: *const f64,
    dlam: *mut f64,
) {
    dyload_lib().dlaed5_.unwrap()(i, d, z, delta, rho, dlam)
}

pub unsafe fn dlaorhr_col_getrfnp2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    d: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlaorhr_col_getrfnp2_.unwrap()(m, n, a, lda, d, info)
}

pub unsafe fn dlaorhr_col_getrfnp_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    d: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlaorhr_col_getrfnp_.unwrap()(m, n, a, lda, d, info)
}

pub unsafe fn dlapmr_(
    forwrd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    k: *mut lapack_int,
) {
    dyload_lib().dlapmr_.unwrap()(forwrd, m, n, x, ldx, k)
}

pub unsafe fn dpbstf_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpbstf_.unwrap()(uplo, n, kd, ab, ldab, info)
}

pub unsafe fn dpbtf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpbtf2_.unwrap()(uplo, n, kd, ab, ldab, info)
}

pub unsafe fn dpbtrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpbtrf_.unwrap()(uplo, n, kd, ab, ldab, info)
}

pub unsafe fn dtftri_(
    transr: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtftri_.unwrap()(transr, uplo, diag, n, a, info)
}

pub unsafe fn dptts2_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f64,
    e: *const f64,
    b: *mut f64,
    ldb: *const lapack_int,
) {
    dyload_lib().dptts2_.unwrap()(n, nrhs, d, e, b, ldb)
}

pub unsafe fn sgetrf2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgetrf2_.unwrap()(m, n, a, lda, ipiv, info)
}

pub unsafe fn sgetrf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgetrf_.unwrap()(m, n, a, lda, ipiv, info)
}

pub unsafe fn dspgst_(
    itype: *const lapack_int,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    bp: *const f64,
    info: *mut lapack_int,
) {
    dyload_lib().dspgst_.unwrap()(itype, uplo, n, ap, bp, info)
}

pub unsafe fn dsptri_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    ipiv: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsptri_.unwrap()(uplo, n, ap, ipiv, work, info)
}

pub unsafe fn dsytf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytf2_.unwrap()(uplo, n, a, lda, ipiv, info)
}

pub unsafe fn dsytf2_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytf2_rook_.unwrap()(uplo, n, a, lda, ipiv, info)
}

pub unsafe fn dsyswapr_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    i1: *const lapack_int,
    i2: *const lapack_int,
) {
    dyload_lib().dsyswapr_.unwrap()(uplo, n, a, lda, i1, i2)
}

pub unsafe fn dtfttp_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    arf: *const f64,
    ap: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtfttp_.unwrap()(transr, uplo, n, arf, ap, info)
}

pub unsafe fn dtpttf_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f64,
    arf: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtpttf_.unwrap()(transr, uplo, n, ap, arf, info)
}

pub unsafe fn dtpttr_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f64,
    a: *mut f64,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtpttr_.unwrap()(uplo, n, ap, a, lda, info)
}

pub unsafe fn dtrttp_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    ap: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtrttp_.unwrap()(uplo, n, a, lda, ap, info)
}

pub unsafe fn sdisna_(
    job: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    d: *const f32,
    sep: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sdisna_.unwrap()(job, m, n, d, sep, info)
}

pub unsafe fn sla_lin_berr_(
    n: *const lapack_int,
    nz: *const lapack_int,
    nrhs: *const lapack_int,
    res: *const f32,
    ayb: *const f32,
    berr: *mut f32,
) {
    dyload_lib().sla_lin_berr_.unwrap()(n, nz, nrhs, res, ayb, berr)
}

pub unsafe fn stzrqf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().stzrqf_.unwrap()(m, n, a, lda, tau, info)
}

pub unsafe fn slapmt_(
    forwrd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    k: *mut lapack_int,
) {
    dyload_lib().slapmt_.unwrap()(forwrd, m, n, x, ldx, k)
}

pub unsafe fn sgetc2_(
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    jpiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgetc2_.unwrap()(n, a, lda, ipiv, jpiv, info)
}

pub unsafe fn sgetf2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgetf2_.unwrap()(m, n, a, lda, ipiv, info)
}

pub unsafe fn strti2_(
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().strti2_.unwrap()(uplo, diag, n, a, lda, info)
}

pub unsafe fn strtri_(
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().strtri_.unwrap()(uplo, diag, n, a, lda, info)
}

pub unsafe fn slapll_(
    n: *const lapack_int,
    x: *mut f32,
    incx: *const lapack_int,
    y: *mut f32,
    incy: *const lapack_int,
    ssmin: *mut f32,
) {
    dyload_lib().slapll_.unwrap()(n, x, incx, y, incy, ssmin)
}

pub unsafe fn slacon_(
    n: *const lapack_int,
    v: *mut f32,
    x: *mut f32,
    isgn: *mut lapack_int,
    est: *mut f32,
    kase: *mut lapack_int,
) {
    dyload_lib().slacon_.unwrap()(n, v, x, isgn, est, kase)
}

pub unsafe fn slaorhr_col_getrfnp2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    d: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slaorhr_col_getrfnp2_.unwrap()(m, n, a, lda, d, info)
}

pub unsafe fn slaorhr_col_getrfnp_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    d: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slaorhr_col_getrfnp_.unwrap()(m, n, a, lda, d, info)
}

pub unsafe fn slapmr_(
    forwrd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    k: *mut lapack_int,
) {
    dyload_lib().slapmr_.unwrap()(forwrd, m, n, x, ldx, k)
}

pub unsafe fn spbstf_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spbstf_.unwrap()(uplo, n, kd, ab, ldab, info)
}

pub unsafe fn spbtf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spbtf2_.unwrap()(uplo, n, kd, ab, ldab, info)
}

pub unsafe fn spbtrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spbtrf_.unwrap()(uplo, n, kd, ab, ldab, info)
}

pub unsafe fn stftri_(
    transr: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().stftri_.unwrap()(transr, uplo, diag, n, a, info)
}

pub unsafe fn sptts2_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f32,
    e: *const f32,
    b: *mut f32,
    ldb: *const lapack_int,
) {
    dyload_lib().sptts2_.unwrap()(n, nrhs, d, e, b, ldb)
}

pub unsafe fn sspgst_(
    itype: *const lapack_int,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    bp: *const f32,
    info: *mut lapack_int,
) {
    dyload_lib().sspgst_.unwrap()(itype, uplo, n, ap, bp, info)
}

pub unsafe fn ssptri_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    ipiv: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssptri_.unwrap()(uplo, n, ap, ipiv, work, info)
}

pub unsafe fn ssytf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytf2_.unwrap()(uplo, n, a, lda, ipiv, info)
}

pub unsafe fn ssytf2_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytf2_rook_.unwrap()(uplo, n, a, lda, ipiv, info)
}

pub unsafe fn ssyswapr_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    i1: *const lapack_int,
    i2: *const lapack_int,
) {
    dyload_lib().ssyswapr_.unwrap()(uplo, n, a, lda, i1, i2)
}

pub unsafe fn stfttp_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    arf: *const f32,
    ap: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().stfttp_.unwrap()(transr, uplo, n, arf, ap, info)
}

pub unsafe fn stpttf_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f32,
    arf: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().stpttf_.unwrap()(transr, uplo, n, ap, arf, info)
}

pub unsafe fn stpttr_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f32,
    a: *mut f32,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stpttr_.unwrap()(uplo, n, ap, a, lda, info)
}

pub unsafe fn strttp_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    ap: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().strttp_.unwrap()(uplo, n, a, lda, ap, info)
}

pub unsafe fn zgetrf2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgetrf2_.unwrap()(m, n, a, lda, ipiv, info)
}

pub unsafe fn zgetrf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgetrf_.unwrap()(m, n, a, lda, ipiv, info)
}

pub unsafe fn zlacn2_(
    n: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    x: *mut __LAPACK_double_complex,
    est: *mut f64,
    kase: *mut lapack_int,
    isave: *mut lapack_int,
) {
    dyload_lib().zlacn2_.unwrap()(n, v, x, est, kase, isave)
}

pub unsafe fn zla_lin_berr_(
    n: *const lapack_int,
    nz: *const lapack_int,
    nrhs: *const lapack_int,
    res: *const __LAPACK_double_complex,
    ayb: *const f64,
    berr: *mut f64,
) {
    dyload_lib().zla_lin_berr_.unwrap()(n, nz, nrhs, res, ayb, berr)
}

pub unsafe fn zlaqr1_(
    n: *const lapack_int,
    h: *const __LAPACK_double_complex,
    ldh: *const lapack_int,
    s1: *const __LAPACK_double_complex,
    s2: *const __LAPACK_double_complex,
    v: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlaqr1_.unwrap()(n, h, ldh, s1, s2, v)
}

pub unsafe fn zlapmr_(
    forwrd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    k: *mut lapack_int,
) {
    dyload_lib().zlapmr_.unwrap()(forwrd, m, n, x, ldx, k)
}

pub unsafe fn ztzrqf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ztzrqf_.unwrap()(m, n, a, lda, tau, info)
}

pub unsafe fn zlapmt_(
    forwrd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    k: *mut lapack_int,
) {
    dyload_lib().zlapmt_.unwrap()(forwrd, m, n, x, ldx, k)
}

pub unsafe fn zgetc2_(
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    jpiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgetc2_.unwrap()(n, a, lda, ipiv, jpiv, info)
}

pub unsafe fn zgetf2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgetf2_.unwrap()(m, n, a, lda, ipiv, info)
}

pub unsafe fn ztrti2_(
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztrti2_.unwrap()(uplo, diag, n, a, lda, info)
}

pub unsafe fn ztrtri_(
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztrtri_.unwrap()(uplo, diag, n, a, lda, info)
}

pub unsafe fn zlapll_(
    n: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    incx: *const lapack_int,
    y: *mut __LAPACK_double_complex,
    incy: *const lapack_int,
    ssmin: *mut f64,
) {
    dyload_lib().zlapll_.unwrap()(n, x, incx, y, incy, ssmin)
}

pub unsafe fn zpbstf_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpbstf_.unwrap()(uplo, n, kd, ab, ldab, info)
}

pub unsafe fn zhetf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetf2_.unwrap()(uplo, n, a, lda, ipiv, info)
}

pub unsafe fn zhetf2_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetf2_rook_.unwrap()(uplo, n, a, lda, ipiv, info)
}

pub unsafe fn zheswapr_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    i1: *const lapack_int,
    i2: *const lapack_int,
) {
    dyload_lib().zheswapr_.unwrap()(uplo, n, a, lda, i1, i2)
}

pub unsafe fn zhpgst_(
    itype: *const lapack_int,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    bp: *const __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zhpgst_.unwrap()(itype, uplo, n, ap, bp, info)
}

pub unsafe fn zhptri_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zhptri_.unwrap()(uplo, n, ap, ipiv, work, info)
}

pub unsafe fn zlaunhr_col_getrfnp2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    d: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zlaunhr_col_getrfnp2_.unwrap()(m, n, a, lda, d, info)
}

pub unsafe fn zlaunhr_col_getrfnp_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    d: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zlaunhr_col_getrfnp_.unwrap()(m, n, a, lda, d, info)
}

pub unsafe fn zpbtf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpbtf2_.unwrap()(uplo, n, kd, ab, ldab, info)
}

pub unsafe fn zpbtrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpbtrf_.unwrap()(uplo, n, kd, ab, ldab, info)
}

pub unsafe fn ztftri_(
    transr: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ztftri_.unwrap()(transr, uplo, diag, n, a, info)
}

pub unsafe fn zspr_(
    uplo: *const c_char,
    n: *const lapack_int,
    alpha: *const __LAPACK_double_complex,
    x: *const __LAPACK_double_complex,
    incx: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
) {
    dyload_lib().zspr_.unwrap()(uplo, n, alpha, x, incx, ap)
}

pub unsafe fn zsptri_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zsptri_.unwrap()(uplo, n, ap, ipiv, work, info)
}

pub unsafe fn zsytf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytf2_.unwrap()(uplo, n, a, lda, ipiv, info)
}

pub unsafe fn zsytf2_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytf2_rook_.unwrap()(uplo, n, a, lda, ipiv, info)
}

pub unsafe fn zsyswapr_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    i1: *const lapack_int,
    i2: *const lapack_int,
) {
    dyload_lib().zsyswapr_.unwrap()(uplo, n, a, lda, i1, i2)
}

pub unsafe fn ztfttp_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    arf: *const __LAPACK_double_complex,
    ap: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ztfttp_.unwrap()(transr, uplo, n, arf, ap, info)
}

pub unsafe fn ztpttf_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    arf: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ztpttf_.unwrap()(transr, uplo, n, ap, arf, info)
}

pub unsafe fn ztpttr_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztpttr_.unwrap()(uplo, n, ap, a, lda, info)
}

pub unsafe fn ztrttp_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ztrttp_.unwrap()(uplo, n, a, lda, ap, info)
}

pub unsafe fn slaneg_(
    n: *const lapack_int,
    d: *const f32,
    lld: *const f32,
    sigma: *const f32,
    pivmin: *const f32,
    r: *const lapack_int,
) -> lapack_int {
    dyload_lib().slaneg_.unwrap()(n, d, lld, sigma, pivmin, r)
}

pub unsafe fn dlaneg_(
    n: *const lapack_int,
    d: *const f64,
    lld: *const f64,
    sigma: *const f64,
    pivmin: *const f64,
    r: *const lapack_int,
) -> lapack_int {
    dyload_lib().dlaneg_.unwrap()(n, d, lld, sigma, pivmin, r)
}

pub unsafe fn sladiv2_(
    a: *const f32,
    b: *const f32,
    c: *const f32,
    d: *const f32,
    r: *const f32,
    t: *const f32,
) -> f32 {
    dyload_lib().sladiv2_.unwrap()(a, b, c, d, r, t)
}

pub unsafe fn clange_(
    norm: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().clange_.unwrap()(norm, m, n, a, lda, work)
}

pub unsafe fn cla_gerpvgrw_(
    n: *const lapack_int,
    ncols: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
) -> f32 {
    dyload_lib().cla_gerpvgrw_.unwrap()(n, ncols, a, lda, af, ldaf)
}

pub unsafe fn clanhe_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().clanhe_.unwrap()(norm, uplo, n, a, lda, work)
}

pub unsafe fn clansy_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().clansy_.unwrap()(norm, uplo, n, a, lda, work)
}

pub unsafe fn clanhf_(
    norm: *const c_char,
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    work: *mut f32,
) -> f32 {
    dyload_lib().clanhf_.unwrap()(norm, transr, uplo, n, a, work)
}

pub unsafe fn clantp_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    work: *mut f32,
) -> f32 {
    dyload_lib().clantp_.unwrap()(norm, uplo, diag, n, ap, work)
}

pub unsafe fn slange_(
    norm: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().slange_.unwrap()(norm, m, n, a, lda, work)
}

pub unsafe fn sla_gerpvgrw_(
    n: *const lapack_int,
    ncols: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    af: *const f32,
    ldaf: *const lapack_int,
) -> f32 {
    dyload_lib().sla_gerpvgrw_.unwrap()(n, ncols, a, lda, af, ldaf)
}

pub unsafe fn slansf_(
    norm: *const c_char,
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    work: *mut f32,
) -> f32 {
    dyload_lib().slansf_.unwrap()(norm, transr, uplo, n, a, work)
}

pub unsafe fn slansy_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().slansy_.unwrap()(norm, uplo, n, a, lda, work)
}

pub unsafe fn slantp_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    ap: *const f32,
    work: *mut f32,
) -> f32 {
    dyload_lib().slantp_.unwrap()(norm, uplo, diag, n, ap, work)
}

pub unsafe fn dlange_(
    norm: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().dlange_.unwrap()(norm, m, n, a, lda, work)
}

pub unsafe fn dladiv2_(
    a: *const f64,
    b: *const f64,
    c: *const f64,
    d: *const f64,
    r: *const f64,
    t: *const f64,
) -> f64 {
    dyload_lib().dladiv2_.unwrap()(a, b, c, d, r, t)
}

pub unsafe fn dla_gerpvgrw_(
    n: *const lapack_int,
    ncols: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    af: *const f64,
    ldaf: *const lapack_int,
) -> f64 {
    dyload_lib().dla_gerpvgrw_.unwrap()(n, ncols, a, lda, af, ldaf)
}

pub unsafe fn dlansf_(
    norm: *const c_char,
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    work: *mut f64,
) -> f64 {
    dyload_lib().dlansf_.unwrap()(norm, transr, uplo, n, a, work)
}

pub unsafe fn dlansy_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().dlansy_.unwrap()(norm, uplo, n, a, lda, work)
}

pub unsafe fn dlantp_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    ap: *const f64,
    work: *mut f64,
) -> f64 {
    dyload_lib().dlantp_.unwrap()(norm, uplo, diag, n, ap, work)
}

pub unsafe fn zlange_(
    norm: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlange_.unwrap()(norm, m, n, a, lda, work)
}

pub unsafe fn zlanhe_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlanhe_.unwrap()(norm, uplo, n, a, lda, work)
}

pub unsafe fn zla_gerpvgrw_(
    n: *const lapack_int,
    ncols: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
) -> f64 {
    dyload_lib().zla_gerpvgrw_.unwrap()(n, ncols, a, lda, af, ldaf)
}

pub unsafe fn zlansy_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlansy_.unwrap()(norm, uplo, n, a, lda, work)
}

pub unsafe fn zlanhf_(
    norm: *const c_char,
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlanhf_.unwrap()(norm, transr, uplo, n, a, work)
}

pub unsafe fn zlantp_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlantp_.unwrap()(norm, uplo, diag, n, ap, work)
}

pub unsafe fn clargv_(
    n: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    incx: *const lapack_int,
    y: *mut __LAPACK_float_complex,
    incy: *const lapack_int,
    c: *mut f32,
    incc: *const lapack_int,
) {
    dyload_lib().clargv_.unwrap()(n, x, incx, y, incy, c, incc)
}

pub unsafe fn claset_(
    uplo: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    alpha: *const __LAPACK_float_complex,
    beta: *const __LAPACK_float_complex,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
) {
    dyload_lib().claset_.unwrap()(uplo, m, n, alpha, beta, a, lda)
}

pub unsafe fn crot_(
    n: *const lapack_int,
    cx: *mut __LAPACK_float_complex,
    incx: *const lapack_int,
    cy: *mut __LAPACK_float_complex,
    incy: *const lapack_int,
    c: *const f32,
    s: *const __LAPACK_float_complex,
) {
    dyload_lib().crot_.unwrap()(n, cx, incx, cy, incy, c, s)
}

pub unsafe fn claswp_(
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    k1: *const lapack_int,
    k2: *const lapack_int,
    ipiv: *const lapack_int,
    incx: *const lapack_int,
) {
    dyload_lib().claswp_.unwrap()(n, a, lda, k1, k2, ipiv, incx)
}

pub unsafe fn clacpy_(
    uplo: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
) {
    dyload_lib().clacpy_.unwrap()(uplo, m, n, a, lda, b, ldb)
}

pub unsafe fn cgeqr2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cgeqr2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn cgelq2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cgelq2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn cgelqt3_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgelqt3_.unwrap()(m, n, a, lda, t, ldt, info)
}

pub unsafe fn slasdt_(
    n: *const lapack_int,
    lvl: *mut lapack_int,
    nd: *mut lapack_int,
    inode: *mut lapack_int,
    ndiml: *mut lapack_int,
    ndimr: *mut lapack_int,
    msub: *const lapack_int,
) {
    dyload_lib().slasdt_.unwrap()(n, lvl, nd, inode, ndiml, ndimr, msub)
}

pub unsafe fn slasd5_(
    i: *const lapack_int,
    d: *const f32,
    z: *const f32,
    delta: *mut f32,
    rho: *const f32,
    dsigma: *mut f32,
    work: *mut f32,
) {
    dyload_lib().slasd5_.unwrap()(i, d, z, delta, rho, dsigma, work)
}

pub unsafe fn slaset_(
    uplo: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f32,
    beta: *const f32,
    a: *mut f32,
    lda: *const lapack_int,
) {
    dyload_lib().slaset_.unwrap()(uplo, m, n, alpha, beta, a, lda)
}

pub unsafe fn clatrz_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
) {
    dyload_lib().clatrz_.unwrap()(m, n, l, a, lda, tau, work)
}

pub unsafe fn cgeql2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cgeql2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn cgeqrt2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgeqrt2_.unwrap()(m, n, a, lda, t, ldt, info)
}

pub unsafe fn cgeqrt3_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgeqrt3_.unwrap()(m, n, a, lda, t, ldt, info)
}

pub unsafe fn cgeqr2p_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cgeqr2p_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn cgerq2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cgerq2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn cgesc2_(
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    rhs: *mut __LAPACK_float_complex,
    ipiv: *const lapack_int,
    jpiv: *const lapack_int,
    scale: *mut f32,
) {
    dyload_lib().cgesc2_.unwrap()(n, a, lda, rhs, ipiv, jpiv, scale)
}

pub unsafe fn clacp2_(
    uplo: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
) {
    dyload_lib().clacp2_.unwrap()(uplo, m, n, a, lda, b, ldb)
}

pub unsafe fn slacpy_(
    uplo: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
) {
    dyload_lib().slacpy_.unwrap()(uplo, m, n, a, lda, b, ldb)
}

pub unsafe fn slaev2_(
    a: *const f32,
    b: *const f32,
    c: *const f32,
    rt1: *mut f32,
    rt2: *mut f32,
    cs1: *mut f32,
    sn1: *mut f32,
) {
    dyload_lib().slaev2_.unwrap()(a, b, c, rt1, rt2, cs1, sn1)
}

pub unsafe fn cgetri_(
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgetri_.unwrap()(n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn cgttrf_(
    n: *const lapack_int,
    dl: *mut __LAPACK_float_complex,
    d: *mut __LAPACK_float_complex,
    du: *mut __LAPACK_float_complex,
    du2: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgttrf_.unwrap()(n, dl, d, du, du2, ipiv, info)
}

pub unsafe fn chetf2_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetf2_rk_.unwrap()(uplo, n, a, lda, e, ipiv, info)
}

pub unsafe fn chetri_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().chetri_.unwrap()(uplo, n, a, lda, ipiv, work, info)
}

pub unsafe fn chetri_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().chetri_rook_.unwrap()(uplo, n, a, lda, ipiv, work, info)
}

pub unsafe fn chptrd_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    d: *mut f32,
    e: *mut f32,
    tau: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().chptrd_.unwrap()(uplo, n, ap, d, e, tau, info)
}

pub unsafe fn clacrt_(
    n: *const lapack_int,
    cx: *mut __LAPACK_float_complex,
    incx: *const lapack_int,
    cy: *mut __LAPACK_float_complex,
    incy: *const lapack_int,
    c: *const __LAPACK_float_complex,
    s: *const __LAPACK_float_complex,
) {
    dyload_lib().clacrt_.unwrap()(n, cx, incx, cy, incy, c, s)
}

pub unsafe fn claev2_(
    a: *const __LAPACK_float_complex,
    b: *const __LAPACK_float_complex,
    c: *const __LAPACK_float_complex,
    rt1: *mut f32,
    rt2: *mut f32,
    cs1: *mut f32,
    sn1: *mut __LAPACK_float_complex,
) {
    dyload_lib().claev2_.unwrap()(a, b, c, rt1, rt2, cs1, sn1)
}

pub unsafe fn clag2z_(
    m: *const lapack_int,
    n: *const lapack_int,
    sa: *const __LAPACK_float_complex,
    ldsa: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clag2z_.unwrap()(m, n, sa, ldsa, a, lda, info)
}

pub unsafe fn claqhp_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    s: *const f32,
    scond: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().claqhp_.unwrap()(uplo, n, ap, s, scond, amax, equed)
}

pub unsafe fn claqsp_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    s: *const f32,
    scond: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().claqsp_.unwrap()(uplo, n, ap, s, scond, amax, equed)
}

pub unsafe fn cpoequ_(
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    s: *mut f32,
    scond: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cpoequ_.unwrap()(n, a, lda, s, scond, amax, info)
}

pub unsafe fn cpoequb_(
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    s: *mut f32,
    scond: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cpoequb_.unwrap()(n, a, lda, s, scond, amax, info)
}

pub unsafe fn cppequ_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    s: *mut f32,
    scond: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cppequ_.unwrap()(uplo, n, ap, s, scond, amax, info)
}

pub unsafe fn cpptrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpptrs_.unwrap()(uplo, n, nrhs, ap, b, ldb, info)
}

pub unsafe fn cppsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cppsv_.unwrap()(uplo, n, nrhs, ap, b, ldb, info)
}

pub unsafe fn cptcon_(
    n: *const lapack_int,
    d: *const f32,
    e: *const __LAPACK_float_complex,
    anorm: *const f32,
    rcond: *mut f32,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cptcon_.unwrap()(n, d, e, anorm, rcond, rwork, info)
}

pub unsafe fn cptts2_(
    iuplo: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f32,
    e: *const __LAPACK_float_complex,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
) {
    dyload_lib().cptts2_.unwrap()(iuplo, n, nrhs, d, e, b, ldb)
}

pub unsafe fn cptsv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *mut f32,
    e: *mut __LAPACK_float_complex,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cptsv_.unwrap()(n, nrhs, d, e, b, ldb, info)
}

pub unsafe fn csyr_(
    uplo: *const c_char,
    n: *const lapack_int,
    alpha: *const __LAPACK_float_complex,
    x: *const __LAPACK_float_complex,
    incx: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
) {
    dyload_lib().csyr_.unwrap()(uplo, n, alpha, x, incx, a, lda)
}

pub unsafe fn csytf2_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytf2_rk_.unwrap()(uplo, n, a, lda, e, ipiv, info)
}

pub unsafe fn csytri_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().csytri_.unwrap()(uplo, n, a, lda, ipiv, work, info)
}

pub unsafe fn csytri_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().csytri_rook_.unwrap()(uplo, n, a, lda, ipiv, work, info)
}

pub unsafe fn ctfttr_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    arf: *const __LAPACK_float_complex,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctfttr_.unwrap()(transr, uplo, n, arf, a, lda, info)
}

pub unsafe fn ctrttf_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    arf: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ctrttf_.unwrap()(transr, uplo, n, a, lda, arf, info)
}

pub unsafe fn dlacpy_(
    uplo: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
) {
    dyload_lib().dlacpy_.unwrap()(uplo, m, n, a, lda, b, ldb)
}

pub unsafe fn dlaset_(
    uplo: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f64,
    beta: *const f64,
    a: *mut f64,
    lda: *const lapack_int,
) {
    dyload_lib().dlaset_.unwrap()(uplo, m, n, alpha, beta, a, lda)
}

pub unsafe fn dlasd5_(
    i: *const lapack_int,
    d: *const f64,
    z: *const f64,
    delta: *mut f64,
    rho: *const f64,
    dsigma: *mut f64,
    work: *mut f64,
) {
    dyload_lib().dlasd5_.unwrap()(i, d, z, delta, rho, dsigma, work)
}

pub unsafe fn dlasdt_(
    n: *const lapack_int,
    lvl: *mut lapack_int,
    nd: *mut lapack_int,
    inode: *mut lapack_int,
    ndiml: *mut lapack_int,
    ndimr: *mut lapack_int,
    msub: *const lapack_int,
) {
    dyload_lib().dlasdt_.unwrap()(n, lvl, nd, inode, ndiml, ndimr, msub)
}

pub unsafe fn dlaev2_(
    a: *const f64,
    b: *const f64,
    c: *const f64,
    rt1: *mut f64,
    rt2: *mut f64,
    cs1: *mut f64,
    sn1: *mut f64,
) {
    dyload_lib().dlaev2_.unwrap()(a, b, c, rt1, rt2, cs1, sn1)
}

pub unsafe fn dlargv_(
    n: *const lapack_int,
    x: *mut f64,
    incx: *const lapack_int,
    y: *mut f64,
    incy: *const lapack_int,
    c: *mut f64,
    incc: *const lapack_int,
) {
    dyload_lib().dlargv_.unwrap()(n, x, incx, y, incy, c, incc)
}

pub unsafe fn dlacn2_(
    n: *const lapack_int,
    v: *mut f64,
    x: *mut f64,
    isgn: *mut lapack_int,
    est: *mut f64,
    kase: *mut lapack_int,
    isave: *mut lapack_int,
) {
    dyload_lib().dlacn2_.unwrap()(n, v, x, isgn, est, kase, isave)
}

pub unsafe fn dlaswp_(
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    k1: *const lapack_int,
    k2: *const lapack_int,
    ipiv: *const lapack_int,
    incx: *const lapack_int,
) {
    dyload_lib().dlaswp_.unwrap()(n, a, lda, k1, k2, ipiv, incx)
}

pub unsafe fn dgeqr2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgeqr2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn dgelq2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgelq2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn dgelqt3_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgelqt3_.unwrap()(m, n, a, lda, t, ldt, info)
}

pub unsafe fn dlatrz_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
) {
    dyload_lib().dlatrz_.unwrap()(m, n, l, a, lda, tau, work)
}

pub unsafe fn dgeql2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgeql2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn dgeqrt2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgeqrt2_.unwrap()(m, n, a, lda, t, ldt, info)
}

pub unsafe fn dgeqrt3_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgeqrt3_.unwrap()(m, n, a, lda, t, ldt, info)
}

pub unsafe fn dgeqr2p_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgeqr2p_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn dgerq2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgerq2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn dgesc2_(
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    rhs: *mut f64,
    ipiv: *const lapack_int,
    jpiv: *const lapack_int,
    scale: *mut f64,
) {
    dyload_lib().dgesc2_.unwrap()(n, a, lda, rhs, ipiv, jpiv, scale)
}

pub unsafe fn dgetri_(
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgetri_.unwrap()(n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn dgttrf_(
    n: *const lapack_int,
    dl: *mut f64,
    d: *mut f64,
    du: *mut f64,
    du2: *mut f64,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgttrf_.unwrap()(n, dl, d, du, du2, ipiv, info)
}

pub unsafe fn dlag2s_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    sa: *mut f32,
    ldsa: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlag2s_.unwrap()(m, n, a, lda, sa, ldsa, info)
}

pub unsafe fn dlaqsp_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    s: *const f64,
    scond: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().dlaqsp_.unwrap()(uplo, n, ap, s, scond, amax, equed)
}

pub unsafe fn dlat2s_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    sa: *mut f32,
    ldsa: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlat2s_.unwrap()(uplo, n, a, lda, sa, ldsa, info)
}

pub unsafe fn dpoequ_(
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    s: *mut f64,
    scond: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dpoequ_.unwrap()(n, a, lda, s, scond, amax, info)
}

pub unsafe fn dpoequb_(
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    s: *mut f64,
    scond: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dpoequb_.unwrap()(n, a, lda, s, scond, amax, info)
}

pub unsafe fn dppequ_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f64,
    s: *mut f64,
    scond: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dppequ_.unwrap()(uplo, n, ap, s, scond, amax, info)
}

pub unsafe fn dpptrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f64,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpptrs_.unwrap()(uplo, n, nrhs, ap, b, ldb, info)
}

pub unsafe fn dppsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dppsv_.unwrap()(uplo, n, nrhs, ap, b, ldb, info)
}

pub unsafe fn dptcon_(
    n: *const lapack_int,
    d: *const f64,
    e: *const f64,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dptcon_.unwrap()(n, d, e, anorm, rcond, work, info)
}

pub unsafe fn dpttrs_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f64,
    e: *const f64,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpttrs_.unwrap()(n, nrhs, d, e, b, ldb, info)
}

pub unsafe fn dptsv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dptsv_.unwrap()(n, nrhs, d, e, b, ldb, info)
}

pub unsafe fn slaswp_(
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    k1: *const lapack_int,
    k2: *const lapack_int,
    ipiv: *const lapack_int,
    incx: *const lapack_int,
) {
    dyload_lib().slaswp_.unwrap()(n, a, lda, k1, k2, ipiv, incx)
}

pub unsafe fn slag2d_(
    m: *const lapack_int,
    n: *const lapack_int,
    sa: *const f32,
    ldsa: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slag2d_.unwrap()(m, n, sa, ldsa, a, lda, info)
}

pub unsafe fn dsptrd_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    d: *mut f64,
    e: *mut f64,
    tau: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsptrd_.unwrap()(uplo, n, ap, d, e, tau, info)
}

pub unsafe fn dsytf2_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    e: *mut f64,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytf2_rk_.unwrap()(uplo, n, a, lda, e, ipiv, info)
}

pub unsafe fn dsytri_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsytri_.unwrap()(uplo, n, a, lda, ipiv, work, info)
}

pub unsafe fn dsytri_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsytri_rook_.unwrap()(uplo, n, a, lda, ipiv, work, info)
}

pub unsafe fn dtfttr_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    arf: *const f64,
    a: *mut f64,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtfttr_.unwrap()(transr, uplo, n, arf, a, lda, info)
}

pub unsafe fn dtrttf_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    arf: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtrttf_.unwrap()(transr, uplo, n, a, lda, arf, info)
}

pub unsafe fn slargv_(
    n: *const lapack_int,
    x: *mut f32,
    incx: *const lapack_int,
    y: *mut f32,
    incy: *const lapack_int,
    c: *mut f32,
    incc: *const lapack_int,
) {
    dyload_lib().slargv_.unwrap()(n, x, incx, y, incy, c, incc)
}

pub unsafe fn slacn2_(
    n: *const lapack_int,
    v: *mut f32,
    x: *mut f32,
    isgn: *mut lapack_int,
    est: *mut f32,
    kase: *mut lapack_int,
    isave: *mut lapack_int,
) {
    dyload_lib().slacn2_.unwrap()(n, v, x, isgn, est, kase, isave)
}

pub unsafe fn sgeqr2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgeqr2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn sgelq2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgelq2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn sgelqt3_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgelqt3_.unwrap()(m, n, a, lda, t, ldt, info)
}

pub unsafe fn sgeqrt2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgeqrt2_.unwrap()(m, n, a, lda, t, ldt, info)
}

pub unsafe fn sgeqrt3_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgeqrt3_.unwrap()(m, n, a, lda, t, ldt, info)
}

pub unsafe fn slatrz_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
) {
    dyload_lib().slatrz_.unwrap()(m, n, l, a, lda, tau, work)
}

pub unsafe fn sgeql2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgeql2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn sgeqr2p_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgeqr2p_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn sgerq2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgerq2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn sgesc2_(
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    rhs: *mut f32,
    ipiv: *const lapack_int,
    jpiv: *const lapack_int,
    scale: *mut f32,
) {
    dyload_lib().sgesc2_.unwrap()(n, a, lda, rhs, ipiv, jpiv, scale)
}

pub unsafe fn sgetri_(
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgetri_.unwrap()(n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn sgttrf_(
    n: *const lapack_int,
    dl: *mut f32,
    d: *mut f32,
    du: *mut f32,
    du2: *mut f32,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgttrf_.unwrap()(n, dl, d, du, du2, ipiv, info)
}

pub unsafe fn slaqsp_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    s: *const f32,
    scond: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().slaqsp_.unwrap()(uplo, n, ap, s, scond, amax, equed)
}

pub unsafe fn spoequ_(
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    s: *mut f32,
    scond: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().spoequ_.unwrap()(n, a, lda, s, scond, amax, info)
}

pub unsafe fn spoequb_(
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    s: *mut f32,
    scond: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().spoequb_.unwrap()(n, a, lda, s, scond, amax, info)
}

pub unsafe fn sppequ_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f32,
    s: *mut f32,
    scond: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sppequ_.unwrap()(uplo, n, ap, s, scond, amax, info)
}

pub unsafe fn spptrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f32,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spptrs_.unwrap()(uplo, n, nrhs, ap, b, ldb, info)
}

pub unsafe fn sppsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sppsv_.unwrap()(uplo, n, nrhs, ap, b, ldb, info)
}

pub unsafe fn sptcon_(
    n: *const lapack_int,
    d: *const f32,
    e: *const f32,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sptcon_.unwrap()(n, d, e, anorm, rcond, work, info)
}

pub unsafe fn spttrs_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f32,
    e: *const f32,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spttrs_.unwrap()(n, nrhs, d, e, b, ldb, info)
}

pub unsafe fn sptsv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sptsv_.unwrap()(n, nrhs, d, e, b, ldb, info)
}

pub unsafe fn ssptrd_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    d: *mut f32,
    e: *mut f32,
    tau: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssptrd_.unwrap()(uplo, n, ap, d, e, tau, info)
}

pub unsafe fn ssytf2_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    e: *mut f32,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytf2_rk_.unwrap()(uplo, n, a, lda, e, ipiv, info)
}

pub unsafe fn ssytri_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssytri_.unwrap()(uplo, n, a, lda, ipiv, work, info)
}

pub unsafe fn ssytri_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssytri_rook_.unwrap()(uplo, n, a, lda, ipiv, work, info)
}

pub unsafe fn stfttr_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    arf: *const f32,
    a: *mut f32,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stfttr_.unwrap()(transr, uplo, n, arf, a, lda, info)
}

pub unsafe fn strttf_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    arf: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().strttf_.unwrap()(transr, uplo, n, a, lda, arf, info)
}

pub unsafe fn zlaswp_(
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    k1: *const lapack_int,
    k2: *const lapack_int,
    ipiv: *const lapack_int,
    incx: *const lapack_int,
) {
    dyload_lib().zlaswp_.unwrap()(n, a, lda, k1, k2, ipiv, incx)
}

pub unsafe fn zlacpy_(
    uplo: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
) {
    dyload_lib().zlacpy_.unwrap()(uplo, m, n, a, lda, b, ldb)
}

pub unsafe fn zlag2c_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    sa: *mut __LAPACK_float_complex,
    ldsa: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlag2c_.unwrap()(m, n, a, lda, sa, ldsa, info)
}

pub unsafe fn zlat2c_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    sa: *mut __LAPACK_float_complex,
    ldsa: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlat2c_.unwrap()(uplo, n, a, lda, sa, ldsa, info)
}

pub unsafe fn zlargv_(
    n: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    incx: *const lapack_int,
    y: *mut __LAPACK_double_complex,
    incy: *const lapack_int,
    c: *mut f64,
    incc: *const lapack_int,
) {
    dyload_lib().zlargv_.unwrap()(n, x, incx, y, incy, c, incc)
}

pub unsafe fn zlaset_(
    uplo: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    alpha: *const __LAPACK_double_complex,
    beta: *const __LAPACK_double_complex,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
) {
    dyload_lib().zlaset_.unwrap()(uplo, m, n, alpha, beta, a, lda)
}

pub unsafe fn zrot_(
    n: *const lapack_int,
    cx: *mut __LAPACK_double_complex,
    incx: *const lapack_int,
    cy: *mut __LAPACK_double_complex,
    incy: *const lapack_int,
    c: *const f64,
    s: *const __LAPACK_double_complex,
) {
    dyload_lib().zrot_.unwrap()(n, cx, incx, cy, incy, c, s)
}

pub unsafe fn zgeqr2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zgeqr2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn zgelq2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zgelq2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn zgelqt3_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgelqt3_.unwrap()(m, n, a, lda, t, ldt, info)
}

pub unsafe fn zlatrz_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlatrz_.unwrap()(m, n, l, a, lda, tau, work)
}

pub unsafe fn zgeql2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zgeql2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn zgeqrt2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgeqrt2_.unwrap()(m, n, a, lda, t, ldt, info)
}

pub unsafe fn zgeqrt3_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgeqrt3_.unwrap()(m, n, a, lda, t, ldt, info)
}

pub unsafe fn zgeqr2p_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zgeqr2p_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn zgerq2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zgerq2_.unwrap()(m, n, a, lda, tau, work, info)
}

pub unsafe fn zgesc2_(
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    rhs: *mut __LAPACK_double_complex,
    ipiv: *const lapack_int,
    jpiv: *const lapack_int,
    scale: *mut f64,
) {
    dyload_lib().zgesc2_.unwrap()(n, a, lda, rhs, ipiv, jpiv, scale)
}

pub unsafe fn zlacp2_(
    uplo: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
) {
    dyload_lib().zlacp2_.unwrap()(uplo, m, n, a, lda, b, ldb)
}

pub unsafe fn zgetri_(
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgetri_.unwrap()(n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn zgttrf_(
    n: *const lapack_int,
    dl: *mut __LAPACK_double_complex,
    d: *mut __LAPACK_double_complex,
    du: *mut __LAPACK_double_complex,
    du2: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgttrf_.unwrap()(n, dl, d, du, du2, ipiv, info)
}

pub unsafe fn zhetf2_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetf2_rk_.unwrap()(uplo, n, a, lda, e, ipiv, info)
}

pub unsafe fn zhetri_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zhetri_.unwrap()(uplo, n, a, lda, ipiv, work, info)
}

pub unsafe fn zhetri_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zhetri_rook_.unwrap()(uplo, n, a, lda, ipiv, work, info)
}

pub unsafe fn zhptrd_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    d: *mut f64,
    e: *mut f64,
    tau: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zhptrd_.unwrap()(uplo, n, ap, d, e, tau, info)
}

pub unsafe fn zlacrt_(
    n: *const lapack_int,
    cx: *mut __LAPACK_double_complex,
    incx: *const lapack_int,
    cy: *mut __LAPACK_double_complex,
    incy: *const lapack_int,
    c: *const __LAPACK_double_complex,
    s: *const __LAPACK_double_complex,
) {
    dyload_lib().zlacrt_.unwrap()(n, cx, incx, cy, incy, c, s)
}

pub unsafe fn zlaev2_(
    a: *const __LAPACK_double_complex,
    b: *const __LAPACK_double_complex,
    c: *const __LAPACK_double_complex,
    rt1: *mut f64,
    rt2: *mut f64,
    cs1: *mut f64,
    sn1: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlaev2_.unwrap()(a, b, c, rt1, rt2, cs1, sn1)
}

pub unsafe fn zlaqhp_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    s: *const f64,
    scond: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().zlaqhp_.unwrap()(uplo, n, ap, s, scond, amax, equed)
}

pub unsafe fn zlaqsp_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    s: *const f64,
    scond: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().zlaqsp_.unwrap()(uplo, n, ap, s, scond, amax, equed)
}

pub unsafe fn zpoequ_(
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    s: *mut f64,
    scond: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zpoequ_.unwrap()(n, a, lda, s, scond, amax, info)
}

pub unsafe fn zpoequb_(
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    s: *mut f64,
    scond: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zpoequb_.unwrap()(n, a, lda, s, scond, amax, info)
}

pub unsafe fn zppequ_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    s: *mut f64,
    scond: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zppequ_.unwrap()(uplo, n, ap, s, scond, amax, info)
}

pub unsafe fn zpptrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpptrs_.unwrap()(uplo, n, nrhs, ap, b, ldb, info)
}

pub unsafe fn zppsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zppsv_.unwrap()(uplo, n, nrhs, ap, b, ldb, info)
}

pub unsafe fn zptcon_(
    n: *const lapack_int,
    d: *const f64,
    e: *const __LAPACK_double_complex,
    anorm: *const f64,
    rcond: *mut f64,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zptcon_.unwrap()(n, d, e, anorm, rcond, rwork, info)
}

pub unsafe fn zptts2_(
    iuplo: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f64,
    e: *const __LAPACK_double_complex,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
) {
    dyload_lib().zptts2_.unwrap()(iuplo, n, nrhs, d, e, b, ldb)
}

pub unsafe fn zptsv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *mut f64,
    e: *mut __LAPACK_double_complex,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zptsv_.unwrap()(n, nrhs, d, e, b, ldb, info)
}

pub unsafe fn zsyr_(
    uplo: *const c_char,
    n: *const lapack_int,
    alpha: *const __LAPACK_double_complex,
    x: *const __LAPACK_double_complex,
    incx: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
) {
    dyload_lib().zsyr_.unwrap()(uplo, n, alpha, x, incx, a, lda)
}

pub unsafe fn zsytf2_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytf2_rk_.unwrap()(uplo, n, a, lda, e, ipiv, info)
}

pub unsafe fn zsytri_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zsytri_.unwrap()(uplo, n, a, lda, ipiv, work, info)
}

pub unsafe fn zsytri_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zsytri_rook_.unwrap()(uplo, n, a, lda, ipiv, work, info)
}

pub unsafe fn ztfttr_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    arf: *const __LAPACK_double_complex,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztfttr_.unwrap()(transr, uplo, n, arf, a, lda, info)
}

pub unsafe fn ztrttf_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    arf: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ztrttf_.unwrap()(transr, uplo, n, a, lda, arf, info)
}

pub unsafe fn iparmq_(
    ispec: *const lapack_int,
    name: *const c_char,
    opts: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    lwork: *const lapack_int,
) -> lapack_int {
    dyload_lib().iparmq_.unwrap()(ispec, name, opts, n, ilo, ihi, lwork)
}

pub unsafe fn iparam2stage_(
    ispec: *const lapack_int,
    name: *const c_char,
    opts: *const c_char,
    ni: *const lapack_int,
    nbi: *const lapack_int,
    ibi: *const lapack_int,
    nxi: *const lapack_int,
) -> lapack_int {
    dyload_lib().iparam2stage_.unwrap()(ispec, name, opts, ni, nbi, ibi, nxi)
}

pub unsafe fn ilaenv_(
    ispec: *const lapack_int,
    name: *const c_char,
    opts: *const c_char,
    n1: *const lapack_int,
    n2: *const lapack_int,
    n3: *const lapack_int,
    n4: *const lapack_int,
) -> lapack_int {
    dyload_lib().ilaenv_.unwrap()(ispec, name, opts, n1, n2, n3, n4)
}

pub unsafe fn ilaenv2stage_(
    ispec: *const lapack_int,
    name: *const c_char,
    opts: *const c_char,
    n1: *const lapack_int,
    n2: *const lapack_int,
    n3: *const lapack_int,
    n4: *const lapack_int,
) -> lapack_int {
    dyload_lib().ilaenv2stage_.unwrap()(ispec, name, opts, n1, n2, n3, n4)
}

pub unsafe fn clangb_(
    norm: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().clangb_.unwrap()(norm, n, kl, ku, ab, ldab, work)
}

pub unsafe fn clanhb_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().clanhb_.unwrap()(norm, uplo, n, k, ab, ldab, work)
}

pub unsafe fn cla_porpvgrw_(
    uplo: *const c_char,
    ncols: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().cla_porpvgrw_.unwrap()(uplo, ncols, a, lda, af, ldaf, work)
}

pub unsafe fn clansb_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().clansb_.unwrap()(norm, uplo, n, k, ab, ldab, work)
}

pub unsafe fn slangb_(
    norm: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().slangb_.unwrap()(norm, n, kl, ku, ab, ldab, work)
}

pub unsafe fn sla_porpvgrw_(
    uplo: *const c_char,
    ncols: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    af: *const f32,
    ldaf: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().sla_porpvgrw_.unwrap()(uplo, ncols, a, lda, af, ldaf, work)
}

pub unsafe fn slansb_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().slansb_.unwrap()(norm, uplo, n, k, ab, ldab, work)
}

pub unsafe fn dlangb_(
    norm: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().dlangb_.unwrap()(norm, n, kl, ku, ab, ldab, work)
}

pub unsafe fn dla_porpvgrw_(
    uplo: *const c_char,
    ncols: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    af: *const f64,
    ldaf: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().dla_porpvgrw_.unwrap()(uplo, ncols, a, lda, af, ldaf, work)
}

pub unsafe fn dlansb_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().dlansb_.unwrap()(norm, uplo, n, k, ab, ldab, work)
}

pub unsafe fn zlangb_(
    norm: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlangb_.unwrap()(norm, n, kl, ku, ab, ldab, work)
}

pub unsafe fn zlanhb_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlanhb_.unwrap()(norm, uplo, n, k, ab, ldab, work)
}

pub unsafe fn zla_porpvgrw_(
    uplo: *const c_char,
    ncols: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().zla_porpvgrw_.unwrap()(uplo, ncols, a, lda, af, ldaf, work)
}

pub unsafe fn zlansb_(
    norm: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlansb_.unwrap()(norm, uplo, n, k, ab, ldab, work)
}

pub unsafe fn slamc2_(
    beta: *mut lapack_int,
    t: *mut lapack_int,
    rnd: *mut lapack_int,
    eps: *mut f32,
    emin: *mut lapack_int,
    rmin: *mut f32,
    emax: *mut lapack_int,
    rmax: *mut f32,
) {
    dyload_lib().slamc2_.unwrap()(beta, t, rnd, eps, emin, rmin, emax, rmax)
}

pub unsafe fn clartv_(
    n: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    incx: *const lapack_int,
    y: *mut __LAPACK_float_complex,
    incy: *const lapack_int,
    c: *const f32,
    s: *const __LAPACK_float_complex,
    incc: *const lapack_int,
) {
    dyload_lib().clartv_.unwrap()(n, x, incx, y, incy, c, s, incc)
}

pub unsafe fn cgbtf2_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgbtf2_.unwrap()(m, n, kl, ku, ab, ldab, ipiv, info)
}

pub unsafe fn cgbtrf_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgbtrf_.unwrap()(m, n, kl, ku, ab, ldab, ipiv, info)
}

pub unsafe fn cgebal_(
    job: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    scale: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgebal_.unwrap()(job, n, a, lda, ilo, ihi, scale, info)
}

pub unsafe fn cgehd2_(
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cgehd2_.unwrap()(n, ilo, ihi, a, lda, tau, work, info)
}

pub unsafe fn cung2r_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cung2r_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn cgeqrf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgeqrf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn cgelqf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgelqf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn slaed6_(
    kniter: *const lapack_int,
    orgati: *const lapack_int,
    rho: *const f32,
    d: *const f32,
    z: *const f32,
    finit: *const f32,
    tau: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slaed6_.unwrap()(kniter, orgati, rho, d, z, finit, tau, info)
}

pub unsafe fn cungl2_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cungl2_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn ctzrzf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctzrzf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn cgeqlf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgeqlf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn cgeqrfp_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgeqrfp_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn cgerqf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgerqf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn cgesv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgesv_.unwrap()(n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn ssteqr_(
    compz: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssteqr_.unwrap()(compz, n, d, e, z, ldz, work, info)
}

pub unsafe fn cgtsv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *mut __LAPACK_float_complex,
    d: *mut __LAPACK_float_complex,
    du: *mut __LAPACK_float_complex,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgtsv_.unwrap()(n, nrhs, dl, d, du, b, ldb, info)
}

pub unsafe fn clarfx_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    v: *const __LAPACK_float_complex,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
) {
    dyload_lib().clarfx_.unwrap()(side, m, n, v, tau, c, ldc, work)
}

pub unsafe fn clarfy_(
    uplo: *const c_char,
    n: *const lapack_int,
    v: *const __LAPACK_float_complex,
    incv: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
) {
    dyload_lib().clarfy_.unwrap()(uplo, n, v, incv, tau, c, ldc, work)
}

pub unsafe fn clar2v_(
    n: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    y: *mut __LAPACK_float_complex,
    z: *mut __LAPACK_float_complex,
    incx: *const lapack_int,
    c: *const f32,
    s: *const __LAPACK_float_complex,
    incc: *const lapack_int,
) {
    dyload_lib().clar2v_.unwrap()(n, x, y, z, incx, c, s, incc)
}

pub unsafe fn csteqr_(
    compz: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().csteqr_.unwrap()(compz, n, d, e, z, ldz, work, info)
}

pub unsafe fn slaed4_(
    n: *const lapack_int,
    i: *const lapack_int,
    d: *const f32,
    z: *const f32,
    delta: *mut f32,
    rho: *const f32,
    dlam: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slaed4_.unwrap()(n, i, d, z, delta, rho, dlam, info)
}

pub unsafe fn chetd2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    tau: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().chetd2_.unwrap()(uplo, n, a, lda, d, e, tau, info)
}

pub unsafe fn cung2l_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cung2l_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn cungtr_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cungtr_.unwrap()(uplo, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn chegs2_(
    itype: *const lapack_int,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chegs2_.unwrap()(itype, uplo, n, a, lda, b, ldb, info)
}

pub unsafe fn chegst_(
    itype: *const lapack_int,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chegst_.unwrap()(itype, uplo, n, a, lda, b, ldb, info)
}

pub unsafe fn chetrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrf_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn csyconv_(
    uplo: *const c_char,
    way: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    e: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().csyconv_.unwrap()(uplo, way, n, a, lda, ipiv, e, info)
}

pub unsafe fn chetrf_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrf_aa_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn chetrf_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrf_rook_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn claqhe_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    s: *const f32,
    scond: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().claqhe_.unwrap()(uplo, n, a, lda, s, scond, amax, equed)
}

pub unsafe fn chetri2x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    nb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetri2x_.unwrap()(uplo, n, a, lda, ipiv, work, nb, info)
}

pub unsafe fn chetri2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetri2_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn chptrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chptrs_.unwrap()(uplo, n, nrhs, ap, ipiv, b, ldb, info)
}

pub unsafe fn chpcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().chpcon_.unwrap()(uplo, n, ap, ipiv, anorm, rcond, work, info)
}

pub unsafe fn cupgtr_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    tau: *const __LAPACK_float_complex,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cupgtr_.unwrap()(uplo, n, ap, tau, q, ldq, work, info)
}

pub unsafe fn chpsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chpsv_.unwrap()(uplo, n, nrhs, ap, ipiv, b, ldb, info)
}

pub unsafe fn cpotrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpotrs_.unwrap()(uplo, n, nrhs, a, lda, b, ldb, info)
}

pub unsafe fn claesy_(
    a: *const __LAPACK_float_complex,
    b: *const __LAPACK_float_complex,
    c: *const __LAPACK_float_complex,
    rt1: *mut __LAPACK_float_complex,
    rt2: *mut __LAPACK_float_complex,
    evscal: *mut __LAPACK_float_complex,
    cs1: *mut __LAPACK_float_complex,
    sn1: *mut __LAPACK_float_complex,
) {
    dyload_lib().claesy_.unwrap()(a, b, c, rt1, rt2, evscal, cs1, sn1)
}

pub unsafe fn claqsy_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    s: *const f32,
    scond: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().claqsy_.unwrap()(uplo, n, a, lda, s, scond, amax, equed)
}

pub unsafe fn cpftrs_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpftrs_.unwrap()(transr, uplo, n, nrhs, a, b, ldb, info)
}

pub unsafe fn cposv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cposv_.unwrap()(uplo, n, nrhs, a, lda, b, ldb, info)
}

pub unsafe fn cppcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cppcon_.unwrap()(uplo, n, ap, anorm, rcond, work, rwork, info)
}

pub unsafe fn cpteqr_(
    compz: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cpteqr_.unwrap()(compz, n, d, e, z, ldz, work, info)
}

pub unsafe fn cpttrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f32,
    e: *const __LAPACK_float_complex,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpttrs_.unwrap()(uplo, n, nrhs, d, e, b, ldb, info)
}

pub unsafe fn csptrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csptrs_.unwrap()(uplo, n, nrhs, ap, ipiv, b, ldb, info)
}

pub unsafe fn cspcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cspcon_.unwrap()(uplo, n, ap, ipiv, anorm, rcond, work, info)
}

pub unsafe fn cspsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cspsv_.unwrap()(uplo, n, nrhs, ap, ipiv, b, ldb, info)
}

pub unsafe fn csyconvf_(
    uplo: *const c_char,
    way: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csyconvf_.unwrap()(uplo, way, n, a, lda, e, ipiv, info)
}

pub unsafe fn csyconvf_rook_(
    uplo: *const c_char,
    way: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_float_complex,
    ipiv: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csyconvf_rook_.unwrap()(uplo, way, n, a, lda, e, ipiv, info)
}

pub unsafe fn csytrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytrf_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn csytrf_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytrf_aa_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn csytrf_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytrf_rook_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn csytri2x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    nb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytri2x_.unwrap()(uplo, n, a, lda, ipiv, work, nb, info)
}

pub unsafe fn csytri2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytri2_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn cungr2_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cungr2_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn dlamc2_(
    beta: *mut lapack_int,
    t: *mut lapack_int,
    rnd: *mut lapack_int,
    eps: *mut f64,
    emin: *mut lapack_int,
    rmin: *mut f64,
    emax: *mut lapack_int,
    rmax: *mut f64,
) {
    dyload_lib().dlamc2_.unwrap()(beta, t, rnd, eps, emin, rmin, emax, rmax)
}

pub unsafe fn dlaed6_(
    kniter: *const lapack_int,
    orgati: *const lapack_int,
    rho: *const f64,
    d: *const f64,
    z: *const f64,
    finit: *const f64,
    tau: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlaed6_.unwrap()(kniter, orgati, rho, d, z, finit, tau, info)
}

pub unsafe fn dsteqr_(
    compz: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsteqr_.unwrap()(compz, n, d, e, z, ldz, work, info)
}

pub unsafe fn dlartv_(
    n: *const lapack_int,
    x: *mut f64,
    incx: *const lapack_int,
    y: *mut f64,
    incy: *const lapack_int,
    c: *const f64,
    s: *const f64,
    incc: *const lapack_int,
) {
    dyload_lib().dlartv_.unwrap()(n, x, incx, y, incy, c, s, incc)
}

pub unsafe fn dgbtf2_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgbtf2_.unwrap()(m, n, kl, ku, ab, ldab, ipiv, info)
}

pub unsafe fn dgbtrf_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgbtrf_.unwrap()(m, n, kl, ku, ab, ldab, ipiv, info)
}

pub unsafe fn dgebal_(
    job: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    scale: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgebal_.unwrap()(job, n, a, lda, ilo, ihi, scale, info)
}

pub unsafe fn dgehd2_(
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgehd2_.unwrap()(n, ilo, ihi, a, lda, tau, work, info)
}

pub unsafe fn dlarfx_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    v: *const f64,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
) {
    dyload_lib().dlarfx_.unwrap()(side, m, n, v, tau, c, ldc, work)
}

pub unsafe fn dlaqr1_(
    n: *const lapack_int,
    h: *const f64,
    ldh: *const lapack_int,
    sr1: *const f64,
    si1: *const f64,
    sr2: *const f64,
    si2: *const f64,
    v: *mut f64,
) {
    dyload_lib().dlaqr1_.unwrap()(n, h, ldh, sr1, si1, sr2, si2, v)
}

pub unsafe fn dorg2r_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dorg2r_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn dgeqrf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgeqrf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn dgelqf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgelqf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn dorgl2_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dorgl2_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn dgeqpf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgeqpf_.unwrap()(m, n, a, lda, jpvt, tau, work, info)
}

pub unsafe fn dtzrzf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtzrzf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn dgeqlf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgeqlf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn dgeqrfp_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgeqrfp_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn dgerqf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgerqf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn dgesv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgesv_.unwrap()(n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn dorgr2_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dorgr2_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn dgtsv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *mut f64,
    d: *mut f64,
    du: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgtsv_.unwrap()(n, nrhs, dl, d, du, b, ldb, info)
}

pub unsafe fn dpotrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpotrs_.unwrap()(uplo, n, nrhs, a, lda, b, ldb, info)
}

pub unsafe fn dlaed4_(
    n: *const lapack_int,
    i: *const lapack_int,
    d: *const f64,
    z: *const f64,
    delta: *mut f64,
    rho: *const f64,
    dlam: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlaed4_.unwrap()(n, i, d, z, delta, rho, dlam, info)
}

pub unsafe fn dlaqsy_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    s: *const f64,
    scond: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().dlaqsy_.unwrap()(uplo, n, a, lda, s, scond, amax, equed)
}

pub unsafe fn dlar2v_(
    n: *const lapack_int,
    x: *mut f64,
    y: *mut f64,
    z: *mut f64,
    incx: *const lapack_int,
    c: *const f64,
    s: *const f64,
    incc: *const lapack_int,
) {
    dyload_lib().dlar2v_.unwrap()(n, x, y, z, incx, c, s, incc)
}

pub unsafe fn dlarfy_(
    uplo: *const c_char,
    n: *const lapack_int,
    v: *const f64,
    incv: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
) {
    dyload_lib().dlarfy_.unwrap()(uplo, n, v, incv, tau, c, ldc, work)
}

pub unsafe fn dorg2l_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dorg2l_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn dopgtr_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f64,
    tau: *const f64,
    q: *mut f64,
    ldq: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dopgtr_.unwrap()(uplo, n, ap, tau, q, ldq, work, info)
}

pub unsafe fn dorgtr_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorgtr_.unwrap()(uplo, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn dpftrs_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpftrs_.unwrap()(transr, uplo, n, nrhs, a, b, ldb, info)
}

pub unsafe fn dposv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dposv_.unwrap()(uplo, n, nrhs, a, lda, b, ldb, info)
}

pub unsafe fn dppcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f64,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dppcon_.unwrap()(uplo, n, ap, anorm, rcond, work, iwork, info)
}

pub unsafe fn dpteqr_(
    compz: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dpteqr_.unwrap()(compz, n, d, e, z, ldz, work, info)
}

pub unsafe fn dsptrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f64,
    ipiv: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsptrs_.unwrap()(uplo, n, nrhs, ap, ipiv, b, ldb, info)
}

pub unsafe fn spotrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spotrs_.unwrap()(uplo, n, nrhs, a, lda, b, ldb, info)
}

pub unsafe fn dspsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut f64,
    ipiv: *mut lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dspsv_.unwrap()(uplo, n, nrhs, ap, ipiv, b, ldb, info)
}

pub unsafe fn dstev_(
    jobz: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dstev_.unwrap()(jobz, n, d, e, z, ldz, work, info)
}

pub unsafe fn dsyconv_(
    uplo: *const c_char,
    way: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    e: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsyconv_.unwrap()(uplo, way, n, a, lda, ipiv, e, info)
}

pub unsafe fn dsyconvf_(
    uplo: *const c_char,
    way: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    e: *mut f64,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsyconvf_.unwrap()(uplo, way, n, a, lda, e, ipiv, info)
}

pub unsafe fn dsyconvf_rook_(
    uplo: *const c_char,
    way: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    e: *mut f64,
    ipiv: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsyconvf_rook_.unwrap()(uplo, way, n, a, lda, e, ipiv, info)
}

pub unsafe fn dsytd2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    tau: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsytd2_.unwrap()(uplo, n, a, lda, d, e, tau, info)
}

pub unsafe fn dsygs2_(
    itype: *const lapack_int,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsygs2_.unwrap()(itype, uplo, n, a, lda, b, ldb, info)
}

pub unsafe fn dsygst_(
    itype: *const lapack_int,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsygst_.unwrap()(itype, uplo, n, a, lda, b, ldb, info)
}

pub unsafe fn dsytrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrf_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn dsytrf_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrf_aa_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn dsytrf_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrf_rook_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn dsytri2x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f64,
    nb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytri2x_.unwrap()(uplo, n, a, lda, ipiv, work, nb, info)
}

pub unsafe fn dsytri2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytri2_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn slartv_(
    n: *const lapack_int,
    x: *mut f32,
    incx: *const lapack_int,
    y: *mut f32,
    incy: *const lapack_int,
    c: *const f32,
    s: *const f32,
    incc: *const lapack_int,
) {
    dyload_lib().slartv_.unwrap()(n, x, incx, y, incy, c, s, incc)
}

pub unsafe fn sgbtf2_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgbtf2_.unwrap()(m, n, kl, ku, ab, ldab, ipiv, info)
}

pub unsafe fn sgbtrf_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgbtrf_.unwrap()(m, n, kl, ku, ab, ldab, ipiv, info)
}

pub unsafe fn sgebal_(
    job: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    scale: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgebal_.unwrap()(job, n, a, lda, ilo, ihi, scale, info)
}

pub unsafe fn sgehd2_(
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgehd2_.unwrap()(n, ilo, ihi, a, lda, tau, work, info)
}

pub unsafe fn slarfx_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    v: *const f32,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
) {
    dyload_lib().slarfx_.unwrap()(side, m, n, v, tau, c, ldc, work)
}

pub unsafe fn slaqr1_(
    n: *const lapack_int,
    h: *const f32,
    ldh: *const lapack_int,
    sr1: *const f32,
    si1: *const f32,
    sr2: *const f32,
    si2: *const f32,
    v: *mut f32,
) {
    dyload_lib().slaqr1_.unwrap()(n, h, ldh, sr1, si1, sr2, si2, v)
}

pub unsafe fn sorg2r_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sorg2r_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn sgeqrf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgeqrf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn sgelqf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgelqf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn sorgl2_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sorgl2_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn sgeqpf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgeqpf_.unwrap()(m, n, a, lda, jpvt, tau, work, info)
}

pub unsafe fn stzrzf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stzrzf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn sgeqlf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgeqlf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn sgeqrfp_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgeqrfp_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn sgerqf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgerqf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn sgesv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgesv_.unwrap()(n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn sorgr2_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sorgr2_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn sgtsv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *mut f32,
    d: *mut f32,
    du: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgtsv_.unwrap()(n, nrhs, dl, d, du, b, ldb, info)
}

pub unsafe fn slaqsy_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    s: *const f32,
    scond: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().slaqsy_.unwrap()(uplo, n, a, lda, s, scond, amax, equed)
}

pub unsafe fn slar2v_(
    n: *const lapack_int,
    x: *mut f32,
    y: *mut f32,
    z: *mut f32,
    incx: *const lapack_int,
    c: *const f32,
    s: *const f32,
    incc: *const lapack_int,
) {
    dyload_lib().slar2v_.unwrap()(n, x, y, z, incx, c, s, incc)
}

pub unsafe fn slarfy_(
    uplo: *const c_char,
    n: *const lapack_int,
    v: *const f32,
    incv: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
) {
    dyload_lib().slarfy_.unwrap()(uplo, n, v, incv, tau, c, ldc, work)
}

pub unsafe fn sorg2l_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sorg2l_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn sopgtr_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f32,
    tau: *const f32,
    q: *mut f32,
    ldq: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sopgtr_.unwrap()(uplo, n, ap, tau, q, ldq, work, info)
}

pub unsafe fn sorgtr_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorgtr_.unwrap()(uplo, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn spftrs_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spftrs_.unwrap()(transr, uplo, n, nrhs, a, b, ldb, info)
}

pub unsafe fn sposv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sposv_.unwrap()(uplo, n, nrhs, a, lda, b, ldb, info)
}

pub unsafe fn sppcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f32,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sppcon_.unwrap()(uplo, n, ap, anorm, rcond, work, iwork, info)
}

pub unsafe fn spteqr_(
    compz: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().spteqr_.unwrap()(compz, n, d, e, z, ldz, work, info)
}

pub unsafe fn ssptrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f32,
    ipiv: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssptrs_.unwrap()(uplo, n, nrhs, ap, ipiv, b, ldb, info)
}

pub unsafe fn sspsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut f32,
    ipiv: *mut lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sspsv_.unwrap()(uplo, n, nrhs, ap, ipiv, b, ldb, info)
}

pub unsafe fn sstev_(
    jobz: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sstev_.unwrap()(jobz, n, d, e, z, ldz, work, info)
}

pub unsafe fn ssyconv_(
    uplo: *const c_char,
    way: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    e: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssyconv_.unwrap()(uplo, way, n, a, lda, ipiv, e, info)
}

pub unsafe fn ssyconvf_(
    uplo: *const c_char,
    way: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    e: *mut f32,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssyconvf_.unwrap()(uplo, way, n, a, lda, e, ipiv, info)
}

pub unsafe fn ssyconvf_rook_(
    uplo: *const c_char,
    way: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    e: *mut f32,
    ipiv: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssyconvf_rook_.unwrap()(uplo, way, n, a, lda, e, ipiv, info)
}

pub unsafe fn ssytd2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    tau: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssytd2_.unwrap()(uplo, n, a, lda, d, e, tau, info)
}

pub unsafe fn ssygs2_(
    itype: *const lapack_int,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssygs2_.unwrap()(itype, uplo, n, a, lda, b, ldb, info)
}

pub unsafe fn ssygst_(
    itype: *const lapack_int,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssygst_.unwrap()(itype, uplo, n, a, lda, b, ldb, info)
}

pub unsafe fn ssytrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrf_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn ssytrf_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrf_aa_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn ssytrf_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrf_rook_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn ssytri2x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f32,
    nb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytri2x_.unwrap()(uplo, n, a, lda, ipiv, work, nb, info)
}

pub unsafe fn ssytri2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytri2_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn zpotrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpotrs_.unwrap()(uplo, n, nrhs, a, lda, b, ldb, info)
}

pub unsafe fn zlartv_(
    n: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    incx: *const lapack_int,
    y: *mut __LAPACK_double_complex,
    incy: *const lapack_int,
    c: *const f64,
    s: *const __LAPACK_double_complex,
    incc: *const lapack_int,
) {
    dyload_lib().zlartv_.unwrap()(n, x, incx, y, incy, c, s, incc)
}

pub unsafe fn zgbtf2_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgbtf2_.unwrap()(m, n, kl, ku, ab, ldab, ipiv, info)
}

pub unsafe fn zgbtrf_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgbtrf_.unwrap()(m, n, kl, ku, ab, ldab, ipiv, info)
}

pub unsafe fn zgebal_(
    job: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    scale: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgebal_.unwrap()(job, n, a, lda, ilo, ihi, scale, info)
}

pub unsafe fn zgehd2_(
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zgehd2_.unwrap()(n, ilo, ihi, a, lda, tau, work, info)
}

pub unsafe fn zung2r_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zung2r_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn zgeqrf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgeqrf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn zgelqf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgelqf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn zungl2_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zungl2_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn ztzrzf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztzrzf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn zgeqlf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgeqlf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn zgeqrfp_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgeqrfp_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn zgerqf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgerqf_.unwrap()(m, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn zgesv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgesv_.unwrap()(n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn zgtsv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *mut __LAPACK_double_complex,
    d: *mut __LAPACK_double_complex,
    du: *mut __LAPACK_double_complex,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgtsv_.unwrap()(n, nrhs, dl, d, du, b, ldb, info)
}

pub unsafe fn zlarfx_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    v: *const __LAPACK_double_complex,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlarfx_.unwrap()(side, m, n, v, tau, c, ldc, work)
}

pub unsafe fn zlarfy_(
    uplo: *const c_char,
    n: *const lapack_int,
    v: *const __LAPACK_double_complex,
    incv: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlarfy_.unwrap()(uplo, n, v, incv, tau, c, ldc, work)
}

pub unsafe fn zlar2v_(
    n: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    y: *mut __LAPACK_double_complex,
    z: *mut __LAPACK_double_complex,
    incx: *const lapack_int,
    c: *const f64,
    s: *const __LAPACK_double_complex,
    incc: *const lapack_int,
) {
    dyload_lib().zlar2v_.unwrap()(n, x, y, z, incx, c, s, incc)
}

pub unsafe fn zsteqr_(
    compz: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zsteqr_.unwrap()(compz, n, d, e, z, ldz, work, info)
}

pub unsafe fn zhetd2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    tau: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zhetd2_.unwrap()(uplo, n, a, lda, d, e, tau, info)
}

pub unsafe fn zung2l_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zung2l_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn zungtr_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zungtr_.unwrap()(uplo, n, a, lda, tau, work, lwork, info)
}

pub unsafe fn zhegs2_(
    itype: *const lapack_int,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhegs2_.unwrap()(itype, uplo, n, a, lda, b, ldb, info)
}

pub unsafe fn zhegst_(
    itype: *const lapack_int,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhegst_.unwrap()(itype, uplo, n, a, lda, b, ldb, info)
}

pub unsafe fn zhetrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrf_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn zsyconv_(
    uplo: *const c_char,
    way: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    e: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zsyconv_.unwrap()(uplo, way, n, a, lda, ipiv, e, info)
}

pub unsafe fn zhetrf_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrf_aa_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn zhetrf_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrf_rook_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn zlaqhe_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    s: *const f64,
    scond: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().zlaqhe_.unwrap()(uplo, n, a, lda, s, scond, amax, equed)
}

pub unsafe fn zhetri2x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    nb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetri2x_.unwrap()(uplo, n, a, lda, ipiv, work, nb, info)
}

pub unsafe fn zhetri2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetri2_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn zhptrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhptrs_.unwrap()(uplo, n, nrhs, ap, ipiv, b, ldb, info)
}

pub unsafe fn zhpcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zhpcon_.unwrap()(uplo, n, ap, ipiv, anorm, rcond, work, info)
}

pub unsafe fn zupgtr_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    tau: *const __LAPACK_double_complex,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zupgtr_.unwrap()(uplo, n, ap, tau, q, ldq, work, info)
}

pub unsafe fn zhpsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhpsv_.unwrap()(uplo, n, nrhs, ap, ipiv, b, ldb, info)
}

pub unsafe fn zlaesy_(
    a: *const __LAPACK_double_complex,
    b: *const __LAPACK_double_complex,
    c: *const __LAPACK_double_complex,
    rt1: *mut __LAPACK_double_complex,
    rt2: *mut __LAPACK_double_complex,
    evscal: *mut __LAPACK_double_complex,
    cs1: *mut __LAPACK_double_complex,
    sn1: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlaesy_.unwrap()(a, b, c, rt1, rt2, evscal, cs1, sn1)
}

pub unsafe fn zlaqsy_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    s: *const f64,
    scond: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().zlaqsy_.unwrap()(uplo, n, a, lda, s, scond, amax, equed)
}

pub unsafe fn zpftrs_(
    transr: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpftrs_.unwrap()(transr, uplo, n, nrhs, a, b, ldb, info)
}

pub unsafe fn zposv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zposv_.unwrap()(uplo, n, nrhs, a, lda, b, ldb, info)
}

pub unsafe fn zppcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zppcon_.unwrap()(uplo, n, ap, anorm, rcond, work, rwork, info)
}

pub unsafe fn zpteqr_(
    compz: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zpteqr_.unwrap()(compz, n, d, e, z, ldz, work, info)
}

pub unsafe fn zpttrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f64,
    e: *const __LAPACK_double_complex,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpttrs_.unwrap()(uplo, n, nrhs, d, e, b, ldb, info)
}

pub unsafe fn zsptrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsptrs_.unwrap()(uplo, n, nrhs, ap, ipiv, b, ldb, info)
}

pub unsafe fn zspcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zspcon_.unwrap()(uplo, n, ap, ipiv, anorm, rcond, work, info)
}

pub unsafe fn zspsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zspsv_.unwrap()(uplo, n, nrhs, ap, ipiv, b, ldb, info)
}

pub unsafe fn zsyconvf_(
    uplo: *const c_char,
    way: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsyconvf_.unwrap()(uplo, way, n, a, lda, e, ipiv, info)
}

pub unsafe fn zsyconvf_rook_(
    uplo: *const c_char,
    way: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_double_complex,
    ipiv: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsyconvf_rook_.unwrap()(uplo, way, n, a, lda, e, ipiv, info)
}

pub unsafe fn zsytrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytrf_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn zsytrf_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytrf_aa_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn zsytrf_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytrf_rook_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn zsytri2x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    nb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytri2x_.unwrap()(uplo, n, a, lda, ipiv, work, nb, info)
}

pub unsafe fn zsytri2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytri2_.unwrap()(uplo, n, a, lda, ipiv, work, lwork, info)
}

pub unsafe fn zungr2_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zungr2_.unwrap()(m, n, k, a, lda, tau, work, info)
}

pub unsafe fn clantb_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().clantb_.unwrap()(norm, uplo, diag, n, k, ab, ldab, work)
}

pub unsafe fn cla_gbrpvgrw_(
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ncols: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    afb: *const __LAPACK_float_complex,
    ldafb: *const lapack_int,
) -> f32 {
    dyload_lib().cla_gbrpvgrw_.unwrap()(n, kl, ku, ncols, ab, ldab, afb, ldafb)
}

pub unsafe fn clantr_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().clantr_.unwrap()(norm, uplo, diag, m, n, a, lda, work)
}

pub unsafe fn slantb_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().slantb_.unwrap()(norm, uplo, diag, n, k, ab, ldab, work)
}

pub unsafe fn sla_gbrpvgrw_(
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ncols: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    afb: *const f32,
    ldafb: *const lapack_int,
) -> f32 {
    dyload_lib().sla_gbrpvgrw_.unwrap()(n, kl, ku, ncols, ab, ldab, afb, ldafb)
}

pub unsafe fn slantr_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().slantr_.unwrap()(norm, uplo, diag, m, n, a, lda, work)
}

pub unsafe fn dlantb_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().dlantb_.unwrap()(norm, uplo, diag, n, k, ab, ldab, work)
}

pub unsafe fn dla_gbrpvgrw_(
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ncols: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    afb: *const f64,
    ldafb: *const lapack_int,
) -> f64 {
    dyload_lib().dla_gbrpvgrw_.unwrap()(n, kl, ku, ncols, ab, ldab, afb, ldafb)
}

pub unsafe fn dlantr_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().dlantr_.unwrap()(norm, uplo, diag, m, n, a, lda, work)
}

pub unsafe fn zlantb_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlantb_.unwrap()(norm, uplo, diag, n, k, ab, ldab, work)
}

pub unsafe fn zla_gbrpvgrw_(
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ncols: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    afb: *const __LAPACK_double_complex,
    ldafb: *const lapack_int,
) -> f64 {
    dyload_lib().zla_gbrpvgrw_.unwrap()(n, kl, ku, ncols, ab, ldab, afb, ldafb)
}

pub unsafe fn zlantr_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().zlantr_.unwrap()(norm, uplo, diag, m, n, a, lda, work)
}

pub unsafe fn clasr_(
    side: *const c_char,
    pivot: *const c_char,
    direct: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    c: *const f32,
    s: *const f32,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
) {
    dyload_lib().clasr_.unwrap()(side, pivot, direct, m, n, c, s, a, lda)
}

pub unsafe fn slasv2_(
    f: *const f32,
    g: *const f32,
    h: *const f32,
    ssmin: *mut f32,
    ssmax: *mut f32,
    snr: *mut f32,
    csr: *mut f32,
    snl: *mut f32,
    csl: *mut f32,
) {
    dyload_lib().slasv2_.unwrap()(f, g, h, ssmin, ssmax, snr, csr, snl, csl)
}

pub unsafe fn clarf_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    v: *const __LAPACK_float_complex,
    incv: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
) {
    dyload_lib().clarf_.unwrap()(side, m, n, v, incv, tau, c, ldc, work)
}

pub unsafe fn cgecon_(
    norm: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgecon_.unwrap()(norm, n, a, lda, anorm, rcond, work, rwork, info)
}

pub unsafe fn cgehrd_(
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgehrd_.unwrap()(n, ilo, ihi, a, lda, tau, work, lwork, info)
}

pub unsafe fn ctrexc_(
    compq: *const c_char,
    n: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    ifst: *const lapack_int,
    ilst: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctrexc_.unwrap()(compq, n, t, ldt, q, ldq, ifst, ilst, info)
}

pub unsafe fn clarft_(
    direct: *const c_char,
    storev: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    v: *const __LAPACK_float_complex,
    ldv: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
) {
    dyload_lib().clarft_.unwrap()(direct, storev, n, k, v, ldv, tau, t, ldt)
}

pub unsafe fn cungqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cungqr_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn cunghr_(
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunghr_.unwrap()(n, ilo, ihi, a, lda, tau, work, lwork, info)
}

pub unsafe fn cpocon_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cpocon_.unwrap()(uplo, n, a, lda, anorm, rcond, work, rwork, info)
}

pub unsafe fn cgelqt_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cgelqt_.unwrap()(m, n, mb, a, lda, t, ldt, work, info)
}

pub unsafe fn cgelq_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    tsize: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgelq_.unwrap()(m, n, a, lda, t, tsize, work, lwork, info)
}

pub unsafe fn slasd4_(
    n: *const lapack_int,
    i: *const lapack_int,
    d: *const f32,
    z: *const f32,
    delta: *mut f32,
    rho: *const f32,
    sigma: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slasd4_.unwrap()(n, i, d, z, delta, rho, sigma, work, info)
}

pub unsafe fn slasr_(
    side: *const c_char,
    pivot: *const c_char,
    direct: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    c: *const f32,
    s: *const f32,
    a: *mut f32,
    lda: *const lapack_int,
) {
    dyload_lib().slasr_.unwrap()(side, pivot, direct, m, n, c, s, a, lda)
}

pub unsafe fn cunglq_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunglq_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn cgeqpf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgeqpf_.unwrap()(m, n, a, lda, jpvt, tau, work, rwork, info)
}

pub unsafe fn claic1_(
    job: *const lapack_int,
    j: *const lapack_int,
    x: *const __LAPACK_float_complex,
    sest: *const f32,
    w: *const __LAPACK_float_complex,
    gamma: *const __LAPACK_float_complex,
    sestpr: *mut f32,
    s: *mut __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
) {
    dyload_lib().claic1_.unwrap()(job, j, x, sest, w, gamma, sestpr, s, c)
}

pub unsafe fn clarzt_(
    direct: *const c_char,
    storev: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
) {
    dyload_lib().clarzt_.unwrap()(direct, storev, n, k, v, ldv, tau, t, ldt)
}

pub unsafe fn cgeqrt_(
    m: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cgeqrt_.unwrap()(m, n, nb, a, lda, t, ldt, work, info)
}

pub unsafe fn cgeqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    tsize: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgeqr_.unwrap()(m, n, a, lda, t, tsize, work, lwork, info)
}

pub unsafe fn cgetrs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgetrs_.unwrap()(trans, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn clacrm_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    rwork: *mut f32,
) {
    dyload_lib().clacrm_.unwrap()(m, n, a, lda, b, ldb, c, ldc, rwork)
}

pub unsafe fn clarcm_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    rwork: *mut f32,
) {
    dyload_lib().clarcm_.unwrap()(m, n, a, lda, b, ldb, c, ldc, rwork)
}

pub unsafe fn slagtf_(
    n: *const lapack_int,
    a: *mut f32,
    lambda: *const f32,
    b: *mut f32,
    c: *mut f32,
    tol: *const f32,
    d: *mut f32,
    in_: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slagtf_.unwrap()(n, a, lambda, b, c, tol, d, in_, info)
}

pub unsafe fn clatdf_(
    ijob: *const lapack_int,
    n: *const lapack_int,
    z: *const __LAPACK_float_complex,
    ldz: *const lapack_int,
    rhs: *mut __LAPACK_float_complex,
    rdsum: *mut f32,
    rdscal: *mut f32,
    ipiv: *const lapack_int,
    jpiv: *const lapack_int,
) {
    dyload_lib().clatdf_.unwrap()(ijob, n, z, ldz, rhs, rdsum, rdscal, ipiv, jpiv)
}

pub unsafe fn chetrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrs_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn checon_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().checon_.unwrap()(uplo, n, a, lda, ipiv, anorm, rcond, work, info)
}

pub unsafe fn chetrs_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrs_rook_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn checon_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().checon_rook_.unwrap()(uplo, n, a, lda, ipiv, anorm, rcond, work, info)
}

pub unsafe fn cheequb_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    s: *mut f32,
    scond: *mut f32,
    amax: *mut f32,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cheequb_.unwrap()(uplo, n, a, lda, s, scond, amax, work, info)
}

pub unsafe fn clatrd_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *mut f32,
    tau: *mut __LAPACK_float_complex,
    w: *mut __LAPACK_float_complex,
    ldw: *const lapack_int,
) {
    dyload_lib().clatrd_.unwrap()(uplo, n, nb, a, lda, e, tau, w, ldw)
}

pub unsafe fn cungql_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cungql_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn slarra_(
    n: *const lapack_int,
    d: *const f32,
    e: *mut f32,
    e2: *mut f32,
    spltol: *const f32,
    tnrm: *const f32,
    nsplit: *mut lapack_int,
    isplit: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slarra_.unwrap()(n, d, e, e2, spltol, tnrm, nsplit, isplit, info)
}

pub unsafe fn chetrf_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrf_rk_.unwrap()(uplo, n, a, lda, e, ipiv, work, lwork, info)
}

pub unsafe fn chetri_3x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    nb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetri_3x_.unwrap()(uplo, n, a, lda, e, ipiv, work, nb, info)
}

pub unsafe fn chetri_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetri_3_.unwrap()(uplo, n, a, lda, e, ipiv, work, lwork, info)
}

pub unsafe fn csytrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytrs_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn claqhb_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    s: *const f32,
    scond: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().claqhb_.unwrap()(uplo, n, kd, ab, ldab, s, scond, amax, equed)
}

pub unsafe fn claqsb_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    s: *const f32,
    scond: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().claqsb_.unwrap()(uplo, n, kd, ab, ldab, s, scond, amax, equed)
}

pub unsafe fn cpbequ_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    s: *mut f32,
    scond: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cpbequ_.unwrap()(uplo, n, kd, ab, ldab, s, scond, amax, info)
}

pub unsafe fn cpbtrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpbtrs_.unwrap()(uplo, n, kd, nrhs, ab, ldab, b, ldb, info)
}

pub unsafe fn cpbsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cpbsv_.unwrap()(uplo, n, kd, nrhs, ab, ldab, b, ldb, info)
}

pub unsafe fn cpstf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    piv: *mut lapack_int,
    rank: *mut lapack_int,
    tol: *const f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cpstf2_.unwrap()(uplo, n, a, lda, piv, rank, tol, work, info)
}

pub unsafe fn cpstrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    piv: *mut lapack_int,
    rank: *mut lapack_int,
    tol: *const f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cpstrf_.unwrap()(uplo, n, a, lda, piv, rank, tol, work, info)
}

pub unsafe fn cspmv_(
    uplo: *const c_char,
    n: *const lapack_int,
    alpha: *const __LAPACK_float_complex,
    ap: *const __LAPACK_float_complex,
    x: *const __LAPACK_float_complex,
    incx: *const lapack_int,
    beta: *const __LAPACK_float_complex,
    y: *mut __LAPACK_float_complex,
    incy: *const lapack_int,
) {
    dyload_lib().cspmv_.unwrap()(uplo, n, alpha, ap, x, incx, beta, y, incy)
}

pub unsafe fn csycon_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().csycon_.unwrap()(uplo, n, a, lda, ipiv, anorm, rcond, work, info)
}

pub unsafe fn csytrs_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytrs_rook_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn csycon_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().csycon_rook_.unwrap()(uplo, n, a, lda, ipiv, anorm, rcond, work, info)
}

pub unsafe fn csyequb_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    s: *mut f32,
    scond: *mut f32,
    amax: *mut f32,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().csyequb_.unwrap()(uplo, n, a, lda, s, scond, amax, work, info)
}

pub unsafe fn csytrf_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytrf_rk_.unwrap()(uplo, n, a, lda, e, ipiv, work, lwork, info)
}

pub unsafe fn csytri_3x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    nb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytri_3x_.unwrap()(uplo, n, a, lda, e, ipiv, work, nb, info)
}

pub unsafe fn csytri_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytri_3_.unwrap()(uplo, n, a, lda, e, ipiv, work, lwork, info)
}

pub unsafe fn ctpcon_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ctpcon_.unwrap()(norm, uplo, diag, n, ap, rcond, work, rwork, info)
}

pub unsafe fn ctptrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctptrs_.unwrap()(uplo, trans, diag, n, nrhs, ap, b, ldb, info)
}

pub unsafe fn cungrq_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cungrq_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn cunhr_col_(
    m: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    d: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cunhr_col_.unwrap()(m, n, nb, a, lda, t, ldt, d, info)
}

pub unsafe fn dlasr_(
    side: *const c_char,
    pivot: *const c_char,
    direct: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    c: *const f64,
    s: *const f64,
    a: *mut f64,
    lda: *const lapack_int,
) {
    dyload_lib().dlasr_.unwrap()(side, pivot, direct, m, n, c, s, a, lda)
}

pub unsafe fn dlasd4_(
    n: *const lapack_int,
    i: *const lapack_int,
    d: *const f64,
    z: *const f64,
    delta: *mut f64,
    rho: *const f64,
    sigma: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlasd4_.unwrap()(n, i, d, z, delta, rho, sigma, work, info)
}

pub unsafe fn dlasv2_(
    f: *const f64,
    g: *const f64,
    h: *const f64,
    ssmin: *mut f64,
    ssmax: *mut f64,
    snr: *mut f64,
    csr: *mut f64,
    snl: *mut f64,
    csl: *mut f64,
) {
    dyload_lib().dlasv2_.unwrap()(f, g, h, ssmin, ssmax, snr, csr, snl, csl)
}

pub unsafe fn dlagtf_(
    n: *const lapack_int,
    a: *mut f64,
    lambda: *const f64,
    b: *mut f64,
    c: *mut f64,
    tol: *const f64,
    d: *mut f64,
    in_: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlagtf_.unwrap()(n, a, lambda, b, c, tol, d, in_, info)
}

pub unsafe fn dlarf_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    v: *const f64,
    incv: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
) {
    dyload_lib().dlarf_.unwrap()(side, m, n, v, incv, tau, c, ldc, work)
}

pub unsafe fn dgecon_(
    norm: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgecon_.unwrap()(norm, n, a, lda, anorm, rcond, work, iwork, info)
}

pub unsafe fn dgehrd_(
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgehrd_.unwrap()(n, ilo, ihi, a, lda, tau, work, lwork, info)
}

pub unsafe fn dlarft_(
    direct: *const c_char,
    storev: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    v: *const f64,
    ldv: *const lapack_int,
    tau: *const f64,
    t: *mut f64,
    ldt: *const lapack_int,
) {
    dyload_lib().dlarft_.unwrap()(direct, storev, n, k, v, ldv, tau, t, ldt)
}

pub unsafe fn dorgqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorgqr_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn dorghr_(
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorghr_.unwrap()(n, ilo, ihi, a, lda, tau, work, lwork, info)
}

pub unsafe fn dgeqp3_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgeqp3_.unwrap()(m, n, a, lda, jpvt, tau, work, lwork, info)
}

pub unsafe fn dpocon_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpocon_.unwrap()(uplo, n, a, lda, anorm, rcond, work, iwork, info)
}

pub unsafe fn dgelqt_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgelqt_.unwrap()(m, n, mb, a, lda, t, ldt, work, info)
}

pub unsafe fn dgelq_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *mut f64,
    tsize: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgelq_.unwrap()(m, n, a, lda, t, tsize, work, lwork, info)
}

pub unsafe fn dorglq_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorglq_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn dlaic1_(
    job: *const lapack_int,
    j: *const lapack_int,
    x: *const f64,
    sest: *const f64,
    w: *const f64,
    gamma: *const f64,
    sestpr: *mut f64,
    s: *mut f64,
    c: *mut f64,
) {
    dyload_lib().dlaic1_.unwrap()(job, j, x, sest, w, gamma, sestpr, s, c)
}

pub unsafe fn dlarzt_(
    direct: *const c_char,
    storev: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    v: *const f64,
    ldv: *const lapack_int,
    tau: *const f64,
    t: *mut f64,
    ldt: *const lapack_int,
) {
    dyload_lib().dlarzt_.unwrap()(direct, storev, n, k, v, ldv, tau, t, ldt)
}

pub unsafe fn dgeqrt_(
    m: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgeqrt_.unwrap()(m, n, nb, a, lda, t, ldt, work, info)
}

pub unsafe fn dgeqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *mut f64,
    tsize: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgeqr_.unwrap()(m, n, a, lda, t, tsize, work, lwork, info)
}

pub unsafe fn dgetrs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgetrs_.unwrap()(trans, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn dlatdf_(
    ijob: *const lapack_int,
    n: *const lapack_int,
    z: *const f64,
    ldz: *const lapack_int,
    rhs: *mut f64,
    rdsum: *mut f64,
    rdscal: *mut f64,
    ipiv: *const lapack_int,
    jpiv: *const lapack_int,
) {
    dyload_lib().dlatdf_.unwrap()(ijob, n, z, ldz, rhs, rdsum, rdscal, ipiv, jpiv)
}

pub unsafe fn dsytrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrs_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn dlaqsb_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    s: *const f64,
    scond: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().dlaqsb_.unwrap()(uplo, n, kd, ab, ldab, s, scond, amax, equed)
}

pub unsafe fn dlarra_(
    n: *const lapack_int,
    d: *const f64,
    e: *mut f64,
    e2: *mut f64,
    spltol: *const f64,
    tnrm: *const f64,
    nsplit: *mut lapack_int,
    isplit: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlarra_.unwrap()(n, d, e, e2, spltol, tnrm, nsplit, isplit, info)
}

pub unsafe fn dlatrd_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    e: *mut f64,
    tau: *mut f64,
    w: *mut f64,
    ldw: *const lapack_int,
) {
    dyload_lib().dlatrd_.unwrap()(uplo, n, nb, a, lda, e, tau, w, ldw)
}

pub unsafe fn dorgql_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorgql_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn dorgrq_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorgrq_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn dorhr_col_(
    m: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    d: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dorhr_col_.unwrap()(m, n, nb, a, lda, t, ldt, d, info)
}

pub unsafe fn dpbequ_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    s: *mut f64,
    scond: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dpbequ_.unwrap()(uplo, n, kd, ab, ldab, s, scond, amax, info)
}

pub unsafe fn dpbtrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpbtrs_.unwrap()(uplo, n, kd, nrhs, ab, ldab, b, ldb, info)
}

pub unsafe fn dpbsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpbsv_.unwrap()(uplo, n, kd, nrhs, ab, ldab, b, ldb, info)
}

pub unsafe fn dpstf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    piv: *mut lapack_int,
    rank: *mut lapack_int,
    tol: *const f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dpstf2_.unwrap()(uplo, n, a, lda, piv, rank, tol, work, info)
}

pub unsafe fn dpstrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    piv: *mut lapack_int,
    rank: *mut lapack_int,
    tol: *const f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dpstrf_.unwrap()(uplo, n, a, lda, piv, rank, tol, work, info)
}

pub unsafe fn sgetrs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgetrs_.unwrap()(trans, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn dspcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f64,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dspcon_.unwrap()(uplo, n, ap, ipiv, anorm, rcond, work, iwork, info)
}

pub unsafe fn dspev_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dspev_.unwrap()(jobz, uplo, n, ap, w, z, ldz, work, info)
}

pub unsafe fn dsytrs_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrs_rook_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn dsyequb_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    s: *mut f64,
    scond: *mut f64,
    amax: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsyequb_.unwrap()(uplo, n, a, lda, s, scond, amax, work, info)
}

pub unsafe fn dsyev_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    w: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsyev_.unwrap()(jobz, uplo, n, a, lda, w, work, lwork, info)
}

pub unsafe fn dsyev_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    w: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsyev_2stage_.unwrap()(jobz, uplo, n, a, lda, w, work, lwork, info)
}

pub unsafe fn dsytrf_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    e: *mut f64,
    ipiv: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrf_rk_.unwrap()(uplo, n, a, lda, e, ipiv, work, lwork, info)
}

pub unsafe fn dsytri_3x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    e: *const f64,
    ipiv: *const lapack_int,
    work: *mut f64,
    nb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytri_3x_.unwrap()(uplo, n, a, lda, e, ipiv, work, nb, info)
}

pub unsafe fn dsytri_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    e: *const f64,
    ipiv: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytri_3_.unwrap()(uplo, n, a, lda, e, ipiv, work, lwork, info)
}

pub unsafe fn dtpcon_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    ap: *const f64,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtpcon_.unwrap()(norm, uplo, diag, n, ap, rcond, work, iwork, info)
}

pub unsafe fn dtptrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f64,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtptrs_.unwrap()(uplo, trans, diag, n, nrhs, ap, b, ldb, info)
}

pub unsafe fn slarf_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    v: *const f32,
    incv: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
) {
    dyload_lib().slarf_.unwrap()(side, m, n, v, incv, tau, c, ldc, work)
}

pub unsafe fn sgecon_(
    norm: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgecon_.unwrap()(norm, n, a, lda, anorm, rcond, work, iwork, info)
}

pub unsafe fn sgehrd_(
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgehrd_.unwrap()(n, ilo, ihi, a, lda, tau, work, lwork, info)
}

pub unsafe fn slarft_(
    direct: *const c_char,
    storev: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    v: *const f32,
    ldv: *const lapack_int,
    tau: *const f32,
    t: *mut f32,
    ldt: *const lapack_int,
) {
    dyload_lib().slarft_.unwrap()(direct, storev, n, k, v, ldv, tau, t, ldt)
}

pub unsafe fn sorgqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorgqr_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn sorghr_(
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorghr_.unwrap()(n, ilo, ihi, a, lda, tau, work, lwork, info)
}

pub unsafe fn sgeqp3_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgeqp3_.unwrap()(m, n, a, lda, jpvt, tau, work, lwork, info)
}

pub unsafe fn spocon_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spocon_.unwrap()(uplo, n, a, lda, anorm, rcond, work, iwork, info)
}

pub unsafe fn sgelqt_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgelqt_.unwrap()(m, n, mb, a, lda, t, ldt, work, info)
}

pub unsafe fn sgeqrt_(
    m: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgeqrt_.unwrap()(m, n, nb, a, lda, t, ldt, work, info)
}

pub unsafe fn sgelq_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *mut f32,
    tsize: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgelq_.unwrap()(m, n, a, lda, t, tsize, work, lwork, info)
}

pub unsafe fn sorglq_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorglq_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn slaic1_(
    job: *const lapack_int,
    j: *const lapack_int,
    x: *const f32,
    sest: *const f32,
    w: *const f32,
    gamma: *const f32,
    sestpr: *mut f32,
    s: *mut f32,
    c: *mut f32,
) {
    dyload_lib().slaic1_.unwrap()(job, j, x, sest, w, gamma, sestpr, s, c)
}

pub unsafe fn slarzt_(
    direct: *const c_char,
    storev: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    v: *const f32,
    ldv: *const lapack_int,
    tau: *const f32,
    t: *mut f32,
    ldt: *const lapack_int,
) {
    dyload_lib().slarzt_.unwrap()(direct, storev, n, k, v, ldv, tau, t, ldt)
}

pub unsafe fn sgeqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *mut f32,
    tsize: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgeqr_.unwrap()(m, n, a, lda, t, tsize, work, lwork, info)
}

pub unsafe fn slatdf_(
    ijob: *const lapack_int,
    n: *const lapack_int,
    z: *const f32,
    ldz: *const lapack_int,
    rhs: *mut f32,
    rdsum: *mut f32,
    rdscal: *mut f32,
    ipiv: *const lapack_int,
    jpiv: *const lapack_int,
) {
    dyload_lib().slatdf_.unwrap()(ijob, n, z, ldz, rhs, rdsum, rdscal, ipiv, jpiv)
}

pub unsafe fn ssytrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrs_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn slaqsb_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    s: *const f32,
    scond: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().slaqsb_.unwrap()(uplo, n, kd, ab, ldab, s, scond, amax, equed)
}

pub unsafe fn slatrd_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    e: *mut f32,
    tau: *mut f32,
    w: *mut f32,
    ldw: *const lapack_int,
) {
    dyload_lib().slatrd_.unwrap()(uplo, n, nb, a, lda, e, tau, w, ldw)
}

pub unsafe fn sorgql_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorgql_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn sorgrq_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorgrq_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn sorhr_col_(
    m: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    d: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sorhr_col_.unwrap()(m, n, nb, a, lda, t, ldt, d, info)
}

pub unsafe fn spbequ_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    s: *mut f32,
    scond: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().spbequ_.unwrap()(uplo, n, kd, ab, ldab, s, scond, amax, info)
}

pub unsafe fn spbtrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spbtrs_.unwrap()(uplo, n, kd, nrhs, ab, ldab, b, ldb, info)
}

pub unsafe fn spbsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spbsv_.unwrap()(uplo, n, kd, nrhs, ab, ldab, b, ldb, info)
}

pub unsafe fn spstf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    piv: *mut lapack_int,
    rank: *mut lapack_int,
    tol: *const f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().spstf2_.unwrap()(uplo, n, a, lda, piv, rank, tol, work, info)
}

pub unsafe fn spstrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    piv: *mut lapack_int,
    rank: *mut lapack_int,
    tol: *const f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().spstrf_.unwrap()(uplo, n, a, lda, piv, rank, tol, work, info)
}

pub unsafe fn sspcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *const f32,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sspcon_.unwrap()(uplo, n, ap, ipiv, anorm, rcond, work, iwork, info)
}

pub unsafe fn sspev_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sspev_.unwrap()(jobz, uplo, n, ap, w, z, ldz, work, info)
}

pub unsafe fn ssytrs_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrs_rook_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn ssyequb_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    s: *mut f32,
    scond: *mut f32,
    amax: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssyequb_.unwrap()(uplo, n, a, lda, s, scond, amax, work, info)
}

pub unsafe fn ssyev_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    w: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssyev_.unwrap()(jobz, uplo, n, a, lda, w, work, lwork, info)
}

pub unsafe fn ssyev_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    w: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssyev_2stage_.unwrap()(jobz, uplo, n, a, lda, w, work, lwork, info)
}

pub unsafe fn ssytrf_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    e: *mut f32,
    ipiv: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrf_rk_.unwrap()(uplo, n, a, lda, e, ipiv, work, lwork, info)
}

pub unsafe fn ssytri_3x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    e: *const f32,
    ipiv: *const lapack_int,
    work: *mut f32,
    nb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytri_3x_.unwrap()(uplo, n, a, lda, e, ipiv, work, nb, info)
}

pub unsafe fn ssytri_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    e: *const f32,
    ipiv: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytri_3_.unwrap()(uplo, n, a, lda, e, ipiv, work, lwork, info)
}

pub unsafe fn stpcon_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    ap: *const f32,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stpcon_.unwrap()(norm, uplo, diag, n, ap, rcond, work, iwork, info)
}

pub unsafe fn stptrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f32,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stptrs_.unwrap()(uplo, trans, diag, n, nrhs, ap, b, ldb, info)
}

pub unsafe fn zlasr_(
    side: *const c_char,
    pivot: *const c_char,
    direct: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    c: *const f64,
    s: *const f64,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
) {
    dyload_lib().zlasr_.unwrap()(side, pivot, direct, m, n, c, s, a, lda)
}

pub unsafe fn zgetrs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgetrs_.unwrap()(trans, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn zlarf_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    v: *const __LAPACK_double_complex,
    incv: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlarf_.unwrap()(side, m, n, v, incv, tau, c, ldc, work)
}

pub unsafe fn zgecon_(
    norm: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgecon_.unwrap()(norm, n, a, lda, anorm, rcond, work, rwork, info)
}

pub unsafe fn zgehrd_(
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgehrd_.unwrap()(n, ilo, ihi, a, lda, tau, work, lwork, info)
}

pub unsafe fn ztrexc_(
    compq: *const c_char,
    n: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    ifst: *const lapack_int,
    ilst: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztrexc_.unwrap()(compq, n, t, ldt, q, ldq, ifst, ilst, info)
}

pub unsafe fn zlarft_(
    direct: *const c_char,
    storev: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    v: *const __LAPACK_double_complex,
    ldv: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
) {
    dyload_lib().zlarft_.unwrap()(direct, storev, n, k, v, ldv, tau, t, ldt)
}

pub unsafe fn zungqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zungqr_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn zunghr_(
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunghr_.unwrap()(n, ilo, ihi, a, lda, tau, work, lwork, info)
}

pub unsafe fn zpocon_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zpocon_.unwrap()(uplo, n, a, lda, anorm, rcond, work, rwork, info)
}

pub unsafe fn zgelqt_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zgelqt_.unwrap()(m, n, mb, a, lda, t, ldt, work, info)
}

pub unsafe fn zgelq_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    tsize: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgelq_.unwrap()(m, n, a, lda, t, tsize, work, lwork, info)
}

pub unsafe fn zunglq_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunglq_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn zgeqpf_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgeqpf_.unwrap()(m, n, a, lda, jpvt, tau, work, rwork, info)
}

pub unsafe fn zlaic1_(
    job: *const lapack_int,
    j: *const lapack_int,
    x: *const __LAPACK_double_complex,
    sest: *const f64,
    w: *const __LAPACK_double_complex,
    gamma: *const __LAPACK_double_complex,
    sestpr: *mut f64,
    s: *mut __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlaic1_.unwrap()(job, j, x, sest, w, gamma, sestpr, s, c)
}

pub unsafe fn zlarzt_(
    direct: *const c_char,
    storev: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
) {
    dyload_lib().zlarzt_.unwrap()(direct, storev, n, k, v, ldv, tau, t, ldt)
}

pub unsafe fn zgeqrt_(
    m: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zgeqrt_.unwrap()(m, n, nb, a, lda, t, ldt, work, info)
}

pub unsafe fn zgeqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    tsize: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgeqr_.unwrap()(m, n, a, lda, t, tsize, work, lwork, info)
}

pub unsafe fn zlacrm_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    rwork: *mut f64,
) {
    dyload_lib().zlacrm_.unwrap()(m, n, a, lda, b, ldb, c, ldc, rwork)
}

pub unsafe fn zlarcm_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    rwork: *mut f64,
) {
    dyload_lib().zlarcm_.unwrap()(m, n, a, lda, b, ldb, c, ldc, rwork)
}

pub unsafe fn zlatdf_(
    ijob: *const lapack_int,
    n: *const lapack_int,
    z: *const __LAPACK_double_complex,
    ldz: *const lapack_int,
    rhs: *mut __LAPACK_double_complex,
    rdsum: *mut f64,
    rdscal: *mut f64,
    ipiv: *const lapack_int,
    jpiv: *const lapack_int,
) {
    dyload_lib().zlatdf_.unwrap()(ijob, n, z, ldz, rhs, rdsum, rdscal, ipiv, jpiv)
}

pub unsafe fn zhetrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrs_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn zhecon_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zhecon_.unwrap()(uplo, n, a, lda, ipiv, anorm, rcond, work, info)
}

pub unsafe fn zhetrs_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrs_rook_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn zhecon_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zhecon_rook_.unwrap()(uplo, n, a, lda, ipiv, anorm, rcond, work, info)
}

pub unsafe fn zheequb_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    s: *mut f64,
    scond: *mut f64,
    amax: *mut f64,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zheequb_.unwrap()(uplo, n, a, lda, s, scond, amax, work, info)
}

pub unsafe fn zlatrd_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *mut f64,
    tau: *mut __LAPACK_double_complex,
    w: *mut __LAPACK_double_complex,
    ldw: *const lapack_int,
) {
    dyload_lib().zlatrd_.unwrap()(uplo, n, nb, a, lda, e, tau, w, ldw)
}

pub unsafe fn zungql_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zungql_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn zhetrf_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrf_rk_.unwrap()(uplo, n, a, lda, e, ipiv, work, lwork, info)
}

pub unsafe fn zhetri_3x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    nb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetri_3x_.unwrap()(uplo, n, a, lda, e, ipiv, work, nb, info)
}

pub unsafe fn zhetri_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetri_3_.unwrap()(uplo, n, a, lda, e, ipiv, work, lwork, info)
}

pub unsafe fn zsytrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytrs_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn zlaqhb_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    s: *const f64,
    scond: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().zlaqhb_.unwrap()(uplo, n, kd, ab, ldab, s, scond, amax, equed)
}

pub unsafe fn zlaqsb_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    s: *const f64,
    scond: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().zlaqsb_.unwrap()(uplo, n, kd, ab, ldab, s, scond, amax, equed)
}

pub unsafe fn zpbequ_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    s: *mut f64,
    scond: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zpbequ_.unwrap()(uplo, n, kd, ab, ldab, s, scond, amax, info)
}

pub unsafe fn zpbtrs_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpbtrs_.unwrap()(uplo, n, kd, nrhs, ab, ldab, b, ldb, info)
}

pub unsafe fn zpbsv_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zpbsv_.unwrap()(uplo, n, kd, nrhs, ab, ldab, b, ldb, info)
}

pub unsafe fn zpstf2_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    piv: *mut lapack_int,
    rank: *mut lapack_int,
    tol: *const f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zpstf2_.unwrap()(uplo, n, a, lda, piv, rank, tol, work, info)
}

pub unsafe fn zpstrf_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    piv: *mut lapack_int,
    rank: *mut lapack_int,
    tol: *const f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zpstrf_.unwrap()(uplo, n, a, lda, piv, rank, tol, work, info)
}

pub unsafe fn zspmv_(
    uplo: *const c_char,
    n: *const lapack_int,
    alpha: *const __LAPACK_double_complex,
    ap: *const __LAPACK_double_complex,
    x: *const __LAPACK_double_complex,
    incx: *const lapack_int,
    beta: *const __LAPACK_double_complex,
    y: *mut __LAPACK_double_complex,
    incy: *const lapack_int,
) {
    dyload_lib().zspmv_.unwrap()(uplo, n, alpha, ap, x, incx, beta, y, incy)
}

pub unsafe fn zsycon_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zsycon_.unwrap()(uplo, n, a, lda, ipiv, anorm, rcond, work, info)
}

pub unsafe fn zsytrs_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytrs_rook_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, info)
}

pub unsafe fn zsycon_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zsycon_rook_.unwrap()(uplo, n, a, lda, ipiv, anorm, rcond, work, info)
}

pub unsafe fn zsyequb_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    s: *mut f64,
    scond: *mut f64,
    amax: *mut f64,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zsyequb_.unwrap()(uplo, n, a, lda, s, scond, amax, work, info)
}

pub unsafe fn zsytrf_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytrf_rk_.unwrap()(uplo, n, a, lda, e, ipiv, work, lwork, info)
}

pub unsafe fn zsytri_3x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    nb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytri_3x_.unwrap()(uplo, n, a, lda, e, ipiv, work, nb, info)
}

pub unsafe fn zsytri_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytri_3_.unwrap()(uplo, n, a, lda, e, ipiv, work, lwork, info)
}

pub unsafe fn ztpcon_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().ztpcon_.unwrap()(norm, uplo, diag, n, ap, rcond, work, rwork, info)
}

pub unsafe fn ztptrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztptrs_.unwrap()(uplo, trans, diag, n, nrhs, ap, b, ldb, info)
}

pub unsafe fn zungrq_(
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zungrq_.unwrap()(m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn zunhr_col_(
    m: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    d: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zunhr_col_.unwrap()(m, n, nb, a, lda, t, ldt, d, info)
}

pub unsafe fn cla_herpvgrw_(
    uplo: *const c_char,
    n: *const lapack_int,
    info: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().cla_herpvgrw_.unwrap()(uplo, n, info, a, lda, af, ldaf, ipiv, work)
}

pub unsafe fn cla_syrpvgrw_(
    uplo: *const c_char,
    n: *const lapack_int,
    info: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().cla_syrpvgrw_.unwrap()(uplo, n, info, a, lda, af, ldaf, ipiv, work)
}

pub unsafe fn sla_syrpvgrw_(
    uplo: *const c_char,
    n: *const lapack_int,
    info: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    af: *const f32,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f32,
) -> f32 {
    dyload_lib().sla_syrpvgrw_.unwrap()(uplo, n, info, a, lda, af, ldaf, ipiv, work)
}

pub unsafe fn dla_syrpvgrw_(
    uplo: *const c_char,
    n: *const lapack_int,
    info: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    af: *const f64,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().dla_syrpvgrw_.unwrap()(uplo, n, info, a, lda, af, ldaf, ipiv, work)
}

pub unsafe fn zla_herpvgrw_(
    uplo: *const c_char,
    n: *const lapack_int,
    info: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().zla_herpvgrw_.unwrap()(uplo, n, info, a, lda, af, ldaf, ipiv, work)
}

pub unsafe fn zla_syrpvgrw_(
    uplo: *const c_char,
    n: *const lapack_int,
    info: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    work: *mut f64,
) -> f64 {
    dyload_lib().zla_syrpvgrw_.unwrap()(uplo, n, info, a, lda, af, ldaf, ipiv, work)
}

pub unsafe fn slascl_(
    type_: *const c_char,
    kl: *const lapack_int,
    ku: *const lapack_int,
    cfrom: *const f32,
    cto: *const f32,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slascl_.unwrap()(type_, kl, ku, cfrom, cto, m, n, a, lda, info)
}

pub unsafe fn slasq6_(
    i0: *const lapack_int,
    n0: *const lapack_int,
    z: *mut f32,
    pp: *const lapack_int,
    dmin: *mut f32,
    dmin1: *mut f32,
    dmin2: *mut f32,
    dn: *mut f32,
    dnm1: *mut f32,
    dnm2: *mut f32,
) {
    dyload_lib().slasq6_.unwrap()(i0, n0, z, pp, dmin, dmin1, dmin2, dn, dnm1, dnm2)
}

pub unsafe fn cgbsv_(
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgbsv_.unwrap()(n, kl, ku, nrhs, ab, ldab, ipiv, b, ldb, info)
}

pub unsafe fn cgebak_(
    job: *const c_char,
    side: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    scale: *const f32,
    m: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgebak_.unwrap()(job, side, n, ilo, ihi, scale, m, v, ldv, info)
}

pub unsafe fn cgebd2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    tauq: *mut __LAPACK_float_complex,
    taup: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cgebd2_.unwrap()(m, n, a, lda, d, e, tauq, taup, work, info)
}

pub unsafe fn cgeequ_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    r: *mut f32,
    c: *mut f32,
    rowcnd: *mut f32,
    colcnd: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgeequ_.unwrap()(m, n, a, lda, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn cgeequb_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    r: *mut f32,
    c: *mut f32,
    rowcnd: *mut f32,
    colcnd: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgeequb_.unwrap()(m, n, a, lda, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn clahr2_(
    n: *const lapack_int,
    k: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    y: *mut __LAPACK_float_complex,
    ldy: *const lapack_int,
) {
    dyload_lib().clahr2_.unwrap()(n, k, nb, a, lda, tau, t, ldt, y, ldy)
}

pub unsafe fn clascl_(
    type_: *const c_char,
    kl: *const lapack_int,
    ku: *const lapack_int,
    cfrom: *const f32,
    cto: *const f32,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clascl_.unwrap()(type_, kl, ku, cfrom, cto, m, n, a, lda, info)
}

pub unsafe fn claqp2_(
    m: *const lapack_int,
    n: *const lapack_int,
    offset: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut __LAPACK_float_complex,
    vn1: *mut f32,
    vn2: *mut f32,
    work: *mut __LAPACK_float_complex,
) {
    dyload_lib().claqp2_.unwrap()(m, n, offset, a, lda, jpvt, tau, vn1, vn2, work)
}

pub unsafe fn cgeqp3_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgeqp3_.unwrap()(m, n, a, lda, jpvt, tau, work, lwork, rwork, info)
}

pub unsafe fn ctplqt2_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctplqt2_.unwrap()(m, n, l, a, lda, b, ldb, t, ldt, info)
}

pub unsafe fn ctrtrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctrtrs_.unwrap()(uplo, trans, diag, n, nrhs, a, lda, b, ldb, info)
}

pub unsafe fn cungbr_(
    vect: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cungbr_.unwrap()(vect, m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn clatzm_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    v: *const __LAPACK_float_complex,
    incv: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c1: *mut __LAPACK_float_complex,
    c2: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
) {
    dyload_lib().clatzm_.unwrap()(side, m, n, v, incv, tau, c1, c2, ldc, work)
}

pub unsafe fn clarz_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    v: *const __LAPACK_float_complex,
    incv: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
) {
    dyload_lib().clarz_.unwrap()(side, m, n, l, v, incv, tau, c, ldc, work)
}

pub unsafe fn ctpqrt2_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctpqrt2_.unwrap()(m, n, l, a, lda, b, ldb, t, ldt, info)
}

pub unsafe fn slagts_(
    job: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    b: *const f32,
    c: *const f32,
    d: *const f32,
    in_: *const lapack_int,
    y: *mut f32,
    tol: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slagts_.unwrap()(job, n, a, b, c, d, in_, y, tol, info)
}

pub unsafe fn claqge_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    r: *const f32,
    c: *const f32,
    rowcnd: *const f32,
    colcnd: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().claqge_.unwrap()(m, n, a, lda, r, c, rowcnd, colcnd, amax, equed)
}

pub unsafe fn cgtts2_(
    itrans: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const __LAPACK_float_complex,
    d: *const __LAPACK_float_complex,
    du: *const __LAPACK_float_complex,
    du2: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
) {
    dyload_lib().cgtts2_.unwrap()(itrans, n, nrhs, dl, d, du, du2, ipiv, b, ldb)
}

pub unsafe fn slaed1_(
    n: *const lapack_int,
    d: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    indxq: *mut lapack_int,
    rho: *mut f32,
    cutpnt: *const lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaed1_.unwrap()(n, d, q, ldq, indxq, rho, cutpnt, work, iwork, info)
}

pub unsafe fn chetrs_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrs_3_.unwrap()(uplo, n, nrhs, a, lda, e, ipiv, b, ldb, info)
}

pub unsafe fn checon_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().checon_3_.unwrap()(uplo, n, a, lda, e, ipiv, anorm, rcond, work, info)
}

pub unsafe fn chetrd_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrd_.unwrap()(uplo, n, a, lda, d, e, tau, work, lwork, info)
}

pub unsafe fn cheev_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    w: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cheev_.unwrap()(jobz, uplo, n, a, lda, w, work, lwork, rwork, info)
}

pub unsafe fn cheev_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    w: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cheev_2stage_.unwrap()(jobz, uplo, n, a, lda, w, work, lwork, rwork, info)
}

pub unsafe fn cla_heamv_(
    uplo: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f32,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    x: *const __LAPACK_float_complex,
    incx: *const lapack_int,
    beta: *const f32,
    y: *mut f32,
    incy: *const lapack_int,
) {
    dyload_lib().cla_heamv_.unwrap()(uplo, n, alpha, a, lda, x, incx, beta, y, incy)
}

pub unsafe fn clahef_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    w: *mut __LAPACK_float_complex,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clahef_.unwrap()(uplo, n, nb, kb, a, lda, ipiv, w, ldw, info)
}

pub unsafe fn chetrs2_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().chetrs2_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, info)
}

pub unsafe fn clahef_aa_(
    uplo: *const c_char,
    j1: *const lapack_int,
    m: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    h: *mut __LAPACK_float_complex,
    ldh: *const lapack_int,
    work: *mut __LAPACK_float_complex,
) {
    dyload_lib().clahef_aa_.unwrap()(uplo, j1, m, nb, a, lda, ipiv, h, ldh, work)
}

pub unsafe fn clahef_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    w: *mut __LAPACK_float_complex,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clahef_rook_.unwrap()(uplo, n, nb, kb, a, lda, ipiv, w, ldw, info)
}

pub unsafe fn chfrk_(
    transr: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    alpha: *const f32,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    beta: *const f32,
    c: *mut __LAPACK_float_complex,
) {
    dyload_lib().chfrk_.unwrap()(transr, uplo, trans, n, k, alpha, a, lda, beta, c)
}

pub unsafe fn chpev_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().chpev_.unwrap()(jobz, uplo, n, ap, w, z, ldz, work, rwork, info)
}

pub unsafe fn cla_syamv_(
    uplo: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f32,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    x: *const __LAPACK_float_complex,
    incx: *const lapack_int,
    beta: *const f32,
    y: *mut f32,
    incy: *const lapack_int,
) {
    dyload_lib().cla_syamv_.unwrap()(uplo, n, alpha, a, lda, x, incx, beta, y, incy)
}

pub unsafe fn csymv_(
    uplo: *const c_char,
    n: *const lapack_int,
    alpha: *const __LAPACK_float_complex,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    x: *const __LAPACK_float_complex,
    incx: *const lapack_int,
    beta: *const __LAPACK_float_complex,
    y: *mut __LAPACK_float_complex,
    incy: *const lapack_int,
) {
    dyload_lib().csymv_.unwrap()(uplo, n, alpha, a, lda, x, incx, beta, y, incy)
}

pub unsafe fn clahrd_(
    n: *const lapack_int,
    k: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    y: *mut __LAPACK_float_complex,
    ldy: *const lapack_int,
) {
    dyload_lib().clahrd_.unwrap()(n, k, nb, a, lda, tau, t, ldt, y, ldy)
}

pub unsafe fn clasyf_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    w: *mut __LAPACK_float_complex,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clasyf_.unwrap()(uplo, n, nb, kb, a, lda, ipiv, w, ldw, info)
}

pub unsafe fn clasyf_aa_(
    uplo: *const c_char,
    j1: *const lapack_int,
    m: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    h: *mut __LAPACK_float_complex,
    ldh: *const lapack_int,
    work: *mut __LAPACK_float_complex,
) {
    dyload_lib().clasyf_aa_.unwrap()(uplo, j1, m, nb, a, lda, ipiv, h, ldh, work)
}

pub unsafe fn clasyf_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    w: *mut __LAPACK_float_complex,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clasyf_rook_.unwrap()(uplo, n, nb, kb, a, lda, ipiv, w, ldw, info)
}

pub unsafe fn clatps_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    x: *mut __LAPACK_float_complex,
    scale: *mut f32,
    cnorm: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().clatps_.unwrap()(uplo, trans, diag, normin, n, ap, x, scale, cnorm, info)
}

pub unsafe fn cpbcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cpbcon_.unwrap()(uplo, n, kd, ab, ldab, anorm, rcond, work, rwork, info)
}

pub unsafe fn csytrs_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytrs_3_.unwrap()(uplo, n, nrhs, a, lda, e, ipiv, b, ldb, info)
}

pub unsafe fn csycon_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().csycon_3_.unwrap()(uplo, n, a, lda, e, ipiv, anorm, rcond, work, info)
}

pub unsafe fn csytrs2_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().csytrs2_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, info)
}

pub unsafe fn ctrcon_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ctrcon_.unwrap()(norm, uplo, diag, n, a, lda, rcond, work, rwork, info)
}

pub unsafe fn dlascl_(
    type_: *const c_char,
    kl: *const lapack_int,
    ku: *const lapack_int,
    cfrom: *const f64,
    cto: *const f64,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlascl_.unwrap()(type_, kl, ku, cfrom, cto, m, n, a, lda, info)
}

pub unsafe fn dlasq6_(
    i0: *const lapack_int,
    n0: *const lapack_int,
    z: *mut f64,
    pp: *const lapack_int,
    dmin: *mut f64,
    dmin1: *mut f64,
    dmin2: *mut f64,
    dn: *mut f64,
    dnm1: *mut f64,
    dnm2: *mut f64,
) {
    dyload_lib().dlasq6_.unwrap()(i0, n0, z, pp, dmin, dmin1, dmin2, dn, dnm1, dnm2)
}

pub unsafe fn dlagts_(
    job: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    b: *const f64,
    c: *const f64,
    d: *const f64,
    in_: *const lapack_int,
    y: *mut f64,
    tol: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlagts_.unwrap()(job, n, a, b, c, d, in_, y, tol, info)
}

pub unsafe fn dgbsv_(
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgbsv_.unwrap()(n, kl, ku, nrhs, ab, ldab, ipiv, b, ldb, info)
}

pub unsafe fn dgebak_(
    job: *const c_char,
    side: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    scale: *const f64,
    m: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgebak_.unwrap()(job, side, n, ilo, ihi, scale, m, v, ldv, info)
}

pub unsafe fn dgebd2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    tauq: *mut f64,
    taup: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgebd2_.unwrap()(m, n, a, lda, d, e, tauq, taup, work, info)
}

pub unsafe fn dgeequ_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    r: *mut f64,
    c: *mut f64,
    rowcnd: *mut f64,
    colcnd: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgeequ_.unwrap()(m, n, a, lda, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn dgeequb_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    r: *mut f64,
    c: *mut f64,
    rowcnd: *mut f64,
    colcnd: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgeequb_.unwrap()(m, n, a, lda, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn dlahr2_(
    n: *const lapack_int,
    k: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    t: *mut f64,
    ldt: *const lapack_int,
    y: *mut f64,
    ldy: *const lapack_int,
) {
    dyload_lib().dlahr2_.unwrap()(n, k, nb, a, lda, tau, t, ldt, y, ldy)
}

pub unsafe fn dlanv2_(
    a: *mut f64,
    b: *mut f64,
    c: *mut f64,
    d: *mut f64,
    rt1r: *mut f64,
    rt1i: *mut f64,
    rt2r: *mut f64,
    rt2i: *mut f64,
    cs: *mut f64,
    sn: *mut f64,
) {
    dyload_lib().dlanv2_.unwrap()(a, b, c, d, rt1r, rt1i, rt2r, rt2i, cs, sn)
}

pub unsafe fn dtrexc_(
    compq: *const c_char,
    n: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    ifst: *mut lapack_int,
    ilst: *mut lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtrexc_.unwrap()(compq, n, t, ldt, q, ldq, ifst, ilst, work, info)
}

pub unsafe fn dlag2_(
    a: *const f64,
    lda: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    safmin: *const f64,
    scale1: *mut f64,
    scale2: *mut f64,
    wr1: *mut f64,
    wr2: *mut f64,
    wi: *mut f64,
) {
    dyload_lib().dlag2_.unwrap()(a, lda, b, ldb, safmin, scale1, scale2, wr1, wr2, wi)
}

pub unsafe fn dlaqz1_(
    a: *const f64,
    lda: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    sr1: *const f64,
    sr2: *const f64,
    si: *const f64,
    beta1: *const f64,
    beta2: *const f64,
    v: *mut f64,
) {
    dyload_lib().dlaqz1_.unwrap()(a, lda, b, ldb, sr1, sr2, si, beta1, beta2, v)
}

pub unsafe fn dlaqp2_(
    m: *const lapack_int,
    n: *const lapack_int,
    offset: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut f64,
    vn1: *mut f64,
    vn2: *mut f64,
    work: *mut f64,
) {
    dyload_lib().dlaqp2_.unwrap()(m, n, offset, a, lda, jpvt, tau, vn1, vn2, work)
}

pub unsafe fn dtplqt2_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtplqt2_.unwrap()(m, n, l, a, lda, b, ldb, t, ldt, info)
}

pub unsafe fn dtrtrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtrtrs_.unwrap()(uplo, trans, diag, n, nrhs, a, lda, b, ldb, info)
}

pub unsafe fn dorgbr_(
    vect: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorgbr_.unwrap()(vect, m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn dlatzm_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    v: *const f64,
    incv: *const lapack_int,
    tau: *const f64,
    c1: *mut f64,
    c2: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
) {
    dyload_lib().dlatzm_.unwrap()(side, m, n, v, incv, tau, c1, c2, ldc, work)
}

pub unsafe fn dlarz_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    v: *const f64,
    incv: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
) {
    dyload_lib().dlarz_.unwrap()(side, m, n, l, v, incv, tau, c, ldc, work)
}

pub unsafe fn dtpqrt2_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtpqrt2_.unwrap()(m, n, l, a, lda, b, ldb, t, ldt, info)
}

pub unsafe fn dlaqge_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    r: *const f64,
    c: *const f64,
    rowcnd: *const f64,
    colcnd: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().dlaqge_.unwrap()(m, n, a, lda, r, c, rowcnd, colcnd, amax, equed)
}

pub unsafe fn dgtts2_(
    itrans: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    du2: *const f64,
    ipiv: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
) {
    dyload_lib().dgtts2_.unwrap()(itrans, n, nrhs, dl, d, du, du2, ipiv, b, ldb)
}

pub unsafe fn dla_syamv_(
    uplo: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f64,
    a: *const f64,
    lda: *const lapack_int,
    x: *const f64,
    incx: *const lapack_int,
    beta: *const f64,
    y: *mut f64,
    incy: *const lapack_int,
) {
    dyload_lib().dla_syamv_.unwrap()(uplo, n, alpha, a, lda, x, incx, beta, y, incy)
}

pub unsafe fn dlaed1_(
    n: *const lapack_int,
    d: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    indxq: *mut lapack_int,
    rho: *mut f64,
    cutpnt: *const lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaed1_.unwrap()(n, d, q, ldq, indxq, rho, cutpnt, work, iwork, info)
}

pub unsafe fn dlahrd_(
    n: *const lapack_int,
    k: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *mut f64,
    t: *mut f64,
    ldt: *const lapack_int,
    y: *mut f64,
    ldy: *const lapack_int,
) {
    dyload_lib().dlahrd_.unwrap()(n, k, nb, a, lda, tau, t, ldt, y, ldy)
}

pub unsafe fn dlasyf_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    w: *mut f64,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlasyf_.unwrap()(uplo, n, nb, kb, a, lda, ipiv, w, ldw, info)
}

pub unsafe fn dlasyf_aa_(
    uplo: *const c_char,
    j1: *const lapack_int,
    m: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    h: *mut f64,
    ldh: *const lapack_int,
    work: *mut f64,
) {
    dyload_lib().dlasyf_aa_.unwrap()(uplo, j1, m, nb, a, lda, ipiv, h, ldh, work)
}

pub unsafe fn dlasyf_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    w: *mut f64,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlasyf_rook_.unwrap()(uplo, n, nb, kb, a, lda, ipiv, w, ldw, info)
}

pub unsafe fn dlatps_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    ap: *const f64,
    x: *mut f64,
    scale: *mut f64,
    cnorm: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlatps_.unwrap()(uplo, trans, diag, normin, n, ap, x, scale, cnorm, info)
}

pub unsafe fn dpbcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpbcon_.unwrap()(uplo, n, kd, ab, ldab, anorm, rcond, work, iwork, info)
}

pub unsafe fn dsfrk_(
    transr: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    alpha: *const f64,
    a: *const f64,
    lda: *const lapack_int,
    beta: *const f64,
    c: *mut f64,
) {
    dyload_lib().dsfrk_.unwrap()(transr, uplo, trans, n, k, alpha, a, lda, beta, c)
}

pub unsafe fn dsycon_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsycon_.unwrap()(uplo, n, a, lda, ipiv, anorm, rcond, work, iwork, info)
}

pub unsafe fn dsytrs_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    e: *const f64,
    ipiv: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrs_3_.unwrap()(uplo, n, nrhs, a, lda, e, ipiv, b, ldb, info)
}

pub unsafe fn dsycon_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsycon_rook_.unwrap()(uplo, n, a, lda, ipiv, anorm, rcond, work, iwork, info)
}

pub unsafe fn dsytrd_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    tau: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrd_.unwrap()(uplo, n, a, lda, d, e, tau, work, lwork, info)
}

pub unsafe fn dsytrs2_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrs2_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, info)
}

pub unsafe fn dtrcon_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtrcon_.unwrap()(norm, uplo, diag, n, a, lda, rcond, work, iwork, info)
}

pub unsafe fn sgbsv_(
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgbsv_.unwrap()(n, kl, ku, nrhs, ab, ldab, ipiv, b, ldb, info)
}

pub unsafe fn sgebak_(
    job: *const c_char,
    side: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    scale: *const f32,
    m: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgebak_.unwrap()(job, side, n, ilo, ihi, scale, m, v, ldv, info)
}

pub unsafe fn sgebd2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    tauq: *mut f32,
    taup: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgebd2_.unwrap()(m, n, a, lda, d, e, tauq, taup, work, info)
}

pub unsafe fn sgeequ_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    r: *mut f32,
    c: *mut f32,
    rowcnd: *mut f32,
    colcnd: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgeequ_.unwrap()(m, n, a, lda, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn sgeequb_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    r: *mut f32,
    c: *mut f32,
    rowcnd: *mut f32,
    colcnd: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgeequb_.unwrap()(m, n, a, lda, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn slahr2_(
    n: *const lapack_int,
    k: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    t: *mut f32,
    ldt: *const lapack_int,
    y: *mut f32,
    ldy: *const lapack_int,
) {
    dyload_lib().slahr2_.unwrap()(n, k, nb, a, lda, tau, t, ldt, y, ldy)
}

pub unsafe fn slanv2_(
    a: *mut f32,
    b: *mut f32,
    c: *mut f32,
    d: *mut f32,
    rt1r: *mut f32,
    rt1i: *mut f32,
    rt2r: *mut f32,
    rt2i: *mut f32,
    cs: *mut f32,
    sn: *mut f32,
) {
    dyload_lib().slanv2_.unwrap()(a, b, c, d, rt1r, rt1i, rt2r, rt2i, cs, sn)
}

pub unsafe fn strexc_(
    compq: *const c_char,
    n: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    ifst: *mut lapack_int,
    ilst: *mut lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().strexc_.unwrap()(compq, n, t, ldt, q, ldq, ifst, ilst, work, info)
}

pub unsafe fn slag2_(
    a: *const f32,
    lda: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    safmin: *const f32,
    scale1: *mut f32,
    scale2: *mut f32,
    wr1: *mut f32,
    wr2: *mut f32,
    wi: *mut f32,
) {
    dyload_lib().slag2_.unwrap()(a, lda, b, ldb, safmin, scale1, scale2, wr1, wr2, wi)
}

pub unsafe fn slaqz1_(
    a: *const f32,
    lda: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    sr1: *const f32,
    sr2: *const f32,
    si: *const f32,
    beta1: *const f32,
    beta2: *const f32,
    v: *mut f32,
) {
    dyload_lib().slaqz1_.unwrap()(a, lda, b, ldb, sr1, sr2, si, beta1, beta2, v)
}

pub unsafe fn slaqp2_(
    m: *const lapack_int,
    n: *const lapack_int,
    offset: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut f32,
    vn1: *mut f32,
    vn2: *mut f32,
    work: *mut f32,
) {
    dyload_lib().slaqp2_.unwrap()(m, n, offset, a, lda, jpvt, tau, vn1, vn2, work)
}

pub unsafe fn stplqt2_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stplqt2_.unwrap()(m, n, l, a, lda, b, ldb, t, ldt, info)
}

pub unsafe fn stpqrt2_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stpqrt2_.unwrap()(m, n, l, a, lda, b, ldb, t, ldt, info)
}

pub unsafe fn strtrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().strtrs_.unwrap()(uplo, trans, diag, n, nrhs, a, lda, b, ldb, info)
}

pub unsafe fn sorgbr_(
    vect: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorgbr_.unwrap()(vect, m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn slatzm_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    v: *const f32,
    incv: *const lapack_int,
    tau: *const f32,
    c1: *mut f32,
    c2: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
) {
    dyload_lib().slatzm_.unwrap()(side, m, n, v, incv, tau, c1, c2, ldc, work)
}

pub unsafe fn slarz_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    v: *const f32,
    incv: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
) {
    dyload_lib().slarz_.unwrap()(side, m, n, l, v, incv, tau, c, ldc, work)
}

pub unsafe fn slaqge_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    r: *const f32,
    c: *const f32,
    rowcnd: *const f32,
    colcnd: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().slaqge_.unwrap()(m, n, a, lda, r, c, rowcnd, colcnd, amax, equed)
}

pub unsafe fn sgtts2_(
    itrans: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    du2: *const f32,
    ipiv: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
) {
    dyload_lib().sgtts2_.unwrap()(itrans, n, nrhs, dl, d, du, du2, ipiv, b, ldb)
}

pub unsafe fn sla_syamv_(
    uplo: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f32,
    a: *const f32,
    lda: *const lapack_int,
    x: *const f32,
    incx: *const lapack_int,
    beta: *const f32,
    y: *mut f32,
    incy: *const lapack_int,
) {
    dyload_lib().sla_syamv_.unwrap()(uplo, n, alpha, a, lda, x, incx, beta, y, incy)
}

pub unsafe fn slahrd_(
    n: *const lapack_int,
    k: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *mut f32,
    t: *mut f32,
    ldt: *const lapack_int,
    y: *mut f32,
    ldy: *const lapack_int,
) {
    dyload_lib().slahrd_.unwrap()(n, k, nb, a, lda, tau, t, ldt, y, ldy)
}

pub unsafe fn slasyf_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    w: *mut f32,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slasyf_.unwrap()(uplo, n, nb, kb, a, lda, ipiv, w, ldw, info)
}

pub unsafe fn slasyf_aa_(
    uplo: *const c_char,
    j1: *const lapack_int,
    m: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    h: *mut f32,
    ldh: *const lapack_int,
    work: *mut f32,
) {
    dyload_lib().slasyf_aa_.unwrap()(uplo, j1, m, nb, a, lda, ipiv, h, ldh, work)
}

pub unsafe fn slasyf_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    w: *mut f32,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slasyf_rook_.unwrap()(uplo, n, nb, kb, a, lda, ipiv, w, ldw, info)
}

pub unsafe fn slatps_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    ap: *const f32,
    x: *mut f32,
    scale: *mut f32,
    cnorm: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slatps_.unwrap()(uplo, trans, diag, normin, n, ap, x, scale, cnorm, info)
}

pub unsafe fn spbcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spbcon_.unwrap()(uplo, n, kd, ab, ldab, anorm, rcond, work, iwork, info)
}

pub unsafe fn ssfrk_(
    transr: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    alpha: *const f32,
    a: *const f32,
    lda: *const lapack_int,
    beta: *const f32,
    c: *mut f32,
) {
    dyload_lib().ssfrk_.unwrap()(transr, uplo, trans, n, k, alpha, a, lda, beta, c)
}

pub unsafe fn ssycon_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssycon_.unwrap()(uplo, n, a, lda, ipiv, anorm, rcond, work, iwork, info)
}

pub unsafe fn ssytrs_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    e: *const f32,
    ipiv: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrs_3_.unwrap()(uplo, n, nrhs, a, lda, e, ipiv, b, ldb, info)
}

pub unsafe fn ssycon_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssycon_rook_.unwrap()(uplo, n, a, lda, ipiv, anorm, rcond, work, iwork, info)
}

pub unsafe fn ssytrd_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    tau: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrd_.unwrap()(uplo, n, a, lda, d, e, tau, work, lwork, info)
}

pub unsafe fn ssytrs2_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrs2_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, info)
}

pub unsafe fn strcon_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().strcon_.unwrap()(norm, uplo, diag, n, a, lda, rcond, work, iwork, info)
}

pub unsafe fn zgbsv_(
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgbsv_.unwrap()(n, kl, ku, nrhs, ab, ldab, ipiv, b, ldb, info)
}

pub unsafe fn zgebak_(
    job: *const c_char,
    side: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    scale: *const f64,
    m: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgebak_.unwrap()(job, side, n, ilo, ihi, scale, m, v, ldv, info)
}

pub unsafe fn zgebd2_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    tauq: *mut __LAPACK_double_complex,
    taup: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zgebd2_.unwrap()(m, n, a, lda, d, e, tauq, taup, work, info)
}

pub unsafe fn zgeequ_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    r: *mut f64,
    c: *mut f64,
    rowcnd: *mut f64,
    colcnd: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgeequ_.unwrap()(m, n, a, lda, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn zgeequb_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    r: *mut f64,
    c: *mut f64,
    rowcnd: *mut f64,
    colcnd: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgeequb_.unwrap()(m, n, a, lda, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn zlahr2_(
    n: *const lapack_int,
    k: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    y: *mut __LAPACK_double_complex,
    ldy: *const lapack_int,
) {
    dyload_lib().zlahr2_.unwrap()(n, k, nb, a, lda, tau, t, ldt, y, ldy)
}

pub unsafe fn zlascl_(
    type_: *const c_char,
    kl: *const lapack_int,
    ku: *const lapack_int,
    cfrom: *const f64,
    cto: *const f64,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlascl_.unwrap()(type_, kl, ku, cfrom, cto, m, n, a, lda, info)
}

pub unsafe fn zlaqp2_(
    m: *const lapack_int,
    n: *const lapack_int,
    offset: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut __LAPACK_double_complex,
    vn1: *mut f64,
    vn2: *mut f64,
    work: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlaqp2_.unwrap()(m, n, offset, a, lda, jpvt, tau, vn1, vn2, work)
}

pub unsafe fn zgeqp3_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgeqp3_.unwrap()(m, n, a, lda, jpvt, tau, work, lwork, rwork, info)
}

pub unsafe fn ztplqt2_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztplqt2_.unwrap()(m, n, l, a, lda, b, ldb, t, ldt, info)
}

pub unsafe fn ztrtrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztrtrs_.unwrap()(uplo, trans, diag, n, nrhs, a, lda, b, ldb, info)
}

pub unsafe fn zungbr_(
    vect: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zungbr_.unwrap()(vect, m, n, k, a, lda, tau, work, lwork, info)
}

pub unsafe fn zlatzm_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    v: *const __LAPACK_double_complex,
    incv: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c1: *mut __LAPACK_double_complex,
    c2: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlatzm_.unwrap()(side, m, n, v, incv, tau, c1, c2, ldc, work)
}

pub unsafe fn zlarz_(
    side: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    v: *const __LAPACK_double_complex,
    incv: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlarz_.unwrap()(side, m, n, l, v, incv, tau, c, ldc, work)
}

pub unsafe fn ztpqrt2_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztpqrt2_.unwrap()(m, n, l, a, lda, b, ldb, t, ldt, info)
}

pub unsafe fn zlaqge_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    r: *const f64,
    c: *const f64,
    rowcnd: *const f64,
    colcnd: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().zlaqge_.unwrap()(m, n, a, lda, r, c, rowcnd, colcnd, amax, equed)
}

pub unsafe fn zgtts2_(
    itrans: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const __LAPACK_double_complex,
    d: *const __LAPACK_double_complex,
    du: *const __LAPACK_double_complex,
    du2: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
) {
    dyload_lib().zgtts2_.unwrap()(itrans, n, nrhs, dl, d, du, du2, ipiv, b, ldb)
}

pub unsafe fn zhetrs_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrs_3_.unwrap()(uplo, n, nrhs, a, lda, e, ipiv, b, ldb, info)
}

pub unsafe fn zhecon_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zhecon_3_.unwrap()(uplo, n, a, lda, e, ipiv, anorm, rcond, work, info)
}

pub unsafe fn zhetrd_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrd_.unwrap()(uplo, n, a, lda, d, e, tau, work, lwork, info)
}

pub unsafe fn zheev_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    w: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zheev_.unwrap()(jobz, uplo, n, a, lda, w, work, lwork, rwork, info)
}

pub unsafe fn zheev_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    w: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zheev_2stage_.unwrap()(jobz, uplo, n, a, lda, w, work, lwork, rwork, info)
}

pub unsafe fn zla_heamv_(
    uplo: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f64,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    x: *const __LAPACK_double_complex,
    incx: *const lapack_int,
    beta: *const f64,
    y: *mut f64,
    incy: *const lapack_int,
) {
    dyload_lib().zla_heamv_.unwrap()(uplo, n, alpha, a, lda, x, incx, beta, y, incy)
}

pub unsafe fn zlahef_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    w: *mut __LAPACK_double_complex,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlahef_.unwrap()(uplo, n, nb, kb, a, lda, ipiv, w, ldw, info)
}

pub unsafe fn zhetrs2_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrs2_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, info)
}

pub unsafe fn zlahef_aa_(
    uplo: *const c_char,
    j1: *const lapack_int,
    m: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    h: *mut __LAPACK_double_complex,
    ldh: *const lapack_int,
    work: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlahef_aa_.unwrap()(uplo, j1, m, nb, a, lda, ipiv, h, ldh, work)
}

pub unsafe fn zlahef_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    w: *mut __LAPACK_double_complex,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlahef_rook_.unwrap()(uplo, n, nb, kb, a, lda, ipiv, w, ldw, info)
}

pub unsafe fn zhfrk_(
    transr: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    k: *const lapack_int,
    alpha: *const f64,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    beta: *const f64,
    c: *mut __LAPACK_double_complex,
) {
    dyload_lib().zhfrk_.unwrap()(transr, uplo, trans, n, k, alpha, a, lda, beta, c)
}

pub unsafe fn zhpev_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zhpev_.unwrap()(jobz, uplo, n, ap, w, z, ldz, work, rwork, info)
}

pub unsafe fn zla_syamv_(
    uplo: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f64,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    x: *const __LAPACK_double_complex,
    incx: *const lapack_int,
    beta: *const f64,
    y: *mut f64,
    incy: *const lapack_int,
) {
    dyload_lib().zla_syamv_.unwrap()(uplo, n, alpha, a, lda, x, incx, beta, y, incy)
}

pub unsafe fn zsymv_(
    uplo: *const c_char,
    n: *const lapack_int,
    alpha: *const __LAPACK_double_complex,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    x: *const __LAPACK_double_complex,
    incx: *const lapack_int,
    beta: *const __LAPACK_double_complex,
    y: *mut __LAPACK_double_complex,
    incy: *const lapack_int,
) {
    dyload_lib().zsymv_.unwrap()(uplo, n, alpha, a, lda, x, incx, beta, y, incy)
}

pub unsafe fn zlahrd_(
    n: *const lapack_int,
    k: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    y: *mut __LAPACK_double_complex,
    ldy: *const lapack_int,
) {
    dyload_lib().zlahrd_.unwrap()(n, k, nb, a, lda, tau, t, ldt, y, ldy)
}

pub unsafe fn zlasyf_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    w: *mut __LAPACK_double_complex,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlasyf_.unwrap()(uplo, n, nb, kb, a, lda, ipiv, w, ldw, info)
}

pub unsafe fn zlasyf_aa_(
    uplo: *const c_char,
    j1: *const lapack_int,
    m: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    h: *mut __LAPACK_double_complex,
    ldh: *const lapack_int,
    work: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlasyf_aa_.unwrap()(uplo, j1, m, nb, a, lda, ipiv, h, ldh, work)
}

pub unsafe fn zlasyf_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    w: *mut __LAPACK_double_complex,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlasyf_rook_.unwrap()(uplo, n, nb, kb, a, lda, ipiv, w, ldw, info)
}

pub unsafe fn zlatps_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    x: *mut __LAPACK_double_complex,
    scale: *mut f64,
    cnorm: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zlatps_.unwrap()(uplo, trans, diag, normin, n, ap, x, scale, cnorm, info)
}

pub unsafe fn zpbcon_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zpbcon_.unwrap()(uplo, n, kd, ab, ldab, anorm, rcond, work, rwork, info)
}

pub unsafe fn zsytrs_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytrs_3_.unwrap()(uplo, n, nrhs, a, lda, e, ipiv, b, ldb, info)
}

pub unsafe fn zsycon_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zsycon_3_.unwrap()(uplo, n, a, lda, e, ipiv, anorm, rcond, work, info)
}

pub unsafe fn zsytrs2_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zsytrs2_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, info)
}

pub unsafe fn ztrcon_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().ztrcon_.unwrap()(norm, uplo, diag, n, a, lda, rcond, work, rwork, info)
}

pub unsafe fn cla_porcond_x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    x: *const __LAPACK_float_complex,
    info: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
) -> f32 {
    dyload_lib().cla_porcond_x_.unwrap()(uplo, n, a, lda, af, ldaf, x, info, work, rwork)
}

pub unsafe fn zla_porcond_x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    x: *const __LAPACK_double_complex,
    info: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
) -> f64 {
    dyload_lib().zla_porcond_x_.unwrap()(uplo, n, a, lda, af, ldaf, x, info, work, rwork)
}

pub unsafe fn cgbtrs_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgbtrs_.unwrap()(trans, n, kl, ku, nrhs, ab, ldab, ipiv, b, ldb, info)
}

pub unsafe fn cgebrd_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    tauq: *mut __LAPACK_float_complex,
    taup: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgebrd_.unwrap()(m, n, a, lda, d, e, tauq, taup, work, lwork, info)
}

pub unsafe fn clatrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    scale: *mut f32,
    cnorm: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().clatrs_.unwrap()(uplo, trans, diag, normin, n, a, lda, x, scale, cnorm, info)
}

pub unsafe fn cggbak_(
    job: *const c_char,
    side: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    lscale: *const f32,
    rscale: *const f32,
    m: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cggbak_.unwrap()(job, side, n, ilo, ihi, lscale, rscale, m, v, ldv, info)
}

pub unsafe fn claswlq_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().claswlq_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn cgels_(
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgels_.unwrap()(trans, m, n, nrhs, a, lda, b, ldb, work, lwork, info)
}

pub unsafe fn cgelst_(
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgelst_.unwrap()(trans, m, n, nrhs, a, lda, b, ldb, work, lwork, info)
}

pub unsafe fn clatsqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clatsqr_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn cla_geamv_(
    trans: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f32,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    x: *const __LAPACK_float_complex,
    incx: *const lapack_int,
    beta: *const f32,
    y: *mut f32,
    incy: *const lapack_int,
) {
    dyload_lib().cla_geamv_.unwrap()(trans, m, n, alpha, a, lda, x, incx, beta, y, incy)
}

pub unsafe fn cgetsls_(
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgetsls_.unwrap()(trans, m, n, nrhs, a, lda, b, ldb, work, lwork, info)
}

pub unsafe fn cungtsqr_row_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *const __LAPACK_float_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cungtsqr_row_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn cgttrs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const __LAPACK_float_complex,
    d: *const __LAPACK_float_complex,
    du: *const __LAPACK_float_complex,
    du2: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgttrs_.unwrap()(trans, n, nrhs, dl, d, du, du2, ipiv, b, ldb, info)
}

pub unsafe fn cgtcon_(
    norm: *const c_char,
    n: *const lapack_int,
    dl: *const __LAPACK_float_complex,
    d: *const __LAPACK_float_complex,
    du: *const __LAPACK_float_complex,
    du2: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cgtcon_.unwrap()(norm, n, dl, d, du, du2, ipiv, anorm, rcond, work, info)
}

pub unsafe fn chetrd_he2hb_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrd_he2hb_.unwrap()(uplo, n, kd, a, lda, ab, ldab, tau, work, lwork, info)
}

pub unsafe fn claed0_(
    qsiz: *const lapack_int,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    qstore: *mut __LAPACK_float_complex,
    ldqs: *const lapack_int,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().claed0_.unwrap()(qsiz, n, d, e, q, ldq, qstore, ldqs, rwork, iwork, info)
}

pub unsafe fn sstedc_(
    compz: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sstedc_.unwrap()(compz, n, d, e, z, ldz, work, lwork, iwork, liwork, info)
}

pub unsafe fn slarrc_(
    jobt: *const c_char,
    n: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    d: *const f32,
    e: *const f32,
    pivmin: *const f32,
    eigcnt: *mut lapack_int,
    lcnt: *mut lapack_int,
    rcnt: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slarrc_.unwrap()(jobt, n, vl, vu, d, e, pivmin, eigcnt, lcnt, rcnt, info)
}

pub unsafe fn slarrk_(
    n: *const lapack_int,
    iw: *const lapack_int,
    gl: *const f32,
    gu: *const f32,
    d: *const f32,
    e2: *const f32,
    pivmin: *const f32,
    reltol: *const f32,
    w: *mut f32,
    werr: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slarrk_.unwrap()(n, iw, gl, gu, d, e2, pivmin, reltol, w, werr, info)
}

pub unsafe fn chesv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chesv_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn chetrs_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrs_aa_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn chesv_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chesv_aa_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn chetrf_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tb: *mut __LAPACK_float_complex,
    ltb: *const lapack_int,
    ipiv: *mut lapack_int,
    ipiv2: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrf_aa_2stage_.unwrap()(
        uplo, n, a, lda, tb, ltb, ipiv, ipiv2, work, lwork, info,
    )
}

pub unsafe fn clahef_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    w: *mut __LAPACK_float_complex,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clahef_rk_.unwrap()(uplo, n, nb, kb, a, lda, e, ipiv, w, ldw, info)
}

pub unsafe fn chesv_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chesv_rook_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn cupmtr_(
    side: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cupmtr_.unwrap()(side, uplo, trans, m, n, ap, tau, c, ldc, work, info)
}

pub unsafe fn clasyf_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    w: *mut __LAPACK_float_complex,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clasyf_rk_.unwrap()(uplo, n, nb, kb, a, lda, e, ipiv, w, ldw, info)
}

pub unsafe fn ctfsm_(
    transr: *const c_char,
    side: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    alpha: *const __LAPACK_float_complex,
    a: *const __LAPACK_float_complex,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
) {
    dyload_lib().ctfsm_.unwrap()(transr, side, uplo, trans, diag, m, n, alpha, a, b, ldb)
}

pub unsafe fn csysv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csysv_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn csytrs_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytrs_aa_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn csysv_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csysv_aa_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn csytrf_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tb: *mut __LAPACK_float_complex,
    ltb: *const lapack_int,
    ipiv: *mut lapack_int,
    ipiv2: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytrf_aa_2stage_.unwrap()(
        uplo, n, a, lda, tb, ltb, ipiv, ipiv2, work, lwork, info,
    )
}

pub unsafe fn csysv_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csysv_rook_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn ctbcon_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ctbcon_.unwrap()(norm, uplo, diag, n, kd, ab, ldab, rcond, work, rwork, info)
}

pub unsafe fn ctbtrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctbtrs_.unwrap()(uplo, trans, diag, n, kd, nrhs, ab, ldab, b, ldb, info)
}

pub unsafe fn cungtsqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *const __LAPACK_float_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cungtsqr_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn dgbtrs_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgbtrs_.unwrap()(trans, n, kl, ku, nrhs, ab, ldab, ipiv, b, ldb, info)
}

pub unsafe fn dgebrd_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    tauq: *mut f64,
    taup: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgebrd_.unwrap()(m, n, a, lda, d, e, tauq, taup, work, lwork, info)
}

pub unsafe fn dlatrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    x: *mut f64,
    scale: *mut f64,
    cnorm: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlatrs_.unwrap()(uplo, trans, diag, normin, n, a, lda, x, scale, cnorm, info)
}

pub unsafe fn dlaexc_(
    wantq: *const lapack_int,
    n: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    j1: *const lapack_int,
    n1: *const lapack_int,
    n2: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlaexc_.unwrap()(wantq, n, t, ldt, q, ldq, j1, n1, n2, work, info)
}

pub unsafe fn dlaqtr_(
    ltran: *const lapack_int,
    lreal: *const lapack_int,
    n: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    b: *const f64,
    w: *const f64,
    scale: *mut f64,
    x: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlaqtr_.unwrap()(ltran, lreal, n, t, ldt, b, w, scale, x, work, info)
}

pub unsafe fn dggbak_(
    job: *const c_char,
    side: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    lscale: *const f64,
    rscale: *const f64,
    m: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dggbak_.unwrap()(job, side, n, ilo, ihi, lscale, rscale, m, v, ldv, info)
}

pub unsafe fn dlaswlq_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaswlq_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn dgels_(
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgels_.unwrap()(trans, m, n, nrhs, a, lda, b, ldb, work, lwork, info)
}

pub unsafe fn dgelst_(
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgelst_.unwrap()(trans, m, n, nrhs, a, lda, b, ldb, work, lwork, info)
}

pub unsafe fn dlatsqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlatsqr_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn dla_geamv_(
    trans: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f64,
    a: *const f64,
    lda: *const lapack_int,
    x: *const f64,
    incx: *const lapack_int,
    beta: *const f64,
    y: *mut f64,
    incy: *const lapack_int,
) {
    dyload_lib().dla_geamv_.unwrap()(trans, m, n, alpha, a, lda, x, incx, beta, y, incy)
}

pub unsafe fn dgetsls_(
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgetsls_.unwrap()(trans, m, n, nrhs, a, lda, b, ldb, work, lwork, info)
}

pub unsafe fn dorgtsqr_row_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorgtsqr_row_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn dlagv2_(
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    csl: *mut f64,
    snl: *mut f64,
    csr: *mut f64,
    snr: *mut f64,
) {
    dyload_lib().dlagv2_.unwrap()(a, lda, b, ldb, alphar, alphai, beta, csl, snl, csr, snr)
}

pub unsafe fn dgttrs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    du2: *const f64,
    ipiv: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgttrs_.unwrap()(trans, n, nrhs, dl, d, du, du2, ipiv, b, ldb, info)
}

pub unsafe fn dlarrc_(
    jobt: *const c_char,
    n: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    d: *const f64,
    e: *const f64,
    pivmin: *const f64,
    eigcnt: *mut lapack_int,
    lcnt: *mut lapack_int,
    rcnt: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlarrc_.unwrap()(jobt, n, vl, vu, d, e, pivmin, eigcnt, lcnt, rcnt, info)
}

pub unsafe fn dlarrk_(
    n: *const lapack_int,
    iw: *const lapack_int,
    gl: *const f64,
    gu: *const f64,
    d: *const f64,
    e2: *const f64,
    pivmin: *const f64,
    reltol: *const f64,
    w: *mut f64,
    werr: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlarrk_.unwrap()(n, iw, gl, gu, d, e2, pivmin, reltol, w, werr, info)
}

pub unsafe fn dlasyf_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    e: *mut f64,
    ipiv: *mut lapack_int,
    w: *mut f64,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlasyf_rk_.unwrap()(uplo, n, nb, kb, a, lda, e, ipiv, w, ldw, info)
}

pub unsafe fn dopmtr_(
    side: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    ap: *mut f64,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dopmtr_.unwrap()(side, uplo, trans, m, n, ap, tau, c, ldc, work, info)
}

pub unsafe fn dorgtsqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorgtsqr_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn dtfsm_(
    transr: *const c_char,
    side: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f64,
    a: *const f64,
    b: *mut f64,
    ldb: *const lapack_int,
) {
    dyload_lib().dtfsm_.unwrap()(transr, side, uplo, trans, diag, m, n, alpha, a, b, ldb)
}

pub unsafe fn dsbev_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsbev_.unwrap()(jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, info)
}

pub unsafe fn dstedc_(
    compz: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dstedc_.unwrap()(compz, n, d, e, z, ldz, work, lwork, iwork, liwork, info)
}

pub unsafe fn dspgv_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    bp: *mut f64,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dspgv_.unwrap()(itype, jobz, uplo, n, ap, bp, w, z, ldz, work, info)
}

pub unsafe fn dstevd_(
    jobz: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dstevd_.unwrap()(jobz, n, d, e, z, ldz, work, lwork, iwork, liwork, info)
}

pub unsafe fn dsycon_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    e: *const f64,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsycon_3_.unwrap()(uplo, n, a, lda, e, ipiv, anorm, rcond, work, iwork, info)
}

pub unsafe fn dsytrd_sy2sb_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrd_sy2sb_.unwrap()(uplo, n, kd, a, lda, ab, ldab, tau, work, lwork, info)
}

pub unsafe fn dsyevd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    w: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsyevd_.unwrap()(jobz, uplo, n, a, lda, w, work, lwork, iwork, liwork, info)
}

pub unsafe fn dsyevd_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    w: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsyevd_2stage_.unwrap()(jobz, uplo, n, a, lda, w, work, lwork, iwork, liwork, info)
}

pub unsafe fn dsysv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsysv_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn dsytrs_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrs_aa_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn dsysv_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsysv_aa_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn dsytrf_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tb: *mut f64,
    ltb: *const lapack_int,
    ipiv: *mut lapack_int,
    ipiv2: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrf_aa_2stage_.unwrap()(
        uplo, n, a, lda, tb, ltb, ipiv, ipiv2, work, lwork, info,
    )
}

pub unsafe fn dsysv_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsysv_rook_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn dtbcon_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtbcon_.unwrap()(norm, uplo, diag, n, kd, ab, ldab, rcond, work, iwork, info)
}

pub unsafe fn dtbtrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtbtrs_.unwrap()(uplo, trans, diag, n, kd, nrhs, ab, ldab, b, ldb, info)
}

pub unsafe fn sgbtrs_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgbtrs_.unwrap()(trans, n, kl, ku, nrhs, ab, ldab, ipiv, b, ldb, info)
}

pub unsafe fn sgebrd_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    tauq: *mut f32,
    taup: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgebrd_.unwrap()(m, n, a, lda, d, e, tauq, taup, work, lwork, info)
}

pub unsafe fn slatrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    x: *mut f32,
    scale: *mut f32,
    cnorm: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slatrs_.unwrap()(uplo, trans, diag, normin, n, a, lda, x, scale, cnorm, info)
}

pub unsafe fn slaexc_(
    wantq: *const lapack_int,
    n: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    j1: *const lapack_int,
    n1: *const lapack_int,
    n2: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slaexc_.unwrap()(wantq, n, t, ldt, q, ldq, j1, n1, n2, work, info)
}

pub unsafe fn slaqtr_(
    ltran: *const lapack_int,
    lreal: *const lapack_int,
    n: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    b: *const f32,
    w: *const f32,
    scale: *mut f32,
    x: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slaqtr_.unwrap()(ltran, lreal, n, t, ldt, b, w, scale, x, work, info)
}

pub unsafe fn sggbak_(
    job: *const c_char,
    side: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    lscale: *const f32,
    rscale: *const f32,
    m: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sggbak_.unwrap()(job, side, n, ilo, ihi, lscale, rscale, m, v, ldv, info)
}

pub unsafe fn slaswlq_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaswlq_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn sgels_(
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgels_.unwrap()(trans, m, n, nrhs, a, lda, b, ldb, work, lwork, info)
}

pub unsafe fn sgelst_(
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgelst_.unwrap()(trans, m, n, nrhs, a, lda, b, ldb, work, lwork, info)
}

pub unsafe fn slatsqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slatsqr_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn sla_geamv_(
    trans: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f32,
    a: *const f32,
    lda: *const lapack_int,
    x: *const f32,
    incx: *const lapack_int,
    beta: *const f32,
    y: *mut f32,
    incy: *const lapack_int,
) {
    dyload_lib().sla_geamv_.unwrap()(trans, m, n, alpha, a, lda, x, incx, beta, y, incy)
}

pub unsafe fn sgetsls_(
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgetsls_.unwrap()(trans, m, n, nrhs, a, lda, b, ldb, work, lwork, info)
}

pub unsafe fn sorgtsqr_row_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorgtsqr_row_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn slagv2_(
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    csl: *mut f32,
    snl: *mut f32,
    csr: *mut f32,
    snr: *mut f32,
) {
    dyload_lib().slagv2_.unwrap()(a, lda, b, ldb, alphar, alphai, beta, csl, snl, csr, snr)
}

pub unsafe fn sgttrs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    du2: *const f32,
    ipiv: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgttrs_.unwrap()(trans, n, nrhs, dl, d, du, du2, ipiv, b, ldb, info)
}

pub unsafe fn slasyf_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    e: *mut f32,
    ipiv: *mut lapack_int,
    w: *mut f32,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slasyf_rk_.unwrap()(uplo, n, nb, kb, a, lda, e, ipiv, w, ldw, info)
}

pub unsafe fn sopmtr_(
    side: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    ap: *mut f32,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sopmtr_.unwrap()(side, uplo, trans, m, n, ap, tau, c, ldc, work, info)
}

pub unsafe fn sorgtsqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorgtsqr_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn stfsm_(
    transr: *const c_char,
    side: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f32,
    a: *const f32,
    b: *mut f32,
    ldb: *const lapack_int,
) {
    dyload_lib().stfsm_.unwrap()(transr, side, uplo, trans, diag, m, n, alpha, a, b, ldb)
}

pub unsafe fn ssbev_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssbev_.unwrap()(jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, info)
}

pub unsafe fn sspgv_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    bp: *mut f32,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sspgv_.unwrap()(itype, jobz, uplo, n, ap, bp, w, z, ldz, work, info)
}

pub unsafe fn sstevd_(
    jobz: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sstevd_.unwrap()(jobz, n, d, e, z, ldz, work, lwork, iwork, liwork, info)
}

pub unsafe fn ssycon_3_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    e: *const f32,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssycon_3_.unwrap()(uplo, n, a, lda, e, ipiv, anorm, rcond, work, iwork, info)
}

pub unsafe fn ssytrd_sy2sb_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrd_sy2sb_.unwrap()(uplo, n, kd, a, lda, ab, ldab, tau, work, lwork, info)
}

pub unsafe fn ssyevd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    w: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssyevd_.unwrap()(jobz, uplo, n, a, lda, w, work, lwork, iwork, liwork, info)
}

pub unsafe fn ssyevd_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    w: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssyevd_2stage_.unwrap()(jobz, uplo, n, a, lda, w, work, lwork, iwork, liwork, info)
}

pub unsafe fn ssysv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssysv_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn ssytrs_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrs_aa_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn ssysv_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssysv_aa_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn ssytrf_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tb: *mut f32,
    ltb: *const lapack_int,
    ipiv: *mut lapack_int,
    ipiv2: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrf_aa_2stage_.unwrap()(
        uplo, n, a, lda, tb, ltb, ipiv, ipiv2, work, lwork, info,
    )
}

pub unsafe fn ssysv_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssysv_rook_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn stbcon_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stbcon_.unwrap()(norm, uplo, diag, n, kd, ab, ldab, rcond, work, iwork, info)
}

pub unsafe fn stbtrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stbtrs_.unwrap()(uplo, trans, diag, n, kd, nrhs, ab, ldab, b, ldb, info)
}

pub unsafe fn zgbtrs_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgbtrs_.unwrap()(trans, n, kl, ku, nrhs, ab, ldab, ipiv, b, ldb, info)
}

pub unsafe fn zgebrd_(
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    tauq: *mut __LAPACK_double_complex,
    taup: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgebrd_.unwrap()(m, n, a, lda, d, e, tauq, taup, work, lwork, info)
}

pub unsafe fn zlatrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    scale: *mut f64,
    cnorm: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zlatrs_.unwrap()(uplo, trans, diag, normin, n, a, lda, x, scale, cnorm, info)
}

pub unsafe fn zggbak_(
    job: *const c_char,
    side: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    lscale: *const f64,
    rscale: *const f64,
    m: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zggbak_.unwrap()(job, side, n, ilo, ihi, lscale, rscale, m, v, ldv, info)
}

pub unsafe fn zlaswlq_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlaswlq_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn zgels_(
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgels_.unwrap()(trans, m, n, nrhs, a, lda, b, ldb, work, lwork, info)
}

pub unsafe fn zgelst_(
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgelst_.unwrap()(trans, m, n, nrhs, a, lda, b, ldb, work, lwork, info)
}

pub unsafe fn zlatsqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlatsqr_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn zla_geamv_(
    trans: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    alpha: *const f64,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    x: *const __LAPACK_double_complex,
    incx: *const lapack_int,
    beta: *const f64,
    y: *mut f64,
    incy: *const lapack_int,
) {
    dyload_lib().zla_geamv_.unwrap()(trans, m, n, alpha, a, lda, x, incx, beta, y, incy)
}

pub unsafe fn zgetsls_(
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgetsls_.unwrap()(trans, m, n, nrhs, a, lda, b, ldb, work, lwork, info)
}

pub unsafe fn zungtsqr_row_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *const __LAPACK_double_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zungtsqr_row_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn zgttrs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const __LAPACK_double_complex,
    d: *const __LAPACK_double_complex,
    du: *const __LAPACK_double_complex,
    du2: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgttrs_.unwrap()(trans, n, nrhs, dl, d, du, du2, ipiv, b, ldb, info)
}

pub unsafe fn zgtcon_(
    norm: *const c_char,
    n: *const lapack_int,
    dl: *const __LAPACK_double_complex,
    d: *const __LAPACK_double_complex,
    du: *const __LAPACK_double_complex,
    du2: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zgtcon_.unwrap()(norm, n, dl, d, du, du2, ipiv, anorm, rcond, work, info)
}

pub unsafe fn zhetrd_he2hb_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrd_he2hb_.unwrap()(uplo, n, kd, a, lda, ab, ldab, tau, work, lwork, info)
}

pub unsafe fn zlaed0_(
    qsiz: *const lapack_int,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    qstore: *mut __LAPACK_double_complex,
    ldqs: *const lapack_int,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlaed0_.unwrap()(qsiz, n, d, e, q, ldq, qstore, ldqs, rwork, iwork, info)
}

pub unsafe fn zhesv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhesv_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn zhetrs_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrs_aa_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn zhesv_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhesv_aa_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn zhetrf_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tb: *mut __LAPACK_double_complex,
    ltb: *const lapack_int,
    ipiv: *mut lapack_int,
    ipiv2: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrf_aa_2stage_.unwrap()(
        uplo, n, a, lda, tb, ltb, ipiv, ipiv2, work, lwork, info,
    )
}

pub unsafe fn zlahef_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    w: *mut __LAPACK_double_complex,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlahef_rk_.unwrap()(uplo, n, nb, kb, a, lda, e, ipiv, w, ldw, info)
}

pub unsafe fn zhesv_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhesv_rook_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn zupmtr_(
    side: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zupmtr_.unwrap()(side, uplo, trans, m, n, ap, tau, c, ldc, work, info)
}

pub unsafe fn zlasyf_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    w: *mut __LAPACK_double_complex,
    ldw: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlasyf_rk_.unwrap()(uplo, n, nb, kb, a, lda, e, ipiv, w, ldw, info)
}

pub unsafe fn ztfsm_(
    transr: *const c_char,
    side: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    alpha: *const __LAPACK_double_complex,
    a: *const __LAPACK_double_complex,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
) {
    dyload_lib().ztfsm_.unwrap()(transr, side, uplo, trans, diag, m, n, alpha, a, b, ldb)
}

pub unsafe fn zsysv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsysv_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn zsytrs_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytrs_aa_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn zsysv_aa_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsysv_aa_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn zsytrf_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tb: *mut __LAPACK_double_complex,
    ltb: *const lapack_int,
    ipiv: *mut lapack_int,
    ipiv2: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytrf_aa_2stage_.unwrap()(
        uplo, n, a, lda, tb, ltb, ipiv, ipiv2, work, lwork, info,
    )
}

pub unsafe fn zsysv_rook_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsysv_rook_.unwrap()(uplo, n, nrhs, a, lda, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn ztbcon_(
    norm: *const c_char,
    uplo: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().ztbcon_.unwrap()(norm, uplo, diag, n, kd, ab, ldab, rcond, work, rwork, info)
}

pub unsafe fn ztbtrs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztbtrs_.unwrap()(uplo, trans, diag, n, kd, nrhs, ab, ldab, b, ldb, info)
}

pub unsafe fn zungtsqr_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *const __LAPACK_double_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zungtsqr_.unwrap()(m, n, mb, nb, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn cla_gercond_x_(
    trans: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    x: *const __LAPACK_float_complex,
    info: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
) -> f32 {
    dyload_lib().cla_gercond_x_.unwrap()(trans, n, a, lda, af, ldaf, ipiv, x, info, work, rwork)
}

pub unsafe fn cla_hercond_x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    x: *const __LAPACK_float_complex,
    info: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
) -> f32 {
    dyload_lib().cla_hercond_x_.unwrap()(uplo, n, a, lda, af, ldaf, ipiv, x, info, work, rwork)
}

pub unsafe fn cla_porcond_c_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    c: *const f32,
    capply: *const lapack_int,
    info: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
) -> f32 {
    dyload_lib().cla_porcond_c_.unwrap()(uplo, n, a, lda, af, ldaf, c, capply, info, work, rwork)
}

pub unsafe fn cla_syrcond_x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    x: *const __LAPACK_float_complex,
    info: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
) -> f32 {
    dyload_lib().cla_syrcond_x_.unwrap()(uplo, n, a, lda, af, ldaf, ipiv, x, info, work, rwork)
}

pub unsafe fn sla_porcond_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    af: *const f32,
    ldaf: *const lapack_int,
    cmode: *const lapack_int,
    c: *const f32,
    info: *mut lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
) -> f32 {
    dyload_lib().sla_porcond_.unwrap()(uplo, n, a, lda, af, ldaf, cmode, c, info, work, iwork)
}

pub unsafe fn dla_porcond_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    af: *const f64,
    ldaf: *const lapack_int,
    cmode: *const lapack_int,
    c: *const f64,
    info: *mut lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
) -> f64 {
    dyload_lib().dla_porcond_.unwrap()(uplo, n, a, lda, af, ldaf, cmode, c, info, work, iwork)
}

pub unsafe fn zla_gercond_x_(
    trans: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    x: *const __LAPACK_double_complex,
    info: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
) -> f64 {
    dyload_lib().zla_gercond_x_.unwrap()(trans, n, a, lda, af, ldaf, ipiv, x, info, work, rwork)
}

pub unsafe fn zla_hercond_x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    x: *const __LAPACK_double_complex,
    info: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
) -> f64 {
    dyload_lib().zla_hercond_x_.unwrap()(uplo, n, a, lda, af, ldaf, ipiv, x, info, work, rwork)
}

pub unsafe fn zla_porcond_c_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    c: *const f64,
    capply: *const lapack_int,
    info: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
) -> f64 {
    dyload_lib().zla_porcond_c_.unwrap()(uplo, n, a, lda, af, ldaf, c, capply, info, work, rwork)
}

pub unsafe fn zla_syrcond_x_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    x: *const __LAPACK_double_complex,
    info: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
) -> f64 {
    dyload_lib().zla_syrcond_x_.unwrap()(uplo, n, a, lda, af, ldaf, ipiv, x, info, work, rwork)
}

pub unsafe fn clatbs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    scale: *mut f32,
    cnorm: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().clatbs_.unwrap()(uplo, trans, diag, normin, n, kd, ab, ldab, x, scale, cnorm, info)
}

pub unsafe fn cgbcon_(
    norm: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgbcon_.unwrap()(norm, n, kl, ku, ab, ldab, ipiv, anorm, rcond, work, rwork, info)
}

pub unsafe fn cgbequ_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    r: *mut f32,
    c: *mut f32,
    rowcnd: *mut f32,
    colcnd: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgbequ_.unwrap()(m, n, kl, ku, ab, ldab, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn cgbequb_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    r: *mut f32,
    c: *mut f32,
    rowcnd: *mut f32,
    colcnd: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgbequb_.unwrap()(m, n, kl, ku, ab, ldab, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn claqgb_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    r: *const f32,
    c: *const f32,
    rowcnd: *const f32,
    colcnd: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().claqgb_.unwrap()(m, n, kl, ku, ab, ldab, r, c, rowcnd, colcnd, amax, equed)
}

pub unsafe fn cunm2r_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cunm2r_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn cggbal_(
    job: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    lscale: *mut f32,
    rscale: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cggbal_.unwrap()(job, n, a, lda, b, ldb, ilo, ihi, lscale, rscale, work, info)
}

pub unsafe fn cunml2_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cunml2_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn ctplqt_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    mb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ctplqt_.unwrap()(m, n, l, mb, a, lda, b, ldb, t, ldt, work, info)
}

pub unsafe fn slasd8_(
    icompq: *const lapack_int,
    k: *const lapack_int,
    d: *mut f32,
    z: *mut f32,
    vf: *mut f32,
    vl: *mut f32,
    difl: *mut f32,
    difr: *mut f32,
    lddifr: *const lapack_int,
    dsigma: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slasd8_.unwrap()(icompq, k, d, z, vf, vl, difl, difr, lddifr, dsigma, work, info)
}

pub unsafe fn ctpqrt_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ctpqrt_.unwrap()(m, n, l, nb, a, lda, b, ldb, t, ldt, work, info)
}

pub unsafe fn slasd0_(
    n: *const lapack_int,
    sqre: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    vt: *mut f32,
    ldvt: *const lapack_int,
    smlsiz: *const lapack_int,
    iwork: *mut lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slasd0_.unwrap()(n, sqre, d, e, u, ldu, vt, ldvt, smlsiz, iwork, work, info)
}

pub unsafe fn clarfb_gett_(
    ident: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    t: *const __LAPACK_float_complex,
    ldt: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    ldwork: *const lapack_int,
) {
    dyload_lib().clarfb_gett_.unwrap()(ident, m, n, k, t, ldt, a, lda, b, ldb, work, ldwork)
}

pub unsafe fn cgetsqrhrt_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb1: *const lapack_int,
    nb1: *const lapack_int,
    nb2: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgetsqrhrt_.unwrap()(m, n, mb1, nb1, nb2, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn cggqrf_(
    n: *const lapack_int,
    m: *const lapack_int,
    p: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    taua: *mut __LAPACK_float_complex,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    taub: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cggqrf_.unwrap()(n, m, p, a, lda, taua, b, ldb, taub, work, lwork, info)
}

pub unsafe fn cunmr2_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cunmr2_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn cggrqf_(
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    taua: *mut __LAPACK_float_complex,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    taub: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cggrqf_.unwrap()(m, p, n, a, lda, taua, b, ldb, taub, work, lwork, info)
}

pub unsafe fn clagtm_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    alpha: *const f32,
    dl: *const __LAPACK_float_complex,
    d: *const __LAPACK_float_complex,
    du: *const __LAPACK_float_complex,
    x: *const __LAPACK_float_complex,
    ldx: *const lapack_int,
    beta: *const f32,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
) {
    dyload_lib().clagtm_.unwrap()(trans, n, nrhs, alpha, dl, d, du, x, ldx, beta, b, ldb)
}

pub unsafe fn chbtrd_(
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().chbtrd_.unwrap()(vect, uplo, n, kd, ab, ldab, d, e, q, ldq, work, info)
}

pub unsafe fn chbev_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().chbev_.unwrap()(jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, rwork, info)
}

pub unsafe fn slaed0_(
    icompq: *const lapack_int,
    qsiz: *const lapack_int,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    qstore: *mut f32,
    ldqs: *const lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaed0_.unwrap()(icompq, qsiz, n, d, e, q, ldq, qstore, ldqs, work, iwork, info)
}

pub unsafe fn cunm2l_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cunm2l_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn chetrs_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    tb: *const __LAPACK_float_complex,
    ltb: *const lapack_int,
    ipiv: *const lapack_int,
    ipiv2: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrs_aa_2stage_.unwrap()(
        uplo, n, nrhs, a, lda, tb, ltb, ipiv, ipiv2, b, ldb, info,
    )
}

pub unsafe fn chesv_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chesv_rk_.unwrap()(uplo, n, nrhs, a, lda, e, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn chpgv_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    bp: *mut __LAPACK_float_complex,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().chpgv_.unwrap()(itype, jobz, uplo, n, ap, bp, w, z, ldz, work, rwork, info)
}

pub unsafe fn csytrs_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    tb: *const __LAPACK_float_complex,
    ltb: *const lapack_int,
    ipiv: *const lapack_int,
    ipiv2: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csytrs_aa_2stage_.unwrap()(
        uplo, n, nrhs, a, lda, tb, ltb, ipiv, ipiv2, b, ldb, info,
    )
}

pub unsafe fn csysv_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csysv_rk_.unwrap()(uplo, n, nrhs, a, lda, e, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn dlasd0_(
    n: *const lapack_int,
    sqre: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    vt: *mut f64,
    ldvt: *const lapack_int,
    smlsiz: *const lapack_int,
    iwork: *mut lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlasd0_.unwrap()(n, sqre, d, e, u, ldu, vt, ldvt, smlsiz, iwork, work, info)
}

pub unsafe fn dlasd8_(
    icompq: *const lapack_int,
    k: *const lapack_int,
    d: *mut f64,
    z: *mut f64,
    vf: *mut f64,
    vl: *mut f64,
    difl: *mut f64,
    difr: *mut f64,
    lddifr: *const lapack_int,
    dsigma: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlasd8_.unwrap()(icompq, k, d, z, vf, vl, difl, difr, lddifr, dsigma, work, info)
}

pub unsafe fn dlatbs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    x: *mut f64,
    scale: *mut f64,
    cnorm: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlatbs_.unwrap()(uplo, trans, diag, normin, n, kd, ab, ldab, x, scale, cnorm, info)
}

pub unsafe fn dgbcon_(
    norm: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgbcon_.unwrap()(norm, n, kl, ku, ab, ldab, ipiv, anorm, rcond, work, iwork, info)
}

pub unsafe fn dgbequ_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    r: *mut f64,
    c: *mut f64,
    rowcnd: *mut f64,
    colcnd: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgbequ_.unwrap()(m, n, kl, ku, ab, ldab, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn dgbequb_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    r: *mut f64,
    c: *mut f64,
    rowcnd: *mut f64,
    colcnd: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgbequb_.unwrap()(m, n, kl, ku, ab, ldab, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn dlaqgb_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    r: *const f64,
    c: *const f64,
    rowcnd: *const f64,
    colcnd: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().dlaqgb_.unwrap()(m, n, kl, ku, ab, ldab, r, c, rowcnd, colcnd, amax, equed)
}

pub unsafe fn dorm2r_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dorm2r_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn dggbal_(
    job: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    lscale: *mut f64,
    rscale: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dggbal_.unwrap()(job, n, a, lda, b, ldb, ilo, ihi, lscale, rscale, work, info)
}

pub unsafe fn dorml2_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dorml2_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn dtplqt_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    mb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtplqt_.unwrap()(m, n, l, mb, a, lda, b, ldb, t, ldt, work, info)
}

pub unsafe fn dgelsx_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    jpvt: *mut lapack_int,
    rcond: *const f64,
    rank: *mut lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgelsx_.unwrap()(m, n, nrhs, a, lda, b, ldb, jpvt, rcond, rank, work, info)
}

pub unsafe fn dtpqrt_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtpqrt_.unwrap()(m, n, l, nb, a, lda, b, ldb, t, ldt, work, info)
}

pub unsafe fn dlarfb_gett_(
    ident: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    ldwork: *const lapack_int,
) {
    dyload_lib().dlarfb_gett_.unwrap()(ident, m, n, k, t, ldt, a, lda, b, ldb, work, ldwork)
}

pub unsafe fn dgetsqrhrt_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb1: *const lapack_int,
    nb1: *const lapack_int,
    nb2: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgetsqrhrt_.unwrap()(m, n, mb1, nb1, nb2, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn dormr2_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dormr2_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn dggqrf_(
    n: *const lapack_int,
    m: *const lapack_int,
    p: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    taua: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    taub: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dggqrf_.unwrap()(n, m, p, a, lda, taua, b, ldb, taub, work, lwork, info)
}

pub unsafe fn dggrqf_(
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    taua: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    taub: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dggrqf_.unwrap()(m, p, n, a, lda, taua, b, ldb, taub, work, lwork, info)
}

pub unsafe fn dgtcon_(
    norm: *const c_char,
    n: *const lapack_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    du2: *const f64,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgtcon_.unwrap()(norm, n, dl, d, du, du2, ipiv, anorm, rcond, work, iwork, info)
}

pub unsafe fn dlagtm_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    alpha: *const f64,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    x: *const f64,
    ldx: *const lapack_int,
    beta: *const f64,
    b: *mut f64,
    ldb: *const lapack_int,
) {
    dyload_lib().dlagtm_.unwrap()(trans, n, nrhs, alpha, dl, d, du, x, ldx, beta, b, ldb)
}

pub unsafe fn dlaed0_(
    icompq: *const lapack_int,
    qsiz: *const lapack_int,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    qstore: *mut f64,
    ldqs: *const lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaed0_.unwrap()(icompq, qsiz, n, d, e, q, ldq, qstore, ldqs, work, iwork, info)
}

pub unsafe fn dorm2l_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dorm2l_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn dsbtrd_(
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsbtrd_.unwrap()(vect, uplo, n, kd, ab, ldab, d, e, q, ldq, work, info)
}

pub unsafe fn dsbev_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsbev_2stage_.unwrap()(jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, lwork, info)
}

pub unsafe fn dspevd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dspevd_.unwrap()(jobz, uplo, n, ap, w, z, ldz, work, lwork, iwork, liwork, info)
}

pub unsafe fn dsygv_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    w: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsygv_.unwrap()(itype, jobz, uplo, n, a, lda, b, ldb, w, work, lwork, info)
}

pub unsafe fn dsygv_2stage_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    w: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsygv_2stage_.unwrap()(itype, jobz, uplo, n, a, lda, b, ldb, w, work, lwork, info)
}

pub unsafe fn dsytrs_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    tb: *const f64,
    ltb: *const lapack_int,
    ipiv: *const lapack_int,
    ipiv2: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrs_aa_2stage_.unwrap()(
        uplo, n, nrhs, a, lda, tb, ltb, ipiv, ipiv2, b, ldb, info,
    )
}

pub unsafe fn dsysv_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    e: *mut f64,
    ipiv: *mut lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsysv_rk_.unwrap()(uplo, n, nrhs, a, lda, e, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn slatbs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    x: *mut f32,
    scale: *mut f32,
    cnorm: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slatbs_.unwrap()(uplo, trans, diag, normin, n, kd, ab, ldab, x, scale, cnorm, info)
}

pub unsafe fn sgbcon_(
    norm: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgbcon_.unwrap()(norm, n, kl, ku, ab, ldab, ipiv, anorm, rcond, work, iwork, info)
}

pub unsafe fn sgbequ_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    r: *mut f32,
    c: *mut f32,
    rowcnd: *mut f32,
    colcnd: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgbequ_.unwrap()(m, n, kl, ku, ab, ldab, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn sgbequb_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    r: *mut f32,
    c: *mut f32,
    rowcnd: *mut f32,
    colcnd: *mut f32,
    amax: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgbequb_.unwrap()(m, n, kl, ku, ab, ldab, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn slaqgb_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    r: *const f32,
    c: *const f32,
    rowcnd: *const f32,
    colcnd: *const f32,
    amax: *const f32,
    equed: *mut c_char,
) {
    dyload_lib().slaqgb_.unwrap()(m, n, kl, ku, ab, ldab, r, c, rowcnd, colcnd, amax, equed)
}

pub unsafe fn sorm2r_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sorm2r_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn sggbal_(
    job: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    lscale: *mut f32,
    rscale: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sggbal_.unwrap()(job, n, a, lda, b, ldb, ilo, ihi, lscale, rscale, work, info)
}

pub unsafe fn sorml2_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sorml2_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn stplqt_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    mb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().stplqt_.unwrap()(m, n, l, mb, a, lda, b, ldb, t, ldt, work, info)
}

pub unsafe fn stpqrt_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().stpqrt_.unwrap()(m, n, l, nb, a, lda, b, ldb, t, ldt, work, info)
}

pub unsafe fn slarfb_gett_(
    ident: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    ldwork: *const lapack_int,
) {
    dyload_lib().slarfb_gett_.unwrap()(ident, m, n, k, t, ldt, a, lda, b, ldb, work, ldwork)
}

pub unsafe fn sgetsqrhrt_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb1: *const lapack_int,
    nb1: *const lapack_int,
    nb2: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgetsqrhrt_.unwrap()(m, n, mb1, nb1, nb2, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn sgelsx_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    jpvt: *mut lapack_int,
    rcond: *const f32,
    rank: *mut lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgelsx_.unwrap()(m, n, nrhs, a, lda, b, ldb, jpvt, rcond, rank, work, info)
}

pub unsafe fn sormr2_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sormr2_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn sggqrf_(
    n: *const lapack_int,
    m: *const lapack_int,
    p: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    taua: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    taub: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sggqrf_.unwrap()(n, m, p, a, lda, taua, b, ldb, taub, work, lwork, info)
}

pub unsafe fn sggrqf_(
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    taua: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    taub: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sggrqf_.unwrap()(m, p, n, a, lda, taua, b, ldb, taub, work, lwork, info)
}

pub unsafe fn sgtcon_(
    norm: *const c_char,
    n: *const lapack_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    du2: *const f32,
    ipiv: *const lapack_int,
    anorm: *const f32,
    rcond: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgtcon_.unwrap()(norm, n, dl, d, du, du2, ipiv, anorm, rcond, work, iwork, info)
}

pub unsafe fn slagtm_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    alpha: *const f32,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    x: *const f32,
    ldx: *const lapack_int,
    beta: *const f32,
    b: *mut f32,
    ldb: *const lapack_int,
) {
    dyload_lib().slagtm_.unwrap()(trans, n, nrhs, alpha, dl, d, du, x, ldx, beta, b, ldb)
}

pub unsafe fn sorm2l_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sorm2l_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn ssbtrd_(
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssbtrd_.unwrap()(vect, uplo, n, kd, ab, ldab, d, e, q, ldq, work, info)
}

pub unsafe fn ssbev_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssbev_2stage_.unwrap()(jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, lwork, info)
}

pub unsafe fn sspevd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sspevd_.unwrap()(jobz, uplo, n, ap, w, z, ldz, work, lwork, iwork, liwork, info)
}

pub unsafe fn ssygv_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    w: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssygv_.unwrap()(itype, jobz, uplo, n, a, lda, b, ldb, w, work, lwork, info)
}

pub unsafe fn ssygv_2stage_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    w: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssygv_2stage_.unwrap()(itype, jobz, uplo, n, a, lda, b, ldb, w, work, lwork, info)
}

pub unsafe fn ssytrs_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    tb: *const f32,
    ltb: *const lapack_int,
    ipiv: *const lapack_int,
    ipiv2: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrs_aa_2stage_.unwrap()(
        uplo, n, nrhs, a, lda, tb, ltb, ipiv, ipiv2, b, ldb, info,
    )
}

pub unsafe fn ssysv_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    e: *mut f32,
    ipiv: *mut lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssysv_rk_.unwrap()(uplo, n, nrhs, a, lda, e, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn zlatbs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    scale: *mut f64,
    cnorm: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zlatbs_.unwrap()(uplo, trans, diag, normin, n, kd, ab, ldab, x, scale, cnorm, info)
}

pub unsafe fn zgbcon_(
    norm: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    ipiv: *const lapack_int,
    anorm: *const f64,
    rcond: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgbcon_.unwrap()(norm, n, kl, ku, ab, ldab, ipiv, anorm, rcond, work, rwork, info)
}

pub unsafe fn zgbequ_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    r: *mut f64,
    c: *mut f64,
    rowcnd: *mut f64,
    colcnd: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgbequ_.unwrap()(m, n, kl, ku, ab, ldab, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn zgbequb_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    r: *mut f64,
    c: *mut f64,
    rowcnd: *mut f64,
    colcnd: *mut f64,
    amax: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgbequb_.unwrap()(m, n, kl, ku, ab, ldab, r, c, rowcnd, colcnd, amax, info)
}

pub unsafe fn zlaqgb_(
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    r: *const f64,
    c: *const f64,
    rowcnd: *const f64,
    colcnd: *const f64,
    amax: *const f64,
    equed: *mut c_char,
) {
    dyload_lib().zlaqgb_.unwrap()(m, n, kl, ku, ab, ldab, r, c, rowcnd, colcnd, amax, equed)
}

pub unsafe fn zunm2r_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zunm2r_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn zggbal_(
    job: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    lscale: *mut f64,
    rscale: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zggbal_.unwrap()(job, n, a, lda, b, ldb, ilo, ihi, lscale, rscale, work, info)
}

pub unsafe fn zunml2_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zunml2_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn ztplqt_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    mb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ztplqt_.unwrap()(m, n, l, mb, a, lda, b, ldb, t, ldt, work, info)
}

pub unsafe fn ztpqrt_(
    m: *const lapack_int,
    n: *const lapack_int,
    l: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ztpqrt_.unwrap()(m, n, l, nb, a, lda, b, ldb, t, ldt, work, info)
}

pub unsafe fn zlarfb_gett_(
    ident: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    t: *const __LAPACK_double_complex,
    ldt: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    ldwork: *const lapack_int,
) {
    dyload_lib().zlarfb_gett_.unwrap()(ident, m, n, k, t, ldt, a, lda, b, ldb, work, ldwork)
}

pub unsafe fn zgetsqrhrt_(
    m: *const lapack_int,
    n: *const lapack_int,
    mb1: *const lapack_int,
    nb1: *const lapack_int,
    nb2: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgetsqrhrt_.unwrap()(m, n, mb1, nb1, nb2, a, lda, t, ldt, work, lwork, info)
}

pub unsafe fn zggqrf_(
    n: *const lapack_int,
    m: *const lapack_int,
    p: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    taua: *mut __LAPACK_double_complex,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    taub: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zggqrf_.unwrap()(n, m, p, a, lda, taua, b, ldb, taub, work, lwork, info)
}

pub unsafe fn zunmr2_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zunmr2_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn zggrqf_(
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    taua: *mut __LAPACK_double_complex,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    taub: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zggrqf_.unwrap()(m, p, n, a, lda, taua, b, ldb, taub, work, lwork, info)
}

pub unsafe fn zlagtm_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    alpha: *const f64,
    dl: *const __LAPACK_double_complex,
    d: *const __LAPACK_double_complex,
    du: *const __LAPACK_double_complex,
    x: *const __LAPACK_double_complex,
    ldx: *const lapack_int,
    beta: *const f64,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
) {
    dyload_lib().zlagtm_.unwrap()(trans, n, nrhs, alpha, dl, d, du, x, ldx, beta, b, ldb)
}

pub unsafe fn zhbtrd_(
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zhbtrd_.unwrap()(vect, uplo, n, kd, ab, ldab, d, e, q, ldq, work, info)
}

pub unsafe fn zhbev_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zhbev_.unwrap()(jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, rwork, info)
}

pub unsafe fn zunm2l_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zunm2l_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn zhetrs_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    tb: *const __LAPACK_double_complex,
    ltb: *const lapack_int,
    ipiv: *const lapack_int,
    ipiv2: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrs_aa_2stage_.unwrap()(
        uplo, n, nrhs, a, lda, tb, ltb, ipiv, ipiv2, b, ldb, info,
    )
}

pub unsafe fn zhesv_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhesv_rk_.unwrap()(uplo, n, nrhs, a, lda, e, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn zhpgv_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    bp: *mut __LAPACK_double_complex,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zhpgv_.unwrap()(itype, jobz, uplo, n, ap, bp, w, z, ldz, work, rwork, info)
}

pub unsafe fn zsytrs_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    tb: *const __LAPACK_double_complex,
    ltb: *const lapack_int,
    ipiv: *const lapack_int,
    ipiv2: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsytrs_aa_2stage_.unwrap()(
        uplo, n, nrhs, a, lda, tb, ltb, ipiv, ipiv2, b, ldb, info,
    )
}

pub unsafe fn zsysv_rk_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    e: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsysv_rk_.unwrap()(uplo, n, nrhs, a, lda, e, ipiv, b, ldb, work, lwork, info)
}

pub unsafe fn cla_gercond_c_(
    trans: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    c: *const f32,
    capply: *const lapack_int,
    info: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
) -> f32 {
    dyload_lib().cla_gercond_c_.unwrap()(
        trans, n, a, lda, af, ldaf, ipiv, c, capply, info, work, rwork,
    )
}

pub unsafe fn cla_hercond_c_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    c: *const f32,
    capply: *const lapack_int,
    info: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
) -> f32 {
    dyload_lib().cla_hercond_c_.unwrap()(
        uplo, n, a, lda, af, ldaf, ipiv, c, capply, info, work, rwork,
    )
}

pub unsafe fn cla_syrcond_c_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    c: *const f32,
    capply: *const lapack_int,
    info: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
) -> f32 {
    dyload_lib().cla_syrcond_c_.unwrap()(
        uplo, n, a, lda, af, ldaf, ipiv, c, capply, info, work, rwork,
    )
}

pub unsafe fn sla_gercond_(
    trans: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    af: *const f32,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    cmode: *const lapack_int,
    c: *const f32,
    info: *mut lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
) -> f32 {
    dyload_lib().sla_gercond_.unwrap()(
        trans, n, a, lda, af, ldaf, ipiv, cmode, c, info, work, iwork,
    )
}

pub unsafe fn sla_syrcond_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    af: *const f32,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    cmode: *const lapack_int,
    c: *const f32,
    info: *mut lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
) -> f32 {
    dyload_lib().sla_syrcond_.unwrap()(uplo, n, a, lda, af, ldaf, ipiv, cmode, c, info, work, iwork)
}

pub unsafe fn dla_gercond_(
    trans: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    af: *const f64,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    cmode: *const lapack_int,
    c: *const f64,
    info: *mut lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
) -> f64 {
    dyload_lib().dla_gercond_.unwrap()(
        trans, n, a, lda, af, ldaf, ipiv, cmode, c, info, work, iwork,
    )
}

pub unsafe fn dla_syrcond_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    af: *const f64,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    cmode: *const lapack_int,
    c: *const f64,
    info: *mut lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
) -> f64 {
    dyload_lib().dla_syrcond_.unwrap()(uplo, n, a, lda, af, ldaf, ipiv, cmode, c, info, work, iwork)
}

pub unsafe fn zla_gercond_c_(
    trans: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    c: *const f64,
    capply: *const lapack_int,
    info: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
) -> f64 {
    dyload_lib().zla_gercond_c_.unwrap()(
        trans, n, a, lda, af, ldaf, ipiv, c, capply, info, work, rwork,
    )
}

pub unsafe fn zla_hercond_c_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    c: *const f64,
    capply: *const lapack_int,
    info: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
) -> f64 {
    dyload_lib().zla_hercond_c_.unwrap()(
        uplo, n, a, lda, af, ldaf, ipiv, c, capply, info, work, rwork,
    )
}

pub unsafe fn zla_syrcond_c_(
    uplo: *const c_char,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    c: *const f64,
    capply: *const lapack_int,
    info: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
) -> f64 {
    dyload_lib().zla_syrcond_c_.unwrap()(
        uplo, n, a, lda, af, ldaf, ipiv, c, capply, info, work, rwork,
    )
}

pub unsafe fn cla_gbamv_(
    trans: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    alpha: *const f32,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    x: *const __LAPACK_float_complex,
    incx: *const lapack_int,
    beta: *const f32,
    y: *mut f32,
    incy: *const lapack_int,
) {
    dyload_lib().cla_gbamv_.unwrap()(trans, m, n, kl, ku, alpha, ab, ldab, x, incx, beta, y, incy)
}

pub unsafe fn clabrd_(
    m: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    tauq: *mut __LAPACK_float_complex,
    taup: *mut __LAPACK_float_complex,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    y: *mut __LAPACK_float_complex,
    ldy: *const lapack_int,
) {
    dyload_lib().clabrd_.unwrap()(m, n, nb, a, lda, d, e, tauq, taup, x, ldx, y, ldy)
}

pub unsafe fn clahqr_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut __LAPACK_float_complex,
    ldh: *const lapack_int,
    w: *mut __LAPACK_float_complex,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clahqr_.unwrap()(wantt, wantz, n, ilo, ihi, h, ldh, w, iloz, ihiz, z, ldz, info)
}

pub unsafe fn cunmqr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunmqr_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn chseqr_(
    job: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut __LAPACK_float_complex,
    ldh: *const lapack_int,
    w: *mut __LAPACK_float_complex,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chseqr_.unwrap()(job, compz, n, ilo, ihi, h, ldh, w, z, ldz, work, lwork, info)
}

pub unsafe fn ctrsyl_(
    trana: *const c_char,
    tranb: *const c_char,
    isgn: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    scale: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ctrsyl_.unwrap()(trana, tranb, isgn, m, n, a, lda, b, ldb, c, ldc, scale, info)
}

pub unsafe fn cunmlq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunmlq_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn cgelsx_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    jpvt: *mut lapack_int,
    rcond: *const f32,
    rank: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgelsx_.unwrap()(m, n, nrhs, a, lda, b, ldb, jpvt, rcond, rank, work, rwork, info)
}

pub unsafe fn cunmr3_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cunmr3_.unwrap()(side, trans, m, n, k, l, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn sstein_(
    n: *const lapack_int,
    d: *const f32,
    e: *const f32,
    m: *const lapack_int,
    w: *const f32,
    iblock: *const lapack_int,
    isplit: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sstein_.unwrap()(n, d, e, m, w, iblock, isplit, z, ldz, work, iwork, ifail, info)
}

pub unsafe fn ctgex2_(
    wantq: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    j1: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctgex2_.unwrap()(wantq, wantz, n, a, lda, b, ldb, q, ldq, z, ldz, j1, info)
}

pub unsafe fn cunm22_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    n1: *const lapack_int,
    n2: *const lapack_int,
    q: *const __LAPACK_float_complex,
    ldq: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunm22_.unwrap()(side, trans, m, n, n1, n2, q, ldq, c, ldc, work, lwork, info)
}

pub unsafe fn cunmrq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunmrq_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn cggglm_(
    n: *const lapack_int,
    m: *const lapack_int,
    p: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    d: *mut __LAPACK_float_complex,
    x: *mut __LAPACK_float_complex,
    y: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cggglm_.unwrap()(n, m, p, a, lda, b, ldb, d, x, y, work, lwork, info)
}

pub unsafe fn cgglse_(
    m: *const lapack_int,
    n: *const lapack_int,
    p: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    d: *mut __LAPACK_float_complex,
    x: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgglse_.unwrap()(m, n, p, a, lda, b, ldb, c, d, x, work, lwork, info)
}

pub unsafe fn clags2_(
    upper: *const lapack_int,
    a1: *const f32,
    a2: *const __LAPACK_float_complex,
    a3: *const f32,
    b1: *const f32,
    b2: *const __LAPACK_float_complex,
    b3: *const f32,
    csu: *mut f32,
    snu: *mut __LAPACK_float_complex,
    csv: *mut f32,
    snv: *mut __LAPACK_float_complex,
    csq: *mut f32,
    snq: *mut __LAPACK_float_complex,
) {
    dyload_lib().clags2_.unwrap()(upper, a1, a2, a3, b1, b2, b3, csu, snu, csv, snv, csq, snq)
}

pub unsafe fn chetrd_2stage_(
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    tau: *mut __LAPACK_float_complex,
    hous2: *mut __LAPACK_float_complex,
    lhous2: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrd_2stage_.unwrap()(
        vect, uplo, n, a, lda, d, e, tau, hous2, lhous2, work, lwork, info,
    )
}

pub unsafe fn chbev_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().chbev_2stage_.unwrap()(
        jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, lwork, rwork, info,
    )
}

pub unsafe fn slaed9_(
    k: *const lapack_int,
    kstart: *const lapack_int,
    kstop: *const lapack_int,
    n: *const lapack_int,
    d: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    rho: *const f32,
    dlamda: *mut f32,
    w: *mut f32,
    s: *mut f32,
    lds: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaed9_.unwrap()(k, kstart, kstop, n, d, q, ldq, rho, dlamda, w, s, lds, info)
}

pub unsafe fn cstedc_(
    compz: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cstedc_.unwrap()(
        compz, n, d, e, z, ldz, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn cstein_(
    n: *const lapack_int,
    d: *const f32,
    e: *const f32,
    m: *const lapack_int,
    w: *const f32,
    iblock: *const lapack_int,
    isplit: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cstein_.unwrap()(n, d, e, m, w, iblock, isplit, z, ldz, work, iwork, ifail, info)
}

pub unsafe fn cunmql_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunmql_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn cunmtr_(
    side: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunmtr_.unwrap()(side, uplo, trans, m, n, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn cheevd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    w: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cheevd_.unwrap()(
        jobz, uplo, n, a, lda, w, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn cheevd_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    w: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cheevd_2stage_.unwrap()(
        jobz, uplo, n, a, lda, w, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn chegv_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    w: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().chegv_.unwrap()(itype, jobz, uplo, n, a, lda, b, ldb, w, work, lwork, rwork, info)
}

pub unsafe fn chegv_2stage_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    w: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().chegv_2stage_.unwrap()(
        itype, jobz, uplo, n, a, lda, b, ldb, w, work, lwork, rwork, info,
    )
}

pub unsafe fn claein_(
    rightv: *const lapack_int,
    noinit: *const lapack_int,
    n: *const lapack_int,
    h: *const __LAPACK_float_complex,
    ldh: *const lapack_int,
    w: *const __LAPACK_float_complex,
    v: *mut __LAPACK_float_complex,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    rwork: *mut f32,
    eps3: *const f32,
    smlnum: *const f32,
    info: *mut lapack_int,
) {
    dyload_lib().claein_.unwrap()(
        rightv, noinit, n, h, ldh, w, v, b, ldb, rwork, eps3, smlnum, info,
    )
}

pub unsafe fn dstein_(
    n: *const lapack_int,
    d: *const f64,
    e: *const f64,
    m: *const lapack_int,
    w: *const f64,
    iblock: *const lapack_int,
    isplit: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dstein_.unwrap()(n, d, e, m, w, iblock, isplit, z, ldz, work, iwork, ifail, info)
}

pub unsafe fn dla_gbamv_(
    trans: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    alpha: *const f64,
    ab: *const f64,
    ldab: *const lapack_int,
    x: *const f64,
    incx: *const lapack_int,
    beta: *const f64,
    y: *mut f64,
    incy: *const lapack_int,
) {
    dyload_lib().dla_gbamv_.unwrap()(trans, m, n, kl, ku, alpha, ab, ldab, x, incx, beta, y, incy)
}

pub unsafe fn dlabrd_(
    m: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    tauq: *mut f64,
    taup: *mut f64,
    x: *mut f64,
    ldx: *const lapack_int,
    y: *mut f64,
    ldy: *const lapack_int,
) {
    dyload_lib().dlabrd_.unwrap()(m, n, nb, a, lda, d, e, tauq, taup, x, ldx, y, ldy)
}

pub unsafe fn dormqr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dormqr_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn dtrsyl_(
    trana: *const c_char,
    tranb: *const c_char,
    isgn: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    scale: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtrsyl_.unwrap()(trana, tranb, isgn, m, n, a, lda, b, ldb, c, ldc, scale, info)
}

pub unsafe fn dormlq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dormlq_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn dlalsd_(
    uplo: *const c_char,
    smlsiz: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    rcond: *const f64,
    rank: *mut lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlalsd_.unwrap()(
        uplo, smlsiz, n, nrhs, d, e, b, ldb, rcond, rank, work, iwork, info,
    )
}

pub unsafe fn dgelss_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    s: *mut f64,
    rcond: *const f64,
    rank: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgelss_.unwrap()(m, n, nrhs, a, lda, b, ldb, s, rcond, rank, work, lwork, info)
}

pub unsafe fn dormr3_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dormr3_.unwrap()(side, trans, m, n, k, l, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn dgelsy_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    jpvt: *mut lapack_int,
    rcond: *const f64,
    rank: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgelsy_.unwrap()(m, n, nrhs, a, lda, b, ldb, jpvt, rcond, rank, work, lwork, info)
}

pub unsafe fn dorm22_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    n1: *const lapack_int,
    n2: *const lapack_int,
    q: *const f64,
    ldq: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorm22_.unwrap()(side, trans, m, n, n1, n2, q, ldq, c, ldc, work, lwork, info)
}

pub unsafe fn dormrq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dormrq_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn dggglm_(
    n: *const lapack_int,
    m: *const lapack_int,
    p: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    d: *mut f64,
    x: *mut f64,
    y: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dggglm_.unwrap()(n, m, p, a, lda, b, ldb, d, x, y, work, lwork, info)
}

pub unsafe fn dgglse_(
    m: *const lapack_int,
    n: *const lapack_int,
    p: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    c: *mut f64,
    d: *mut f64,
    x: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgglse_.unwrap()(m, n, p, a, lda, b, ldb, c, d, x, work, lwork, info)
}

pub unsafe fn dlags2_(
    upper: *const lapack_int,
    a1: *const f64,
    a2: *const f64,
    a3: *const f64,
    b1: *const f64,
    b2: *const f64,
    b3: *const f64,
    csu: *mut f64,
    snu: *mut f64,
    csv: *mut f64,
    snv: *mut f64,
    csq: *mut f64,
    snq: *mut f64,
) {
    dyload_lib().dlags2_.unwrap()(upper, a1, a2, a3, b1, b2, b3, csu, snu, csv, snv, csq, snq)
}

pub unsafe fn dlaed9_(
    k: *const lapack_int,
    kstart: *const lapack_int,
    kstop: *const lapack_int,
    n: *const lapack_int,
    d: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    rho: *const f64,
    dlamda: *mut f64,
    w: *mut f64,
    s: *mut f64,
    lds: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaed9_.unwrap()(k, kstart, kstop, n, d, q, ldq, rho, dlamda, w, s, lds, info)
}

pub unsafe fn dormql_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dormql_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn dormtr_(
    side: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dormtr_.unwrap()(side, uplo, trans, m, n, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn dsbgst_(
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    bb: *const f64,
    ldbb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsbgst_.unwrap()(vect, uplo, n, ka, kb, ab, ldab, bb, ldbb, x, ldx, work, info)
}

pub unsafe fn dsgesv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    work: *mut f64,
    swork: *mut f32,
    iter: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsgesv_.unwrap()(n, nrhs, a, lda, ipiv, b, ldb, x, ldx, work, swork, iter, info)
}

pub unsafe fn dsposv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    work: *mut f64,
    swork: *mut f32,
    iter: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsposv_.unwrap()(uplo, n, nrhs, a, lda, b, ldb, x, ldx, work, swork, iter, info)
}

pub unsafe fn dsytrd_2stage_(
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    tau: *mut f64,
    hous2: *mut f64,
    lhous2: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrd_2stage_.unwrap()(
        vect, uplo, n, a, lda, d, e, tau, hous2, lhous2, work, lwork, info,
    )
}

pub unsafe fn sla_gbamv_(
    trans: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    alpha: *const f32,
    ab: *const f32,
    ldab: *const lapack_int,
    x: *const f32,
    incx: *const lapack_int,
    beta: *const f32,
    y: *mut f32,
    incy: *const lapack_int,
) {
    dyload_lib().sla_gbamv_.unwrap()(trans, m, n, kl, ku, alpha, ab, ldab, x, incx, beta, y, incy)
}

pub unsafe fn slabrd_(
    m: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    tauq: *mut f32,
    taup: *mut f32,
    x: *mut f32,
    ldx: *const lapack_int,
    y: *mut f32,
    ldy: *const lapack_int,
) {
    dyload_lib().slabrd_.unwrap()(m, n, nb, a, lda, d, e, tauq, taup, x, ldx, y, ldy)
}

pub unsafe fn sormqr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sormqr_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn strsyl_(
    trana: *const c_char,
    tranb: *const c_char,
    isgn: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    scale: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().strsyl_.unwrap()(trana, tranb, isgn, m, n, a, lda, b, ldb, c, ldc, scale, info)
}

pub unsafe fn sormlq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sormlq_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn slalsd_(
    uplo: *const c_char,
    smlsiz: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    rcond: *const f32,
    rank: *mut lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slalsd_.unwrap()(
        uplo, smlsiz, n, nrhs, d, e, b, ldb, rcond, rank, work, iwork, info,
    )
}

pub unsafe fn sgelss_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    s: *mut f32,
    rcond: *const f32,
    rank: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgelss_.unwrap()(m, n, nrhs, a, lda, b, ldb, s, rcond, rank, work, lwork, info)
}

pub unsafe fn sormr3_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sormr3_.unwrap()(side, trans, m, n, k, l, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn sgelsy_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    jpvt: *mut lapack_int,
    rcond: *const f32,
    rank: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgelsy_.unwrap()(m, n, nrhs, a, lda, b, ldb, jpvt, rcond, rank, work, lwork, info)
}

pub unsafe fn sorm22_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    n1: *const lapack_int,
    n2: *const lapack_int,
    q: *const f32,
    ldq: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorm22_.unwrap()(side, trans, m, n, n1, n2, q, ldq, c, ldc, work, lwork, info)
}

pub unsafe fn sormrq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sormrq_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn sggglm_(
    n: *const lapack_int,
    m: *const lapack_int,
    p: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    d: *mut f32,
    x: *mut f32,
    y: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sggglm_.unwrap()(n, m, p, a, lda, b, ldb, d, x, y, work, lwork, info)
}

pub unsafe fn sgglse_(
    m: *const lapack_int,
    n: *const lapack_int,
    p: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    c: *mut f32,
    d: *mut f32,
    x: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgglse_.unwrap()(m, n, p, a, lda, b, ldb, c, d, x, work, lwork, info)
}

pub unsafe fn slags2_(
    upper: *const lapack_int,
    a1: *const f32,
    a2: *const f32,
    a3: *const f32,
    b1: *const f32,
    b2: *const f32,
    b3: *const f32,
    csu: *mut f32,
    snu: *mut f32,
    csv: *mut f32,
    snv: *mut f32,
    csq: *mut f32,
    snq: *mut f32,
) {
    dyload_lib().slags2_.unwrap()(upper, a1, a2, a3, b1, b2, b3, csu, snu, csv, snv, csq, snq)
}

pub unsafe fn sormql_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sormql_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn sormtr_(
    side: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sormtr_.unwrap()(side, uplo, trans, m, n, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn ssbgst_(
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    bb: *const f32,
    ldbb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssbgst_.unwrap()(vect, uplo, n, ka, kb, ab, ldab, bb, ldbb, x, ldx, work, info)
}

pub unsafe fn ssytrd_2stage_(
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    tau: *mut f32,
    hous2: *mut f32,
    lhous2: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrd_2stage_.unwrap()(
        vect, uplo, n, a, lda, d, e, tau, hous2, lhous2, work, lwork, info,
    )
}

pub unsafe fn zla_gbamv_(
    trans: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    alpha: *const f64,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    x: *const __LAPACK_double_complex,
    incx: *const lapack_int,
    beta: *const f64,
    y: *mut f64,
    incy: *const lapack_int,
) {
    dyload_lib().zla_gbamv_.unwrap()(trans, m, n, kl, ku, alpha, ab, ldab, x, incx, beta, y, incy)
}

pub unsafe fn zlabrd_(
    m: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    tauq: *mut __LAPACK_double_complex,
    taup: *mut __LAPACK_double_complex,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    y: *mut __LAPACK_double_complex,
    ldy: *const lapack_int,
) {
    dyload_lib().zlabrd_.unwrap()(m, n, nb, a, lda, d, e, tauq, taup, x, ldx, y, ldy)
}

pub unsafe fn zlahqr_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut __LAPACK_double_complex,
    ldh: *const lapack_int,
    w: *mut __LAPACK_double_complex,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlahqr_.unwrap()(wantt, wantz, n, ilo, ihi, h, ldh, w, iloz, ihiz, z, ldz, info)
}

pub unsafe fn zunmqr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunmqr_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn zhseqr_(
    job: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut __LAPACK_double_complex,
    ldh: *const lapack_int,
    w: *mut __LAPACK_double_complex,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhseqr_.unwrap()(job, compz, n, ilo, ihi, h, ldh, w, z, ldz, work, lwork, info)
}

pub unsafe fn ztrsyl_(
    trana: *const c_char,
    tranb: *const c_char,
    isgn: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    scale: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().ztrsyl_.unwrap()(trana, tranb, isgn, m, n, a, lda, b, ldb, c, ldc, scale, info)
}

pub unsafe fn zunmlq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunmlq_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn zgelsx_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    jpvt: *mut lapack_int,
    rcond: *const f64,
    rank: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgelsx_.unwrap()(m, n, nrhs, a, lda, b, ldb, jpvt, rcond, rank, work, rwork, info)
}

pub unsafe fn zunmr3_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zunmr3_.unwrap()(side, trans, m, n, k, l, a, lda, tau, c, ldc, work, info)
}

pub unsafe fn ztgex2_(
    wantq: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    j1: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztgex2_.unwrap()(wantq, wantz, n, a, lda, b, ldb, q, ldq, z, ldz, j1, info)
}

pub unsafe fn zunm22_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    n1: *const lapack_int,
    n2: *const lapack_int,
    q: *const __LAPACK_double_complex,
    ldq: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunm22_.unwrap()(side, trans, m, n, n1, n2, q, ldq, c, ldc, work, lwork, info)
}

pub unsafe fn zunmrq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunmrq_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn zggglm_(
    n: *const lapack_int,
    m: *const lapack_int,
    p: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    d: *mut __LAPACK_double_complex,
    x: *mut __LAPACK_double_complex,
    y: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zggglm_.unwrap()(n, m, p, a, lda, b, ldb, d, x, y, work, lwork, info)
}

pub unsafe fn zgglse_(
    m: *const lapack_int,
    n: *const lapack_int,
    p: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    d: *mut __LAPACK_double_complex,
    x: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgglse_.unwrap()(m, n, p, a, lda, b, ldb, c, d, x, work, lwork, info)
}

pub unsafe fn zlags2_(
    upper: *const lapack_int,
    a1: *const f64,
    a2: *const __LAPACK_double_complex,
    a3: *const f64,
    b1: *const f64,
    b2: *const __LAPACK_double_complex,
    b3: *const f64,
    csu: *mut f64,
    snu: *mut __LAPACK_double_complex,
    csv: *mut f64,
    snv: *mut __LAPACK_double_complex,
    csq: *mut f64,
    snq: *mut __LAPACK_double_complex,
) {
    dyload_lib().zlags2_.unwrap()(upper, a1, a2, a3, b1, b2, b3, csu, snu, csv, snv, csq, snq)
}

pub unsafe fn zhetrd_2stage_(
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    tau: *mut __LAPACK_double_complex,
    hous2: *mut __LAPACK_double_complex,
    lhous2: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrd_2stage_.unwrap()(
        vect, uplo, n, a, lda, d, e, tau, hous2, lhous2, work, lwork, info,
    )
}

pub unsafe fn zhbev_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zhbev_2stage_.unwrap()(
        jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, lwork, rwork, info,
    )
}

pub unsafe fn zstedc_(
    compz: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zstedc_.unwrap()(
        compz, n, d, e, z, ldz, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn zstein_(
    n: *const lapack_int,
    d: *const f64,
    e: *const f64,
    m: *const lapack_int,
    w: *const f64,
    iblock: *const lapack_int,
    isplit: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zstein_.unwrap()(n, d, e, m, w, iblock, isplit, z, ldz, work, iwork, ifail, info)
}

pub unsafe fn zunmql_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunmql_.unwrap()(side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn zunmtr_(
    side: *const c_char,
    uplo: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunmtr_.unwrap()(side, uplo, trans, m, n, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn zheevd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    w: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zheevd_.unwrap()(
        jobz, uplo, n, a, lda, w, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn zheevd_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    w: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zheevd_2stage_.unwrap()(
        jobz, uplo, n, a, lda, w, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn zhegv_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    w: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zhegv_.unwrap()(itype, jobz, uplo, n, a, lda, b, ldb, w, work, lwork, rwork, info)
}

pub unsafe fn zhegv_2stage_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    w: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zhegv_2stage_.unwrap()(
        itype, jobz, uplo, n, a, lda, b, ldb, w, work, lwork, rwork, info,
    )
}

pub unsafe fn zlaein_(
    rightv: *const lapack_int,
    noinit: *const lapack_int,
    n: *const lapack_int,
    h: *const __LAPACK_double_complex,
    ldh: *const lapack_int,
    w: *const __LAPACK_double_complex,
    v: *mut __LAPACK_double_complex,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    rwork: *mut f64,
    eps3: *const f64,
    smlnum: *const f64,
    info: *mut lapack_int,
) {
    dyload_lib().zlaein_.unwrap()(
        rightv, noinit, n, h, ldh, w, v, b, ldb, rwork, eps3, smlnum, info,
    )
}

pub unsafe fn cla_gbrcond_x_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    afb: *const __LAPACK_float_complex,
    ldafb: *const lapack_int,
    ipiv: *const lapack_int,
    x: *const __LAPACK_float_complex,
    info: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
) -> f32 {
    dyload_lib().cla_gbrcond_x_.unwrap()(
        trans, n, kl, ku, ab, ldab, afb, ldafb, ipiv, x, info, work, rwork,
    )
}

pub unsafe fn zla_gbrcond_x_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    afb: *const __LAPACK_double_complex,
    ldafb: *const lapack_int,
    ipiv: *const lapack_int,
    x: *const __LAPACK_double_complex,
    info: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
) -> f64 {
    dyload_lib().zla_gbrcond_x_.unwrap()(
        trans, n, kl, ku, ab, ldab, afb, ldafb, ipiv, x, info, work, rwork,
    )
}

pub unsafe fn slasq4_(
    i0: *const lapack_int,
    n0: *const lapack_int,
    z: *const f32,
    pp: *const lapack_int,
    n0in: *const lapack_int,
    dmin: *const f32,
    dmin1: *const f32,
    dmin2: *const f32,
    dn: *const f32,
    dn1: *const f32,
    dn2: *const f32,
    tau: *mut f32,
    ttype: *mut lapack_int,
    g: *mut f32,
) {
    dyload_lib().slasq4_.unwrap()(
        i0, n0, z, pp, n0in, dmin, dmin1, dmin2, dn, dn1, dn2, tau, ttype, g,
    )
}

pub unsafe fn slasq5_(
    i0: *const lapack_int,
    n0: *const lapack_int,
    z: *mut f32,
    pp: *const lapack_int,
    tau: *mut f32,
    sigma: *const f32,
    dmin: *mut f32,
    dmin1: *mut f32,
    dmin2: *mut f32,
    dn: *mut f32,
    dnm1: *mut f32,
    dnm2: *mut f32,
    ieee: *const lapack_int,
    eps: *const f32,
) {
    dyload_lib().slasq5_.unwrap()(
        i0, n0, z, pp, tau, sigma, dmin, dmin1, dmin2, dn, dnm1, dnm2, ieee, eps,
    )
}

pub unsafe fn cunmhr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunmhr_.unwrap()(
        side, trans, m, n, ilo, ihi, a, lda, tau, c, ldc, work, lwork, info,
    )
}

pub unsafe fn cgeev_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    w: *mut __LAPACK_float_complex,
    vl: *mut __LAPACK_float_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_float_complex,
    ldvr: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgeev_.unwrap()(
        jobvl, jobvr, n, a, lda, w, vl, ldvl, vr, ldvr, work, lwork, rwork, info,
    )
}

pub unsafe fn cgghrd_(
    compq: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgghrd_.unwrap()(compq, compz, n, ilo, ihi, a, lda, b, ldb, q, ldq, z, ldz, info)
}

pub unsafe fn claqps_(
    m: *const lapack_int,
    n: *const lapack_int,
    offset: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut __LAPACK_float_complex,
    vn1: *mut f32,
    vn2: *mut f32,
    auxv: *mut __LAPACK_float_complex,
    f: *mut __LAPACK_float_complex,
    ldf: *const lapack_int,
) {
    dyload_lib().claqps_.unwrap()(m, n, offset, nb, kb, a, lda, jpvt, tau, vn1, vn2, auxv, f, ldf)
}

pub unsafe fn clalsd_(
    uplo: *const c_char,
    smlsiz: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    rcond: *const f32,
    rank: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clalsd_.unwrap()(
        uplo, smlsiz, n, nrhs, d, e, b, ldb, rcond, rank, work, rwork, iwork, info,
    )
}

pub unsafe fn cunmbr_(
    vect: *const c_char,
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunmbr_.unwrap()(
        vect, side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info,
    )
}

pub unsafe fn cgelss_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    s: *mut f32,
    rcond: *const f32,
    rank: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgelss_.unwrap()(
        m, n, nrhs, a, lda, b, ldb, s, rcond, rank, work, lwork, rwork, info,
    )
}

pub unsafe fn cunmrz_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_float_complex,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunmrz_.unwrap()(side, trans, m, n, k, l, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn cgelsy_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    jpvt: *mut lapack_int,
    rcond: *const f32,
    rank: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgelsy_.unwrap()(
        m, n, nrhs, a, lda, b, ldb, jpvt, rcond, rank, work, lwork, rwork, info,
    )
}

pub unsafe fn cgemlqt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    mb: *const lapack_int,
    v: *const __LAPACK_float_complex,
    ldv: *const lapack_int,
    t: *const __LAPACK_float_complex,
    ldt: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cgemlqt_.unwrap()(side, trans, m, n, k, mb, v, ldv, t, ldt, c, ldc, work, info)
}

pub unsafe fn cgemlq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *const __LAPACK_float_complex,
    tsize: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgemlq_.unwrap()(side, trans, m, n, k, a, lda, t, tsize, c, ldc, work, lwork, info)
}

pub unsafe fn cgemqrt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    nb: *const lapack_int,
    v: *const __LAPACK_float_complex,
    ldv: *const lapack_int,
    t: *const __LAPACK_float_complex,
    ldt: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cgemqrt_.unwrap()(side, trans, m, n, k, nb, v, ldv, t, ldt, c, ldc, work, info)
}

pub unsafe fn cgemqr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *const __LAPACK_float_complex,
    tsize: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgemqr_.unwrap()(side, trans, m, n, k, a, lda, t, tsize, c, ldc, work, lwork, info)
}

pub unsafe fn slasd1_(
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    d: *mut f32,
    alpha: *mut f32,
    beta: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    vt: *mut f32,
    ldvt: *const lapack_int,
    idxq: *mut lapack_int,
    iwork: *mut lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slasd1_.unwrap()(
        nl, nr, sqre, d, alpha, beta, u, ldu, vt, ldvt, idxq, iwork, work, info,
    )
}

pub unsafe fn sbdsdc_(
    uplo: *const c_char,
    compq: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    vt: *mut f32,
    ldvt: *const lapack_int,
    q: *mut f32,
    iq: *mut lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sbdsdc_.unwrap()(uplo, compq, n, d, e, u, ldu, vt, ldvt, q, iq, work, iwork, info)
}

pub unsafe fn ctgexc_(
    wantq: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    ifst: *const lapack_int,
    ilst: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctgexc_.unwrap()(wantq, wantz, n, a, lda, b, ldb, q, ldq, z, ldz, ifst, ilst, info)
}

pub unsafe fn chetrd_hb2st_(
    stage1: *const c_char,
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    hous: *mut __LAPACK_float_complex,
    lhous: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chetrd_hb2st_.unwrap()(
        stage1, vect, uplo, n, kd, ab, ldab, d, e, hous, lhous, work, lwork, info,
    )
}

pub unsafe fn slaeda_(
    n: *const lapack_int,
    tlvls: *const lapack_int,
    curlvl: *const lapack_int,
    curpbm: *const lapack_int,
    prmptr: *const lapack_int,
    perm: *const lapack_int,
    givptr: *const lapack_int,
    givcol: *const lapack_int,
    givnum: *const f32,
    q: *const f32,
    qptr: *const lapack_int,
    z: *mut f32,
    ztemp: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slaeda_.unwrap()(
        n, tlvls, curlvl, curpbm, prmptr, perm, givptr, givcol, givnum, q, qptr, z, ztemp, info,
    )
}

pub unsafe fn slaed3_(
    k: *const lapack_int,
    n: *const lapack_int,
    n1: *const lapack_int,
    d: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    rho: *const f32,
    dlamda: *mut f32,
    q2: *const f32,
    indx: *const lapack_int,
    ctot: *const lapack_int,
    w: *mut f32,
    s: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slaed3_.unwrap()(k, n, n1, d, q, ldq, rho, dlamda, q2, indx, ctot, w, s, info)
}

pub unsafe fn chbgst_(
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    bb: *const __LAPACK_float_complex,
    ldbb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().chbgst_.unwrap()(
        vect, uplo, n, ka, kb, ab, ldab, bb, ldbb, x, ldx, work, rwork, info,
    )
}

pub unsafe fn slarrj_(
    n: *const lapack_int,
    d: *const f32,
    e2: *const f32,
    ifirst: *const lapack_int,
    ilast: *const lapack_int,
    rtol: *const f32,
    offset: *const lapack_int,
    w: *mut f32,
    werr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    pivmin: *const f32,
    spdiam: *const f32,
    info: *mut lapack_int,
) {
    dyload_lib().slarrj_.unwrap()(
        n, d, e2, ifirst, ilast, rtol, offset, w, werr, work, iwork, pivmin, spdiam, info,
    )
}

pub unsafe fn chesv_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tb: *mut __LAPACK_float_complex,
    ltb: *const lapack_int,
    ipiv: *mut lapack_int,
    ipiv2: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chesv_aa_2stage_.unwrap()(
        uplo, n, nrhs, a, lda, tb, ltb, ipiv, ipiv2, b, ldb, work, lwork, info,
    )
}

pub unsafe fn chpevd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chpevd_.unwrap()(
        jobz, uplo, n, ap, w, z, ldz, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn cpprfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    afp: *const __LAPACK_float_complex,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cpprfs_.unwrap()(
        uplo, n, nrhs, ap, afp, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn csysv_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    tb: *mut __LAPACK_float_complex,
    ltb: *const lapack_int,
    ipiv: *mut lapack_int,
    ipiv2: *mut lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().csysv_aa_2stage_.unwrap()(
        uplo, n, nrhs, a, lda, tb, ltb, ipiv, ipiv2, b, ldb, work, lwork, info,
    )
}

pub unsafe fn cunbdb6_(
    m1: *const lapack_int,
    m2: *const lapack_int,
    n: *const lapack_int,
    x1: *mut __LAPACK_float_complex,
    incx1: *const lapack_int,
    x2: *mut __LAPACK_float_complex,
    incx2: *const lapack_int,
    q1: *const __LAPACK_float_complex,
    ldq1: *const lapack_int,
    q2: *const __LAPACK_float_complex,
    ldq2: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunbdb6_.unwrap()(
        m1, m2, n, x1, incx1, x2, incx2, q1, ldq1, q2, ldq2, work, lwork, info,
    )
}

pub unsafe fn cunbdb5_(
    m1: *const lapack_int,
    m2: *const lapack_int,
    n: *const lapack_int,
    x1: *mut __LAPACK_float_complex,
    incx1: *const lapack_int,
    x2: *mut __LAPACK_float_complex,
    incx2: *const lapack_int,
    q1: *const __LAPACK_float_complex,
    ldq1: *const lapack_int,
    q2: *const __LAPACK_float_complex,
    ldq2: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunbdb5_.unwrap()(
        m1, m2, n, x1, incx1, x2, incx2, q1, ldq1, q2, ldq2, work, lwork, info,
    )
}

pub unsafe fn dlasd1_(
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    d: *mut f64,
    alpha: *mut f64,
    beta: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    vt: *mut f64,
    ldvt: *const lapack_int,
    idxq: *mut lapack_int,
    iwork: *mut lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlasd1_.unwrap()(
        nl, nr, sqre, d, alpha, beta, u, ldu, vt, ldvt, idxq, iwork, work, info,
    )
}

pub unsafe fn dlasq4_(
    i0: *const lapack_int,
    n0: *const lapack_int,
    z: *const f64,
    pp: *const lapack_int,
    n0in: *const lapack_int,
    dmin: *const f64,
    dmin1: *const f64,
    dmin2: *const f64,
    dn: *const f64,
    dn1: *const f64,
    dn2: *const f64,
    tau: *mut f64,
    ttype: *mut lapack_int,
    g: *mut f64,
) {
    dyload_lib().dlasq4_.unwrap()(
        i0, n0, z, pp, n0in, dmin, dmin1, dmin2, dn, dn1, dn2, tau, ttype, g,
    )
}

pub unsafe fn dlasq5_(
    i0: *const lapack_int,
    n0: *const lapack_int,
    z: *mut f64,
    pp: *const lapack_int,
    tau: *mut f64,
    sigma: *const f64,
    dmin: *mut f64,
    dmin1: *mut f64,
    dmin2: *mut f64,
    dn: *mut f64,
    dnm1: *mut f64,
    dnm2: *mut f64,
    ieee: *const lapack_int,
    eps: *const f64,
) {
    dyload_lib().dlasq5_.unwrap()(
        i0, n0, z, pp, tau, sigma, dmin, dmin1, dmin2, dn, dnm1, dnm2, ieee, eps,
    )
}

pub unsafe fn dbdsdc_(
    uplo: *const c_char,
    compq: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    vt: *mut f64,
    ldvt: *const lapack_int,
    q: *mut f64,
    iq: *mut lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dbdsdc_.unwrap()(uplo, compq, n, d, e, u, ldu, vt, ldvt, q, iq, work, iwork, info)
}

pub unsafe fn dlahqr_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut f64,
    ldh: *const lapack_int,
    wr: *mut f64,
    wi: *mut f64,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlahqr_.unwrap()(
        wantt, wantz, n, ilo, ihi, h, ldh, wr, wi, iloz, ihiz, z, ldz, info,
    )
}

pub unsafe fn dormhr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dormhr_.unwrap()(
        side, trans, m, n, ilo, ihi, a, lda, tau, c, ldc, work, lwork, info,
    )
}

pub unsafe fn dhseqr_(
    job: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut f64,
    ldh: *const lapack_int,
    wr: *mut f64,
    wi: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dhseqr_.unwrap()(
        job, compz, n, ilo, ihi, h, ldh, wr, wi, z, ldz, work, lwork, info,
    )
}

pub unsafe fn dgeev_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    wr: *mut f64,
    wi: *mut f64,
    vl: *mut f64,
    ldvl: *const lapack_int,
    vr: *mut f64,
    ldvr: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgeev_.unwrap()(
        jobvl, jobvr, n, a, lda, wr, wi, vl, ldvl, vr, ldvr, work, lwork, info,
    )
}

pub unsafe fn dgghrd_(
    compq: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgghrd_.unwrap()(compq, compz, n, ilo, ihi, a, lda, b, ldb, q, ldq, z, ldz, info)
}

pub unsafe fn dlaqps_(
    m: *const lapack_int,
    n: *const lapack_int,
    offset: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut f64,
    vn1: *mut f64,
    vn2: *mut f64,
    auxv: *mut f64,
    f: *mut f64,
    ldf: *const lapack_int,
) {
    dyload_lib().dlaqps_.unwrap()(m, n, offset, nb, kb, a, lda, jpvt, tau, vn1, vn2, auxv, f, ldf)
}

pub unsafe fn dgesvj_(
    joba: *const c_char,
    jobu: *const c_char,
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    sva: *mut f64,
    mv: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgesvj_.unwrap()(
        joba, jobu, jobv, m, n, a, lda, sva, mv, v, ldv, work, lwork, info,
    )
}

pub unsafe fn dormbr_(
    vect: *const c_char,
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dormbr_.unwrap()(
        vect, side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info,
    )
}

pub unsafe fn dgelsd_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    s: *mut f64,
    rcond: *const f64,
    rank: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgelsd_.unwrap()(
        m, n, nrhs, a, lda, b, ldb, s, rcond, rank, work, lwork, iwork, info,
    )
}

pub unsafe fn dormrz_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    tau: *const f64,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dormrz_.unwrap()(side, trans, m, n, k, l, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn dgemlqt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    mb: *const lapack_int,
    v: *const f64,
    ldv: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgemlqt_.unwrap()(side, trans, m, n, k, mb, v, ldv, t, ldt, c, ldc, work, info)
}

pub unsafe fn dgemlq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    t: *const f64,
    tsize: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgemlq_.unwrap()(side, trans, m, n, k, a, lda, t, tsize, c, ldc, work, lwork, info)
}

pub unsafe fn dgemqrt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    nb: *const lapack_int,
    v: *const f64,
    ldv: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgemqrt_.unwrap()(side, trans, m, n, k, nb, v, ldv, t, ldt, c, ldc, work, info)
}

pub unsafe fn dgemqr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    t: *const f64,
    tsize: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgemqr_.unwrap()(side, trans, m, n, k, a, lda, t, tsize, c, ldc, work, lwork, info)
}

pub unsafe fn dgesdd_(
    jobz: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    s: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    vt: *mut f64,
    ldvt: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgesdd_.unwrap()(jobz, m, n, a, lda, s, u, ldu, vt, ldvt, work, lwork, iwork, info)
}

pub unsafe fn dgesvd_(
    jobu: *const c_char,
    jobvt: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    s: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    vt: *mut f64,
    ldvt: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgesvd_.unwrap()(jobu, jobvt, m, n, a, lda, s, u, ldu, vt, ldvt, work, lwork, info)
}

pub unsafe fn dlaed3_(
    k: *const lapack_int,
    n: *const lapack_int,
    n1: *const lapack_int,
    d: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    rho: *const f64,
    dlamda: *mut f64,
    q2: *const f64,
    indx: *const lapack_int,
    ctot: *const lapack_int,
    w: *mut f64,
    s: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlaed3_.unwrap()(k, n, n1, d, q, ldq, rho, dlamda, q2, indx, ctot, w, s, info)
}

pub unsafe fn dlaeda_(
    n: *const lapack_int,
    tlvls: *const lapack_int,
    curlvl: *const lapack_int,
    curpbm: *const lapack_int,
    prmptr: *const lapack_int,
    perm: *const lapack_int,
    givptr: *const lapack_int,
    givcol: *const lapack_int,
    givnum: *const f64,
    q: *const f64,
    qptr: *const lapack_int,
    z: *mut f64,
    ztemp: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlaeda_.unwrap()(
        n, tlvls, curlvl, curpbm, prmptr, perm, givptr, givcol, givnum, q, qptr, z, ztemp, info,
    )
}

pub unsafe fn dlarrj_(
    n: *const lapack_int,
    d: *const f64,
    e2: *const f64,
    ifirst: *const lapack_int,
    ilast: *const lapack_int,
    rtol: *const f64,
    offset: *const lapack_int,
    w: *mut f64,
    werr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    pivmin: *const f64,
    spdiam: *const f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlarrj_.unwrap()(
        n, d, e2, ifirst, ilast, rtol, offset, w, werr, work, iwork, pivmin, spdiam, info,
    )
}

pub unsafe fn dorbdb6_(
    m1: *const lapack_int,
    m2: *const lapack_int,
    n: *const lapack_int,
    x1: *mut f64,
    incx1: *const lapack_int,
    x2: *mut f64,
    incx2: *const lapack_int,
    q1: *const f64,
    ldq1: *const lapack_int,
    q2: *const f64,
    ldq2: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorbdb6_.unwrap()(
        m1, m2, n, x1, incx1, x2, incx2, q1, ldq1, q2, ldq2, work, lwork, info,
    )
}

pub unsafe fn dorbdb5_(
    m1: *const lapack_int,
    m2: *const lapack_int,
    n: *const lapack_int,
    x1: *mut f64,
    incx1: *const lapack_int,
    x2: *mut f64,
    incx2: *const lapack_int,
    q1: *const f64,
    ldq1: *const lapack_int,
    q2: *const f64,
    ldq2: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorbdb5_.unwrap()(
        m1, m2, n, x1, incx1, x2, incx2, q1, ldq1, q2, ldq2, work, lwork, info,
    )
}

pub unsafe fn dpprfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f64,
    afp: *const f64,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpprfs_.unwrap()(
        uplo, n, nrhs, ap, afp, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn dptrfs_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f64,
    e: *const f64,
    df: *const f64,
    ef: *const f64,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dptrfs_.unwrap()(n, nrhs, d, e, df, ef, b, ldb, x, ldx, ferr, berr, work, info)
}

pub unsafe fn dsytrd_sb2st_(
    stage1: *const c_char,
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    hous: *mut f64,
    lhous: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsytrd_sb2st_.unwrap()(
        stage1, vect, uplo, n, kd, ab, ldab, d, e, hous, lhous, work, lwork, info,
    )
}

pub unsafe fn dsbevd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsbevd_.unwrap()(
        jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn dsbevd_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsbevd_2stage_.unwrap()(
        jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn dsbgv_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    bb: *mut f64,
    ldbb: *const lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dsbgv_.unwrap()(jobz, uplo, n, ka, kb, ab, ldab, bb, ldbb, w, z, ldz, work, info)
}

pub unsafe fn dspgvd_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    bp: *mut f64,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dspgvd_.unwrap()(
        itype, jobz, uplo, n, ap, bp, w, z, ldz, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn dsygvd_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    w: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsygvd_.unwrap()(
        itype, jobz, uplo, n, a, lda, b, ldb, w, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn dsysv_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    tb: *mut f64,
    ltb: *const lapack_int,
    ipiv: *mut lapack_int,
    ipiv2: *mut lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsysv_aa_2stage_.unwrap()(
        uplo, n, nrhs, a, lda, tb, ltb, ipiv, ipiv2, b, ldb, work, lwork, info,
    )
}

pub unsafe fn dtrevc_(
    side: *const c_char,
    howmny: *const c_char,
    select: *mut lapack_int,
    n: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    vl: *mut f64,
    ldvl: *const lapack_int,
    vr: *mut f64,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtrevc_.unwrap()(
        side, howmny, select, n, t, ldt, vl, ldvl, vr, ldvr, mm, m, work, info,
    )
}

pub unsafe fn slahqr_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut f32,
    ldh: *const lapack_int,
    wr: *mut f32,
    wi: *mut f32,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slahqr_.unwrap()(
        wantt, wantz, n, ilo, ihi, h, ldh, wr, wi, iloz, ihiz, z, ldz, info,
    )
}

pub unsafe fn sormhr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sormhr_.unwrap()(
        side, trans, m, n, ilo, ihi, a, lda, tau, c, ldc, work, lwork, info,
    )
}

pub unsafe fn shseqr_(
    job: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut f32,
    ldh: *const lapack_int,
    wr: *mut f32,
    wi: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().shseqr_.unwrap()(
        job, compz, n, ilo, ihi, h, ldh, wr, wi, z, ldz, work, lwork, info,
    )
}

pub unsafe fn sgeev_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    wr: *mut f32,
    wi: *mut f32,
    vl: *mut f32,
    ldvl: *const lapack_int,
    vr: *mut f32,
    ldvr: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgeev_.unwrap()(
        jobvl, jobvr, n, a, lda, wr, wi, vl, ldvl, vr, ldvr, work, lwork, info,
    )
}

pub unsafe fn sgghrd_(
    compq: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgghrd_.unwrap()(compq, compz, n, ilo, ihi, a, lda, b, ldb, q, ldq, z, ldz, info)
}

pub unsafe fn slaqps_(
    m: *const lapack_int,
    n: *const lapack_int,
    offset: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut f32,
    vn1: *mut f32,
    vn2: *mut f32,
    auxv: *mut f32,
    f: *mut f32,
    ldf: *const lapack_int,
) {
    dyload_lib().slaqps_.unwrap()(m, n, offset, nb, kb, a, lda, jpvt, tau, vn1, vn2, auxv, f, ldf)
}

pub unsafe fn sgesvj_(
    joba: *const c_char,
    jobu: *const c_char,
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    sva: *mut f32,
    mv: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgesvj_.unwrap()(
        joba, jobu, jobv, m, n, a, lda, sva, mv, v, ldv, work, lwork, info,
    )
}

pub unsafe fn sormbr_(
    vect: *const c_char,
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sormbr_.unwrap()(
        vect, side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info,
    )
}

pub unsafe fn sgelsd_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    s: *mut f32,
    rcond: *const f32,
    rank: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgelsd_.unwrap()(
        m, n, nrhs, a, lda, b, ldb, s, rcond, rank, work, lwork, iwork, info,
    )
}

pub unsafe fn sormrz_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    tau: *const f32,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sormrz_.unwrap()(side, trans, m, n, k, l, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn sgemlqt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    mb: *const lapack_int,
    v: *const f32,
    ldv: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgemlqt_.unwrap()(side, trans, m, n, k, mb, v, ldv, t, ldt, c, ldc, work, info)
}

pub unsafe fn sgemlq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    t: *const f32,
    tsize: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgemlq_.unwrap()(side, trans, m, n, k, a, lda, t, tsize, c, ldc, work, lwork, info)
}

pub unsafe fn sgemqrt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    nb: *const lapack_int,
    v: *const f32,
    ldv: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgemqrt_.unwrap()(side, trans, m, n, k, nb, v, ldv, t, ldt, c, ldc, work, info)
}

pub unsafe fn sgemqr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    t: *const f32,
    tsize: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgemqr_.unwrap()(side, trans, m, n, k, a, lda, t, tsize, c, ldc, work, lwork, info)
}

pub unsafe fn sgesdd_(
    jobz: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    s: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    vt: *mut f32,
    ldvt: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgesdd_.unwrap()(jobz, m, n, a, lda, s, u, ldu, vt, ldvt, work, lwork, iwork, info)
}

pub unsafe fn sgesvd_(
    jobu: *const c_char,
    jobvt: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    s: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    vt: *mut f32,
    ldvt: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgesvd_.unwrap()(jobu, jobvt, m, n, a, lda, s, u, ldu, vt, ldvt, work, lwork, info)
}

pub unsafe fn sorbdb6_(
    m1: *const lapack_int,
    m2: *const lapack_int,
    n: *const lapack_int,
    x1: *mut f32,
    incx1: *const lapack_int,
    x2: *mut f32,
    incx2: *const lapack_int,
    q1: *const f32,
    ldq1: *const lapack_int,
    q2: *const f32,
    ldq2: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorbdb6_.unwrap()(
        m1, m2, n, x1, incx1, x2, incx2, q1, ldq1, q2, ldq2, work, lwork, info,
    )
}

pub unsafe fn sorbdb5_(
    m1: *const lapack_int,
    m2: *const lapack_int,
    n: *const lapack_int,
    x1: *mut f32,
    incx1: *const lapack_int,
    x2: *mut f32,
    incx2: *const lapack_int,
    q1: *const f32,
    ldq1: *const lapack_int,
    q2: *const f32,
    ldq2: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorbdb5_.unwrap()(
        m1, m2, n, x1, incx1, x2, incx2, q1, ldq1, q2, ldq2, work, lwork, info,
    )
}

pub unsafe fn spprfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f32,
    afp: *const f32,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spprfs_.unwrap()(
        uplo, n, nrhs, ap, afp, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn sptrfs_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f32,
    e: *const f32,
    df: *const f32,
    ef: *const f32,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sptrfs_.unwrap()(n, nrhs, d, e, df, ef, b, ldb, x, ldx, ferr, berr, work, info)
}

pub unsafe fn ssytrd_sb2st_(
    stage1: *const c_char,
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    hous: *mut f32,
    lhous: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssytrd_sb2st_.unwrap()(
        stage1, vect, uplo, n, kd, ab, ldab, d, e, hous, lhous, work, lwork, info,
    )
}

pub unsafe fn ssbevd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssbevd_.unwrap()(
        jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn ssbevd_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssbevd_2stage_.unwrap()(
        jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn ssbgv_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    bb: *mut f32,
    ldbb: *const lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ssbgv_.unwrap()(jobz, uplo, n, ka, kb, ab, ldab, bb, ldbb, w, z, ldz, work, info)
}

pub unsafe fn sspgvd_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    bp: *mut f32,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sspgvd_.unwrap()(
        itype, jobz, uplo, n, ap, bp, w, z, ldz, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn ssygvd_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    w: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssygvd_.unwrap()(
        itype, jobz, uplo, n, a, lda, b, ldb, w, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn ssysv_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    tb: *mut f32,
    ltb: *const lapack_int,
    ipiv: *mut lapack_int,
    ipiv2: *mut lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssysv_aa_2stage_.unwrap()(
        uplo, n, nrhs, a, lda, tb, ltb, ipiv, ipiv2, b, ldb, work, lwork, info,
    )
}

pub unsafe fn strevc_(
    side: *const c_char,
    howmny: *const c_char,
    select: *mut lapack_int,
    n: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    vl: *mut f32,
    ldvl: *const lapack_int,
    vr: *mut f32,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().strevc_.unwrap()(
        side, howmny, select, n, t, ldt, vl, ldvl, vr, ldvr, mm, m, work, info,
    )
}

pub unsafe fn zcgesv_(
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    swork: *mut __LAPACK_float_complex,
    rwork: *mut f64,
    iter: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zcgesv_.unwrap()(
        n, nrhs, a, lda, ipiv, b, ldb, x, ldx, work, swork, rwork, iter, info,
    )
}

pub unsafe fn zcposv_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    swork: *mut __LAPACK_float_complex,
    rwork: *mut f64,
    iter: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zcposv_.unwrap()(
        uplo, n, nrhs, a, lda, b, ldb, x, ldx, work, swork, rwork, iter, info,
    )
}

pub unsafe fn zunmhr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunmhr_.unwrap()(
        side, trans, m, n, ilo, ihi, a, lda, tau, c, ldc, work, lwork, info,
    )
}

pub unsafe fn zgeev_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    w: *mut __LAPACK_double_complex,
    vl: *mut __LAPACK_double_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_double_complex,
    ldvr: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgeev_.unwrap()(
        jobvl, jobvr, n, a, lda, w, vl, ldvl, vr, ldvr, work, lwork, rwork, info,
    )
}

pub unsafe fn zgghrd_(
    compq: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgghrd_.unwrap()(compq, compz, n, ilo, ihi, a, lda, b, ldb, q, ldq, z, ldz, info)
}

pub unsafe fn zlaqps_(
    m: *const lapack_int,
    n: *const lapack_int,
    offset: *const lapack_int,
    nb: *const lapack_int,
    kb: *mut lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    jpvt: *mut lapack_int,
    tau: *mut __LAPACK_double_complex,
    vn1: *mut f64,
    vn2: *mut f64,
    auxv: *mut __LAPACK_double_complex,
    f: *mut __LAPACK_double_complex,
    ldf: *const lapack_int,
) {
    dyload_lib().zlaqps_.unwrap()(m, n, offset, nb, kb, a, lda, jpvt, tau, vn1, vn2, auxv, f, ldf)
}

pub unsafe fn zlalsd_(
    uplo: *const c_char,
    smlsiz: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    rcond: *const f64,
    rank: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlalsd_.unwrap()(
        uplo, smlsiz, n, nrhs, d, e, b, ldb, rcond, rank, work, rwork, iwork, info,
    )
}

pub unsafe fn zunmbr_(
    vect: *const c_char,
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunmbr_.unwrap()(
        vect, side, trans, m, n, k, a, lda, tau, c, ldc, work, lwork, info,
    )
}

pub unsafe fn zgelss_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    s: *mut f64,
    rcond: *const f64,
    rank: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgelss_.unwrap()(
        m, n, nrhs, a, lda, b, ldb, s, rcond, rank, work, lwork, rwork, info,
    )
}

pub unsafe fn zunmrz_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tau: *const __LAPACK_double_complex,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunmrz_.unwrap()(side, trans, m, n, k, l, a, lda, tau, c, ldc, work, lwork, info)
}

pub unsafe fn zgelsy_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    jpvt: *mut lapack_int,
    rcond: *const f64,
    rank: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgelsy_.unwrap()(
        m, n, nrhs, a, lda, b, ldb, jpvt, rcond, rank, work, lwork, rwork, info,
    )
}

pub unsafe fn zgemlqt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    mb: *const lapack_int,
    v: *const __LAPACK_double_complex,
    ldv: *const lapack_int,
    t: *const __LAPACK_double_complex,
    ldt: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zgemlqt_.unwrap()(side, trans, m, n, k, mb, v, ldv, t, ldt, c, ldc, work, info)
}

pub unsafe fn zgemlq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *const __LAPACK_double_complex,
    tsize: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgemlq_.unwrap()(side, trans, m, n, k, a, lda, t, tsize, c, ldc, work, lwork, info)
}

pub unsafe fn zgemqrt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    nb: *const lapack_int,
    v: *const __LAPACK_double_complex,
    ldv: *const lapack_int,
    t: *const __LAPACK_double_complex,
    ldt: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zgemqrt_.unwrap()(side, trans, m, n, k, nb, v, ldv, t, ldt, c, ldc, work, info)
}

pub unsafe fn zgemqr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *const __LAPACK_double_complex,
    tsize: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgemqr_.unwrap()(side, trans, m, n, k, a, lda, t, tsize, c, ldc, work, lwork, info)
}

pub unsafe fn ztgexc_(
    wantq: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    ifst: *const lapack_int,
    ilst: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztgexc_.unwrap()(wantq, wantz, n, a, lda, b, ldb, q, ldq, z, ldz, ifst, ilst, info)
}

pub unsafe fn zhetrd_hb2st_(
    stage1: *const c_char,
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    hous: *mut __LAPACK_double_complex,
    lhous: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhetrd_hb2st_.unwrap()(
        stage1, vect, uplo, n, kd, ab, ldab, d, e, hous, lhous, work, lwork, info,
    )
}

pub unsafe fn zhbgst_(
    vect: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    bb: *const __LAPACK_double_complex,
    ldbb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zhbgst_.unwrap()(
        vect, uplo, n, ka, kb, ab, ldab, bb, ldbb, x, ldx, work, rwork, info,
    )
}

pub unsafe fn zhesv_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tb: *mut __LAPACK_double_complex,
    ltb: *const lapack_int,
    ipiv: *mut lapack_int,
    ipiv2: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhesv_aa_2stage_.unwrap()(
        uplo, n, nrhs, a, lda, tb, ltb, ipiv, ipiv2, b, ldb, work, lwork, info,
    )
}

pub unsafe fn zhpevd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhpevd_.unwrap()(
        jobz, uplo, n, ap, w, z, ldz, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn zpprfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    afp: *const __LAPACK_double_complex,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zpprfs_.unwrap()(
        uplo, n, nrhs, ap, afp, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn zsysv_aa_2stage_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    tb: *mut __LAPACK_double_complex,
    ltb: *const lapack_int,
    ipiv: *mut lapack_int,
    ipiv2: *mut lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zsysv_aa_2stage_.unwrap()(
        uplo, n, nrhs, a, lda, tb, ltb, ipiv, ipiv2, b, ldb, work, lwork, info,
    )
}

pub unsafe fn zunbdb6_(
    m1: *const lapack_int,
    m2: *const lapack_int,
    n: *const lapack_int,
    x1: *mut __LAPACK_double_complex,
    incx1: *const lapack_int,
    x2: *mut __LAPACK_double_complex,
    incx2: *const lapack_int,
    q1: *const __LAPACK_double_complex,
    ldq1: *const lapack_int,
    q2: *const __LAPACK_double_complex,
    ldq2: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunbdb6_.unwrap()(
        m1, m2, n, x1, incx1, x2, incx2, q1, ldq1, q2, ldq2, work, lwork, info,
    )
}

pub unsafe fn zunbdb5_(
    m1: *const lapack_int,
    m2: *const lapack_int,
    n: *const lapack_int,
    x1: *mut __LAPACK_double_complex,
    incx1: *const lapack_int,
    x2: *mut __LAPACK_double_complex,
    incx2: *const lapack_int,
    q1: *const __LAPACK_double_complex,
    ldq1: *const lapack_int,
    q2: *const __LAPACK_double_complex,
    ldq2: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunbdb5_.unwrap()(
        m1, m2, n, x1, incx1, x2, incx2, q1, ldq1, q2, ldq2, work, lwork, info,
    )
}

pub unsafe fn cla_gbrcond_c_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    afb: *const __LAPACK_float_complex,
    ldafb: *const lapack_int,
    ipiv: *const lapack_int,
    c: *const f32,
    capply: *const lapack_int,
    info: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
) -> f32 {
    dyload_lib().cla_gbrcond_c_.unwrap()(
        trans, n, kl, ku, ab, ldab, afb, ldafb, ipiv, c, capply, info, work, rwork,
    )
}

pub unsafe fn sla_gbrcond_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    afb: *const f32,
    ldafb: *const lapack_int,
    ipiv: *const lapack_int,
    cmode: *const lapack_int,
    c: *const f32,
    info: *mut lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
) -> f32 {
    dyload_lib().sla_gbrcond_.unwrap()(
        trans, n, kl, ku, ab, ldab, afb, ldafb, ipiv, cmode, c, info, work, iwork,
    )
}

pub unsafe fn dla_gbrcond_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    afb: *const f64,
    ldafb: *const lapack_int,
    ipiv: *const lapack_int,
    cmode: *const lapack_int,
    c: *const f64,
    info: *mut lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
) -> f64 {
    dyload_lib().dla_gbrcond_.unwrap()(
        trans, n, kl, ku, ab, ldab, afb, ldafb, ipiv, cmode, c, info, work, iwork,
    )
}

pub unsafe fn zla_gbrcond_c_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    afb: *const __LAPACK_double_complex,
    ldafb: *const lapack_int,
    ipiv: *const lapack_int,
    c: *const f64,
    capply: *const lapack_int,
    info: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
) -> f64 {
    dyload_lib().zla_gbrcond_c_.unwrap()(
        trans, n, kl, ku, ab, ldab, afb, ldafb, ipiv, c, capply, info, work, rwork,
    )
}

pub unsafe fn cbdsqr_(
    uplo: *const c_char,
    n: *const lapack_int,
    ncvt: *const lapack_int,
    nru: *const lapack_int,
    ncc: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    vt: *mut __LAPACK_float_complex,
    ldvt: *const lapack_int,
    u: *mut __LAPACK_float_complex,
    ldu: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cbdsqr_.unwrap()(
        uplo, n, ncvt, nru, ncc, d, e, vt, ldvt, u, ldu, c, ldc, rwork, info,
    )
}

pub unsafe fn clarfb_(
    side: *const c_char,
    trans: *const c_char,
    direct: *const c_char,
    storev: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    v: *const __LAPACK_float_complex,
    ldv: *const lapack_int,
    t: *const __LAPACK_float_complex,
    ldt: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    ldwork: *const lapack_int,
) {
    dyload_lib().clarfb_.unwrap()(
        side, trans, direct, storev, m, n, k, v, ldv, t, ldt, c, ldc, work, ldwork,
    )
}

pub unsafe fn claqr4_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut __LAPACK_float_complex,
    ldh: *const lapack_int,
    w: *mut __LAPACK_float_complex,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().claqr4_.unwrap()(
        wantt, wantz, n, ilo, ihi, h, ldh, w, iloz, ihiz, z, ldz, work, lwork, info,
    )
}

pub unsafe fn claqr0_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut __LAPACK_float_complex,
    ldh: *const lapack_int,
    w: *mut __LAPACK_float_complex,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().claqr0_.unwrap()(
        wantt, wantz, n, ilo, ihi, h, ldh, w, iloz, ihiz, z, ldz, work, lwork, info,
    )
}

pub unsafe fn ctrsen_(
    job: *const c_char,
    compq: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    w: *mut __LAPACK_float_complex,
    m: *mut lapack_int,
    s: *mut f32,
    sep: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctrsen_.unwrap()(
        job, compq, select, n, t, ldt, q, ldq, w, m, s, sep, work, lwork, info,
    )
}

pub unsafe fn cgees_(
    jobvs: *const c_char,
    sort: *const c_char,
    select: __LAPACK_cgees_func_ptr,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    sdim: *mut lapack_int,
    w: *mut __LAPACK_float_complex,
    vs: *mut __LAPACK_float_complex,
    ldvs: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgees_.unwrap()(
        jobvs, sort, select, n, a, lda, sdim, w, vs, ldvs, work, lwork, rwork, bwork, info,
    )
}

pub unsafe fn sbdsqr_(
    uplo: *const c_char,
    n: *const lapack_int,
    ncvt: *const lapack_int,
    nru: *const lapack_int,
    ncc: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    vt: *mut f32,
    ldvt: *const lapack_int,
    u: *mut f32,
    ldu: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sbdsqr_.unwrap()(
        uplo, n, ncvt, nru, ncc, d, e, vt, ldvt, u, ldu, c, ldc, work, info,
    )
}

pub unsafe fn cgelsd_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    s: *mut f32,
    rcond: *const f32,
    rank: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgelsd_.unwrap()(
        m, n, nrhs, a, lda, b, ldb, s, rcond, rank, work, lwork, rwork, iwork, info,
    )
}

pub unsafe fn cgesdd_(
    jobz: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    s: *mut f32,
    u: *mut __LAPACK_float_complex,
    ldu: *const lapack_int,
    vt: *mut __LAPACK_float_complex,
    ldvt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgesdd_.unwrap()(
        jobz, m, n, a, lda, s, u, ldu, vt, ldvt, work, lwork, rwork, iwork, info,
    )
}

pub unsafe fn cgesvd_(
    jobu: *const c_char,
    jobvt: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    s: *mut f32,
    u: *mut __LAPACK_float_complex,
    ldu: *const lapack_int,
    vt: *mut __LAPACK_float_complex,
    ldvt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgesvd_.unwrap()(
        jobu, jobvt, m, n, a, lda, s, u, ldu, vt, ldvt, work, lwork, rwork, info,
    )
}

pub unsafe fn chb2st_kernels_(
    uplo: *const c_char,
    wantz: *const lapack_int,
    ttype: *const lapack_int,
    st: *const lapack_int,
    ed: *const lapack_int,
    sweep: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    ib: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    tau: *mut __LAPACK_float_complex,
    ldvt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
) {
    dyload_lib().chb2st_kernels_.unwrap()(
        uplo, wantz, ttype, st, ed, sweep, n, nb, ib, a, lda, v, tau, ldvt, work,
    )
}

pub unsafe fn chbgv_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    bb: *mut __LAPACK_float_complex,
    ldbb: *const lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().chbgv_.unwrap()(
        jobz, uplo, n, ka, kb, ab, ldab, bb, ldbb, w, z, ldz, work, rwork, info,
    )
}

pub unsafe fn chprfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    afp: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().chprfs_.unwrap()(
        uplo, n, nrhs, ap, afp, ipiv, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn clatrs3_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    scale: *mut f32,
    cnorm: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clatrs3_.unwrap()(
        uplo, trans, diag, normin, n, nrhs, a, lda, x, ldx, scale, cnorm, work, lwork, info,
    )
}

pub unsafe fn csprfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    afp: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().csprfs_.unwrap()(
        uplo, n, nrhs, ap, afp, ipiv, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn ctprfs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *const __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ctprfs_.unwrap()(
        uplo, trans, diag, n, nrhs, ap, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn ctrevc_(
    side: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    vl: *mut __LAPACK_float_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_float_complex,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ctrevc_.unwrap()(
        side, howmny, select, n, t, ldt, vl, ldvl, vr, ldvr, mm, m, work, rwork, info,
    )
}

pub unsafe fn ctrsyl3_(
    trana: *const c_char,
    tranb: *const c_char,
    isgn: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    scale: *mut f32,
    swork: *mut f32,
    ldswork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctrsyl3_.unwrap()(
        trana, tranb, isgn, m, n, a, lda, b, ldb, c, ldc, scale, swork, ldswork, info,
    )
}

pub unsafe fn cunbdb1_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_float_complex,
    ldx11: *const lapack_int,
    x21: *mut __LAPACK_float_complex,
    ldx21: *const lapack_int,
    theta: *mut f32,
    phi: *mut f32,
    taup1: *mut __LAPACK_float_complex,
    taup2: *mut __LAPACK_float_complex,
    tauq1: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunbdb1_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, work, lwork, info,
    )
}

pub unsafe fn cunbdb2_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_float_complex,
    ldx11: *const lapack_int,
    x21: *mut __LAPACK_float_complex,
    ldx21: *const lapack_int,
    theta: *mut f32,
    phi: *mut f32,
    taup1: *mut __LAPACK_float_complex,
    taup2: *mut __LAPACK_float_complex,
    tauq1: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunbdb2_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, work, lwork, info,
    )
}

pub unsafe fn cunbdb3_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_float_complex,
    ldx11: *const lapack_int,
    x21: *mut __LAPACK_float_complex,
    ldx21: *const lapack_int,
    theta: *mut f32,
    phi: *mut f32,
    taup1: *mut __LAPACK_float_complex,
    taup2: *mut __LAPACK_float_complex,
    tauq1: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunbdb3_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, work, lwork, info,
    )
}

pub unsafe fn dbdsqr_(
    uplo: *const c_char,
    n: *const lapack_int,
    ncvt: *const lapack_int,
    nru: *const lapack_int,
    ncc: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    vt: *mut f64,
    ldvt: *const lapack_int,
    u: *mut f64,
    ldu: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dbdsqr_.unwrap()(
        uplo, n, ncvt, nru, ncc, d, e, vt, ldvt, u, ldu, c, ldc, work, info,
    )
}

pub unsafe fn dlarfb_(
    side: *const c_char,
    trans: *const c_char,
    direct: *const c_char,
    storev: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    v: *const f64,
    ldv: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    ldwork: *const lapack_int,
) {
    dyload_lib().dlarfb_.unwrap()(
        side, trans, direct, storev, m, n, k, v, ldv, t, ldt, c, ldc, work, ldwork,
    )
}

pub unsafe fn dgees_(
    jobvs: *const c_char,
    sort: *const c_char,
    select: __LAPACK_dgees_func_ptr,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    sdim: *mut lapack_int,
    wr: *mut f64,
    wi: *mut f64,
    vs: *mut f64,
    ldvs: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgees_.unwrap()(
        jobvs, sort, select, n, a, lda, sdim, wr, wi, vs, ldvs, work, lwork, bwork, info,
    )
}

pub unsafe fn dtrevc3_(
    side: *const c_char,
    howmny: *const c_char,
    select: *mut lapack_int,
    n: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    vl: *mut f64,
    ldvl: *const lapack_int,
    vr: *mut f64,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtrevc3_.unwrap()(
        side, howmny, select, n, t, ldt, vl, ldvl, vr, ldvr, mm, m, work, lwork, info,
    )
}

pub unsafe fn dlatrs3_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    scale: *mut f64,
    cnorm: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlatrs3_.unwrap()(
        uplo, trans, diag, normin, n, nrhs, a, lda, x, ldx, scale, cnorm, work, lwork, info,
    )
}

pub unsafe fn dorbdb1_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f64,
    ldx11: *const lapack_int,
    x21: *mut f64,
    ldx21: *const lapack_int,
    theta: *mut f64,
    phi: *mut f64,
    taup1: *mut f64,
    taup2: *mut f64,
    tauq1: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorbdb1_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, work, lwork, info,
    )
}

pub unsafe fn dorbdb2_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f64,
    ldx11: *const lapack_int,
    x21: *mut f64,
    ldx21: *const lapack_int,
    theta: *mut f64,
    phi: *mut f64,
    taup1: *mut f64,
    taup2: *mut f64,
    tauq1: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorbdb2_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, work, lwork, info,
    )
}

pub unsafe fn dorbdb3_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f64,
    ldx11: *const lapack_int,
    x21: *mut f64,
    ldx21: *const lapack_int,
    theta: *mut f64,
    phi: *mut f64,
    taup1: *mut f64,
    taup2: *mut f64,
    tauq1: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorbdb3_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, work, lwork, info,
    )
}

pub unsafe fn dsb2st_kernels_(
    uplo: *const c_char,
    wantz: *const lapack_int,
    ttype: *const lapack_int,
    st: *const lapack_int,
    ed: *const lapack_int,
    sweep: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    ib: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    v: *mut f64,
    tau: *mut f64,
    ldvt: *const lapack_int,
    work: *mut f64,
) {
    dyload_lib().dsb2st_kernels_.unwrap()(
        uplo, wantz, ttype, st, ed, sweep, n, nb, ib, a, lda, v, tau, ldvt, work,
    )
}

pub unsafe fn dsprfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f64,
    afp: *const f64,
    ipiv: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsprfs_.unwrap()(
        uplo, n, nrhs, ap, afp, ipiv, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn dtprfs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f64,
    b: *const f64,
    ldb: *const lapack_int,
    x: *const f64,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtprfs_.unwrap()(
        uplo, trans, diag, n, nrhs, ap, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn slarfb_(
    side: *const c_char,
    trans: *const c_char,
    direct: *const c_char,
    storev: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    v: *const f32,
    ldv: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    ldwork: *const lapack_int,
) {
    dyload_lib().slarfb_.unwrap()(
        side, trans, direct, storev, m, n, k, v, ldv, t, ldt, c, ldc, work, ldwork,
    )
}

pub unsafe fn sgees_(
    jobvs: *const c_char,
    sort: *const c_char,
    select: __LAPACK_sgees_func_ptr,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    sdim: *mut lapack_int,
    wr: *mut f32,
    wi: *mut f32,
    vs: *mut f32,
    ldvs: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgees_.unwrap()(
        jobvs, sort, select, n, a, lda, sdim, wr, wi, vs, ldvs, work, lwork, bwork, info,
    )
}

pub unsafe fn strevc3_(
    side: *const c_char,
    howmny: *const c_char,
    select: *mut lapack_int,
    n: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    vl: *mut f32,
    ldvl: *const lapack_int,
    vr: *mut f32,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().strevc3_.unwrap()(
        side, howmny, select, n, t, ldt, vl, ldvl, vr, ldvr, mm, m, work, lwork, info,
    )
}

pub unsafe fn slatrs3_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    scale: *mut f32,
    cnorm: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slatrs3_.unwrap()(
        uplo, trans, diag, normin, n, nrhs, a, lda, x, ldx, scale, cnorm, work, lwork, info,
    )
}

pub unsafe fn sorbdb1_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f32,
    ldx11: *const lapack_int,
    x21: *mut f32,
    ldx21: *const lapack_int,
    theta: *mut f32,
    phi: *mut f32,
    taup1: *mut f32,
    taup2: *mut f32,
    tauq1: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorbdb1_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, work, lwork, info,
    )
}

pub unsafe fn sorbdb2_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f32,
    ldx11: *const lapack_int,
    x21: *mut f32,
    ldx21: *const lapack_int,
    theta: *mut f32,
    phi: *mut f32,
    taup1: *mut f32,
    taup2: *mut f32,
    tauq1: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorbdb2_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, work, lwork, info,
    )
}

pub unsafe fn sorbdb3_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f32,
    ldx11: *const lapack_int,
    x21: *mut f32,
    ldx21: *const lapack_int,
    theta: *mut f32,
    phi: *mut f32,
    taup1: *mut f32,
    taup2: *mut f32,
    tauq1: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorbdb3_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, work, lwork, info,
    )
}

pub unsafe fn ssb2st_kernels_(
    uplo: *const c_char,
    wantz: *const lapack_int,
    ttype: *const lapack_int,
    st: *const lapack_int,
    ed: *const lapack_int,
    sweep: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    ib: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    v: *mut f32,
    tau: *mut f32,
    ldvt: *const lapack_int,
    work: *mut f32,
) {
    dyload_lib().ssb2st_kernels_.unwrap()(
        uplo, wantz, ttype, st, ed, sweep, n, nb, ib, a, lda, v, tau, ldvt, work,
    )
}

pub unsafe fn ssprfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f32,
    afp: *const f32,
    ipiv: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssprfs_.unwrap()(
        uplo, n, nrhs, ap, afp, ipiv, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn stprfs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f32,
    b: *const f32,
    ldb: *const lapack_int,
    x: *const f32,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stprfs_.unwrap()(
        uplo, trans, diag, n, nrhs, ap, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn zbdsqr_(
    uplo: *const c_char,
    n: *const lapack_int,
    ncvt: *const lapack_int,
    nru: *const lapack_int,
    ncc: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    vt: *mut __LAPACK_double_complex,
    ldvt: *const lapack_int,
    u: *mut __LAPACK_double_complex,
    ldu: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zbdsqr_.unwrap()(
        uplo, n, ncvt, nru, ncc, d, e, vt, ldvt, u, ldu, c, ldc, rwork, info,
    )
}

pub unsafe fn zlarfb_(
    side: *const c_char,
    trans: *const c_char,
    direct: *const c_char,
    storev: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    v: *const __LAPACK_double_complex,
    ldv: *const lapack_int,
    t: *const __LAPACK_double_complex,
    ldt: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    ldwork: *const lapack_int,
) {
    dyload_lib().zlarfb_.unwrap()(
        side, trans, direct, storev, m, n, k, v, ldv, t, ldt, c, ldc, work, ldwork,
    )
}

pub unsafe fn zlaqr4_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut __LAPACK_double_complex,
    ldh: *const lapack_int,
    w: *mut __LAPACK_double_complex,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlaqr4_.unwrap()(
        wantt, wantz, n, ilo, ihi, h, ldh, w, iloz, ihiz, z, ldz, work, lwork, info,
    )
}

pub unsafe fn zlaqr0_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut __LAPACK_double_complex,
    ldh: *const lapack_int,
    w: *mut __LAPACK_double_complex,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlaqr0_.unwrap()(
        wantt, wantz, n, ilo, ihi, h, ldh, w, iloz, ihiz, z, ldz, work, lwork, info,
    )
}

pub unsafe fn ztrsen_(
    job: *const c_char,
    compq: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    w: *mut __LAPACK_double_complex,
    m: *mut lapack_int,
    s: *mut f64,
    sep: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztrsen_.unwrap()(
        job, compq, select, n, t, ldt, q, ldq, w, m, s, sep, work, lwork, info,
    )
}

pub unsafe fn zgees_(
    jobvs: *const c_char,
    sort: *const c_char,
    select: __LAPACK_zgees_func_ptr,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    sdim: *mut lapack_int,
    w: *mut __LAPACK_double_complex,
    vs: *mut __LAPACK_double_complex,
    ldvs: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgees_.unwrap()(
        jobvs, sort, select, n, a, lda, sdim, w, vs, ldvs, work, lwork, rwork, bwork, info,
    )
}

pub unsafe fn zgelsd_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    s: *mut f64,
    rcond: *const f64,
    rank: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgelsd_.unwrap()(
        m, n, nrhs, a, lda, b, ldb, s, rcond, rank, work, lwork, rwork, iwork, info,
    )
}

pub unsafe fn zgesdd_(
    jobz: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    s: *mut f64,
    u: *mut __LAPACK_double_complex,
    ldu: *const lapack_int,
    vt: *mut __LAPACK_double_complex,
    ldvt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgesdd_.unwrap()(
        jobz, m, n, a, lda, s, u, ldu, vt, ldvt, work, lwork, rwork, iwork, info,
    )
}

pub unsafe fn zgesvd_(
    jobu: *const c_char,
    jobvt: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    s: *mut f64,
    u: *mut __LAPACK_double_complex,
    ldu: *const lapack_int,
    vt: *mut __LAPACK_double_complex,
    ldvt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgesvd_.unwrap()(
        jobu, jobvt, m, n, a, lda, s, u, ldu, vt, ldvt, work, lwork, rwork, info,
    )
}

pub unsafe fn zhb2st_kernels_(
    uplo: *const c_char,
    wantz: *const lapack_int,
    ttype: *const lapack_int,
    st: *const lapack_int,
    ed: *const lapack_int,
    sweep: *const lapack_int,
    n: *const lapack_int,
    nb: *const lapack_int,
    ib: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    tau: *mut __LAPACK_double_complex,
    ldvt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
) {
    dyload_lib().zhb2st_kernels_.unwrap()(
        uplo, wantz, ttype, st, ed, sweep, n, nb, ib, a, lda, v, tau, ldvt, work,
    )
}

pub unsafe fn zhbgv_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    bb: *mut __LAPACK_double_complex,
    ldbb: *const lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zhbgv_.unwrap()(
        jobz, uplo, n, ka, kb, ab, ldab, bb, ldbb, w, z, ldz, work, rwork, info,
    )
}

pub unsafe fn zhprfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    afp: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zhprfs_.unwrap()(
        uplo, n, nrhs, ap, afp, ipiv, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn zlatrs3_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    normin: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    scale: *mut f64,
    cnorm: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlatrs3_.unwrap()(
        uplo, trans, diag, normin, n, nrhs, a, lda, x, ldx, scale, cnorm, work, lwork, info,
    )
}

pub unsafe fn zsprfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    afp: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zsprfs_.unwrap()(
        uplo, n, nrhs, ap, afp, ipiv, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn ztprfs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *const __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().ztprfs_.unwrap()(
        uplo, trans, diag, n, nrhs, ap, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn ztrevc_(
    side: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    vl: *mut __LAPACK_double_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_double_complex,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().ztrevc_.unwrap()(
        side, howmny, select, n, t, ldt, vl, ldvl, vr, ldvr, mm, m, work, rwork, info,
    )
}

pub unsafe fn ztrsyl3_(
    trana: *const c_char,
    tranb: *const c_char,
    isgn: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    scale: *mut f64,
    swork: *mut f64,
    ldswork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztrsyl3_.unwrap()(
        trana, tranb, isgn, m, n, a, lda, b, ldb, c, ldc, scale, swork, ldswork, info,
    )
}

pub unsafe fn zunbdb1_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_double_complex,
    ldx11: *const lapack_int,
    x21: *mut __LAPACK_double_complex,
    ldx21: *const lapack_int,
    theta: *mut f64,
    phi: *mut f64,
    taup1: *mut __LAPACK_double_complex,
    taup2: *mut __LAPACK_double_complex,
    tauq1: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunbdb1_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, work, lwork, info,
    )
}

pub unsafe fn zunbdb2_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_double_complex,
    ldx11: *const lapack_int,
    x21: *mut __LAPACK_double_complex,
    ldx21: *const lapack_int,
    theta: *mut f64,
    phi: *mut f64,
    taup1: *mut __LAPACK_double_complex,
    taup2: *mut __LAPACK_double_complex,
    tauq1: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunbdb2_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, work, lwork, info,
    )
}

pub unsafe fn zunbdb3_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_double_complex,
    ldx11: *const lapack_int,
    x21: *mut __LAPACK_double_complex,
    ldx21: *const lapack_int,
    theta: *mut f64,
    phi: *mut f64,
    taup1: *mut __LAPACK_double_complex,
    taup2: *mut __LAPACK_double_complex,
    tauq1: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunbdb3_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, work, lwork, info,
    )
}

pub unsafe fn cgesvj_(
    joba: *const c_char,
    jobu: *const c_char,
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    sva: *mut f32,
    mv: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    cwork: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgesvj_.unwrap()(
        joba, jobu, jobv, m, n, a, lda, sva, mv, v, ldv, cwork, lwork, rwork, lrwork, info,
    )
}

pub unsafe fn slasdq_(
    uplo: *const c_char,
    sqre: *const lapack_int,
    n: *const lapack_int,
    ncvt: *const lapack_int,
    nru: *const lapack_int,
    ncc: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    vt: *mut f32,
    ldvt: *const lapack_int,
    u: *mut f32,
    ldu: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slasdq_.unwrap()(
        uplo, sqre, n, ncvt, nru, ncc, d, e, vt, ldvt, u, ldu, c, ldc, work, info,
    )
}

pub unsafe fn clarzb_(
    side: *const c_char,
    trans: *const c_char,
    direct: *const c_char,
    storev: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    ldwork: *const lapack_int,
) {
    dyload_lib().clarzb_.unwrap()(
        side, trans, direct, storev, m, n, k, l, v, ldv, t, ldt, c, ldc, work, ldwork,
    )
}

pub unsafe fn clamswlq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *const __LAPACK_float_complex,
    ldt: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clamswlq_.unwrap()(
        side, trans, m, n, k, mb, nb, a, lda, t, ldt, c, ldc, work, lwork, info,
    )
}

pub unsafe fn clamtsqr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    t: *const __LAPACK_float_complex,
    ldt: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clamtsqr_.unwrap()(
        side, trans, m, n, k, mb, nb, a, lda, t, ldt, c, ldc, work, lwork, info,
    )
}

pub unsafe fn cgghd3_(
    compq: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgghd3_.unwrap()(
        compq, compz, n, ilo, ihi, a, lda, b, ldb, q, ldq, z, ldz, work, lwork, info,
    )
}

pub unsafe fn chbevd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chbevd_.unwrap()(
        jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn chbevd_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chbevd_2stage_.unwrap()(
        jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn chegvd_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    w: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chegvd_.unwrap()(
        itype, jobz, uplo, n, a, lda, b, ldb, w, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn chpgvd_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    bp: *mut __LAPACK_float_complex,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chpgvd_.unwrap()(
        itype, jobz, uplo, n, ap, bp, w, z, ldz, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn cporfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cporfs_.unwrap()(
        uplo, n, nrhs, a, lda, af, ldaf, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn cptrfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f32,
    e: *const __LAPACK_float_complex,
    df: *const f32,
    ef: *const __LAPACK_float_complex,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cptrfs_.unwrap()(
        uplo, n, nrhs, d, e, df, ef, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn ctrrfs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *const __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ctrrfs_.unwrap()(
        uplo, trans, diag, n, nrhs, a, lda, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn cunbdb4_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_float_complex,
    ldx11: *const lapack_int,
    x21: *mut __LAPACK_float_complex,
    ldx21: *const lapack_int,
    theta: *mut f32,
    phi: *mut f32,
    taup1: *mut __LAPACK_float_complex,
    taup2: *mut __LAPACK_float_complex,
    tauq1: *mut __LAPACK_float_complex,
    phantom: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunbdb4_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, phantom, work, lwork,
        info,
    )
}

pub unsafe fn dlasdq_(
    uplo: *const c_char,
    sqre: *const lapack_int,
    n: *const lapack_int,
    ncvt: *const lapack_int,
    nru: *const lapack_int,
    ncc: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    vt: *mut f64,
    ldvt: *const lapack_int,
    u: *mut f64,
    ldu: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlasdq_.unwrap()(
        uplo, sqre, n, ncvt, nru, ncc, d, e, vt, ldvt, u, ldu, c, ldc, work, info,
    )
}

pub unsafe fn dlasy2_(
    ltranl: *const lapack_int,
    ltranr: *const lapack_int,
    isgn: *const lapack_int,
    n1: *const lapack_int,
    n2: *const lapack_int,
    tl: *const f64,
    ldtl: *const lapack_int,
    tr: *const f64,
    ldtr: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    scale: *mut f64,
    x: *mut f64,
    ldx: *const lapack_int,
    xnorm: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlasy2_.unwrap()(
        ltranl, ltranr, isgn, n1, n2, tl, ldtl, tr, ldtr, b, ldb, scale, x, ldx, xnorm, info,
    )
}

pub unsafe fn dlaqr4_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut f64,
    ldh: *const lapack_int,
    wr: *mut f64,
    wi: *mut f64,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaqr4_.unwrap()(
        wantt, wantz, n, ilo, ihi, h, ldh, wr, wi, iloz, ihiz, z, ldz, work, lwork, info,
    )
}

pub unsafe fn dlaqr0_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut f64,
    ldh: *const lapack_int,
    wr: *mut f64,
    wi: *mut f64,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaqr0_.unwrap()(
        wantt, wantz, n, ilo, ihi, h, ldh, wr, wi, iloz, ihiz, z, ldz, work, lwork, info,
    )
}

pub unsafe fn dtgevc_(
    side: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    s: *const f64,
    lds: *const lapack_int,
    p: *const f64,
    ldp: *const lapack_int,
    vl: *mut f64,
    ldvl: *const lapack_int,
    vr: *mut f64,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtgevc_.unwrap()(
        side, howmny, select, n, s, lds, p, ldp, vl, ldvl, vr, ldvr, mm, m, work, info,
    )
}

pub unsafe fn dlarzb_(
    side: *const c_char,
    trans: *const c_char,
    direct: *const c_char,
    storev: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    v: *const f64,
    ldv: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    ldwork: *const lapack_int,
) {
    dyload_lib().dlarzb_.unwrap()(
        side, trans, direct, storev, m, n, k, l, v, ldv, t, ldt, c, ldc, work, ldwork,
    )
}

pub unsafe fn dlamswlq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlamswlq_.unwrap()(
        side, trans, m, n, k, mb, nb, a, lda, t, ldt, c, ldc, work, lwork, info,
    )
}

pub unsafe fn dlamtsqr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlamtsqr_.unwrap()(
        side, trans, m, n, k, mb, nb, a, lda, t, ldt, c, ldc, work, lwork, info,
    )
}

pub unsafe fn dtgexc_(
    wantq: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    ifst: *mut lapack_int,
    ilst: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtgexc_.unwrap()(
        wantq, wantz, n, a, lda, b, ldb, q, ldq, z, ldz, ifst, ilst, work, lwork, info,
    )
}

pub unsafe fn dgghd3_(
    compq: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgghd3_.unwrap()(
        compq, compz, n, ilo, ihi, a, lda, b, ldb, q, ldq, z, ldz, work, lwork, info,
    )
}

pub unsafe fn dlaein_(
    rightv: *const lapack_int,
    noinit: *const lapack_int,
    n: *const lapack_int,
    h: *const f64,
    ldh: *const lapack_int,
    wr: *const f64,
    wi: *const f64,
    vr: *mut f64,
    vi: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    eps3: *const f64,
    smlnum: *const f64,
    bignum: *const f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlaein_.unwrap()(
        rightv, noinit, n, h, ldh, wr, wi, vr, vi, b, ldb, work, eps3, smlnum, bignum, info,
    )
}

pub unsafe fn dorbdb4_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f64,
    ldx11: *const lapack_int,
    x21: *mut f64,
    ldx21: *const lapack_int,
    theta: *mut f64,
    phi: *mut f64,
    taup1: *mut f64,
    taup2: *mut f64,
    tauq1: *mut f64,
    phantom: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorbdb4_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, phantom, work, lwork,
        info,
    )
}

pub unsafe fn dporfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    af: *const f64,
    ldaf: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dporfs_.unwrap()(
        uplo, n, nrhs, a, lda, af, ldaf, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn dptsvx_(
    fact: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f64,
    e: *const f64,
    df: *mut f64,
    ef: *mut f64,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dptsvx_.unwrap()(
        fact, n, nrhs, d, e, df, ef, b, ldb, x, ldx, rcond, ferr, berr, work, info,
    )
}

pub unsafe fn dtrrfs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *const f64,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtrrfs_.unwrap()(
        uplo, trans, diag, n, nrhs, a, lda, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn slasy2_(
    ltranl: *const lapack_int,
    ltranr: *const lapack_int,
    isgn: *const lapack_int,
    n1: *const lapack_int,
    n2: *const lapack_int,
    tl: *const f32,
    ldtl: *const lapack_int,
    tr: *const f32,
    ldtr: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    scale: *mut f32,
    x: *mut f32,
    ldx: *const lapack_int,
    xnorm: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slasy2_.unwrap()(
        ltranl, ltranr, isgn, n1, n2, tl, ldtl, tr, ldtr, b, ldb, scale, x, ldx, xnorm, info,
    )
}

pub unsafe fn slaqr4_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut f32,
    ldh: *const lapack_int,
    wr: *mut f32,
    wi: *mut f32,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaqr4_.unwrap()(
        wantt, wantz, n, ilo, ihi, h, ldh, wr, wi, iloz, ihiz, z, ldz, work, lwork, info,
    )
}

pub unsafe fn slaqr0_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut f32,
    ldh: *const lapack_int,
    wr: *mut f32,
    wi: *mut f32,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaqr0_.unwrap()(
        wantt, wantz, n, ilo, ihi, h, ldh, wr, wi, iloz, ihiz, z, ldz, work, lwork, info,
    )
}

pub unsafe fn stgevc_(
    side: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    s: *const f32,
    lds: *const lapack_int,
    p: *const f32,
    ldp: *const lapack_int,
    vl: *mut f32,
    ldvl: *const lapack_int,
    vr: *mut f32,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().stgevc_.unwrap()(
        side, howmny, select, n, s, lds, p, ldp, vl, ldvl, vr, ldvr, mm, m, work, info,
    )
}

pub unsafe fn slarzb_(
    side: *const c_char,
    trans: *const c_char,
    direct: *const c_char,
    storev: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    v: *const f32,
    ldv: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    ldwork: *const lapack_int,
) {
    dyload_lib().slarzb_.unwrap()(
        side, trans, direct, storev, m, n, k, l, v, ldv, t, ldt, c, ldc, work, ldwork,
    )
}

pub unsafe fn slamswlq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slamswlq_.unwrap()(
        side, trans, m, n, k, mb, nb, a, lda, t, ldt, c, ldc, work, lwork, info,
    )
}

pub unsafe fn slamtsqr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slamtsqr_.unwrap()(
        side, trans, m, n, k, mb, nb, a, lda, t, ldt, c, ldc, work, lwork, info,
    )
}

pub unsafe fn stgexc_(
    wantq: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    ifst: *mut lapack_int,
    ilst: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stgexc_.unwrap()(
        wantq, wantz, n, a, lda, b, ldb, q, ldq, z, ldz, ifst, ilst, work, lwork, info,
    )
}

pub unsafe fn sgghd3_(
    compq: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgghd3_.unwrap()(
        compq, compz, n, ilo, ihi, a, lda, b, ldb, q, ldq, z, ldz, work, lwork, info,
    )
}

pub unsafe fn slaein_(
    rightv: *const lapack_int,
    noinit: *const lapack_int,
    n: *const lapack_int,
    h: *const f32,
    ldh: *const lapack_int,
    wr: *const f32,
    wi: *const f32,
    vr: *mut f32,
    vi: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    eps3: *const f32,
    smlnum: *const f32,
    bignum: *const f32,
    info: *mut lapack_int,
) {
    dyload_lib().slaein_.unwrap()(
        rightv, noinit, n, h, ldh, wr, wi, vr, vi, b, ldb, work, eps3, smlnum, bignum, info,
    )
}

pub unsafe fn sorbdb4_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f32,
    ldx11: *const lapack_int,
    x21: *mut f32,
    ldx21: *const lapack_int,
    theta: *mut f32,
    phi: *mut f32,
    taup1: *mut f32,
    taup2: *mut f32,
    tauq1: *mut f32,
    phantom: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorbdb4_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, phantom, work, lwork,
        info,
    )
}

pub unsafe fn sporfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    af: *const f32,
    ldaf: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sporfs_.unwrap()(
        uplo, n, nrhs, a, lda, af, ldaf, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn sptsvx_(
    fact: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f32,
    e: *const f32,
    df: *mut f32,
    ef: *mut f32,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sptsvx_.unwrap()(
        fact, n, nrhs, d, e, df, ef, b, ldb, x, ldx, rcond, ferr, berr, work, info,
    )
}

pub unsafe fn strrfs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    x: *const f32,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().strrfs_.unwrap()(
        uplo, trans, diag, n, nrhs, a, lda, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn zgesvj_(
    joba: *const c_char,
    jobu: *const c_char,
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    sva: *mut f64,
    mv: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    cwork: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgesvj_.unwrap()(
        joba, jobu, jobv, m, n, a, lda, sva, mv, v, ldv, cwork, lwork, rwork, lrwork, info,
    )
}

pub unsafe fn zlarzb_(
    side: *const c_char,
    trans: *const c_char,
    direct: *const c_char,
    storev: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    ldwork: *const lapack_int,
) {
    dyload_lib().zlarzb_.unwrap()(
        side, trans, direct, storev, m, n, k, l, v, ldv, t, ldt, c, ldc, work, ldwork,
    )
}

pub unsafe fn zlamswlq_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *const __LAPACK_double_complex,
    ldt: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlamswlq_.unwrap()(
        side, trans, m, n, k, mb, nb, a, lda, t, ldt, c, ldc, work, lwork, info,
    )
}

pub unsafe fn zlamtsqr_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    mb: *const lapack_int,
    nb: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    t: *const __LAPACK_double_complex,
    ldt: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlamtsqr_.unwrap()(
        side, trans, m, n, k, mb, nb, a, lda, t, ldt, c, ldc, work, lwork, info,
    )
}

pub unsafe fn zgghd3_(
    compq: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgghd3_.unwrap()(
        compq, compz, n, ilo, ihi, a, lda, b, ldb, q, ldq, z, ldz, work, lwork, info,
    )
}

pub unsafe fn zhbevd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhbevd_.unwrap()(
        jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn zhbevd_2stage_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhbevd_2stage_.unwrap()(
        jobz, uplo, n, kd, ab, ldab, w, z, ldz, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn zhegvd_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    w: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhegvd_.unwrap()(
        itype, jobz, uplo, n, a, lda, b, ldb, w, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn zhpgvd_(
    itype: *const lapack_int,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    bp: *mut __LAPACK_double_complex,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhpgvd_.unwrap()(
        itype, jobz, uplo, n, ap, bp, w, z, ldz, work, lwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn zporfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zporfs_.unwrap()(
        uplo, n, nrhs, a, lda, af, ldaf, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn zptrfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f64,
    e: *const __LAPACK_double_complex,
    df: *const f64,
    ef: *const __LAPACK_double_complex,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zptrfs_.unwrap()(
        uplo, n, nrhs, d, e, df, ef, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn ztrrfs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *const __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().ztrrfs_.unwrap()(
        uplo, trans, diag, n, nrhs, a, lda, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn zunbdb4_(
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_double_complex,
    ldx11: *const lapack_int,
    x21: *mut __LAPACK_double_complex,
    ldx21: *const lapack_int,
    theta: *mut f64,
    phi: *mut f64,
    taup1: *mut __LAPACK_double_complex,
    taup2: *mut __LAPACK_double_complex,
    tauq1: *mut __LAPACK_double_complex,
    phantom: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunbdb4_.unwrap()(
        m, p, q, x11, ldx11, x21, ldx21, theta, phi, taup1, taup2, tauq1, phantom, work, lwork,
        info,
    )
}

pub unsafe fn ctrevc3_(
    side: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    vl: *mut __LAPACK_float_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_float_complex,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctrevc3_.unwrap()(
        side, howmny, select, n, t, ldt, vl, ldvl, vr, ldvr, mm, m, work, lwork, rwork, lrwork,
        info,
    )
}

pub unsafe fn cgegs_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    vsl: *mut __LAPACK_float_complex,
    ldvsl: *const lapack_int,
    vsr: *mut __LAPACK_float_complex,
    ldvsr: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgegs_.unwrap()(
        jobvsl, jobvsr, n, a, lda, b, ldb, alpha, beta, vsl, ldvsl, vsr, ldvsr, work, lwork, rwork,
        info,
    )
}

pub unsafe fn ctgevc_(
    side: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    s: *const __LAPACK_float_complex,
    lds: *const lapack_int,
    p: *const __LAPACK_float_complex,
    ldp: *const lapack_int,
    vl: *mut __LAPACK_float_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_float_complex,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ctgevc_.unwrap()(
        side, howmny, select, n, s, lds, p, ldp, vl, ldvl, vr, ldvr, mm, m, work, rwork, info,
    )
}

pub unsafe fn cgegv_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    vl: *mut __LAPACK_float_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_float_complex,
    ldvr: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgegv_.unwrap()(
        jobvl, jobvr, n, a, lda, b, ldb, alpha, beta, vl, ldvl, vr, ldvr, work, lwork, rwork, info,
    )
}

pub unsafe fn cgsvj0_(
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    d: *mut __LAPACK_float_complex,
    sva: *mut f32,
    mv: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    eps: *const f32,
    sfmin: *const f32,
    tol: *const f32,
    nsweep: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgsvj0_.unwrap()(
        jobv, m, n, a, lda, d, sva, mv, v, ldv, eps, sfmin, tol, nsweep, work, lwork, info,
    )
}

pub unsafe fn ctpmlqt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    mb: *const lapack_int,
    v: *const __LAPACK_float_complex,
    ldv: *const lapack_int,
    t: *const __LAPACK_float_complex,
    ldt: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ctpmlqt_.unwrap()(
        side, trans, m, n, k, l, mb, v, ldv, t, ldt, a, lda, b, ldb, work, info,
    )
}

pub unsafe fn ctpmqrt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    nb: *const lapack_int,
    v: *const __LAPACK_float_complex,
    ldv: *const lapack_int,
    t: *const __LAPACK_float_complex,
    ldt: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ctpmqrt_.unwrap()(
        side, trans, m, n, k, l, nb, v, ldv, t, ldt, a, lda, b, ldb, work, info,
    )
}

pub unsafe fn cgerfs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgerfs_.unwrap()(
        trans, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn sbdsvdx_(
    uplo: *const c_char,
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    ns: *mut lapack_int,
    s: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sbdsvdx_.unwrap()(
        uplo, jobz, range, n, d, e, vl, vu, il, iu, ns, s, z, ldz, work, iwork, info,
    )
}

pub unsafe fn cggev_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    vl: *mut __LAPACK_float_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_float_complex,
    ldvr: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cggev_.unwrap()(
        jobvl, jobvr, n, a, lda, b, ldb, alpha, beta, vl, ldvl, vr, ldvr, work, lwork, rwork, info,
    )
}

pub unsafe fn cggev3_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    vl: *mut __LAPACK_float_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_float_complex,
    ldvr: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cggev3_.unwrap()(
        jobvl, jobvr, n, a, lda, b, ldb, alpha, beta, vl, ldvl, vr, ldvr, work, lwork, rwork, info,
    )
}

pub unsafe fn slaed2_(
    k: *mut lapack_int,
    n: *const lapack_int,
    n1: *const lapack_int,
    d: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    indxq: *mut lapack_int,
    rho: *mut f32,
    z: *mut f32,
    dlamda: *mut f32,
    w: *mut f32,
    q2: *mut f32,
    indx: *mut lapack_int,
    indxc: *mut lapack_int,
    indxp: *mut lapack_int,
    coltyp: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaed2_.unwrap()(
        k, n, n1, d, q, ldq, indxq, rho, z, dlamda, w, q2, indx, indxc, indxp, coltyp, info,
    )
}

pub unsafe fn slarrb_(
    n: *const lapack_int,
    d: *const f32,
    lld: *const f32,
    ifirst: *const lapack_int,
    ilast: *const lapack_int,
    rtol1: *const f32,
    rtol2: *const f32,
    offset: *const lapack_int,
    w: *mut f32,
    wgap: *mut f32,
    werr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    pivmin: *const f32,
    spdiam: *const f32,
    twist: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slarrb_.unwrap()(
        n, d, lld, ifirst, ilast, rtol1, rtol2, offset, w, wgap, werr, work, iwork, pivmin, spdiam,
        twist, info,
    )
}

pub unsafe fn cherfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cherfs_.unwrap()(
        uplo, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn chpsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    afp: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().chpsvx_.unwrap()(
        fact, uplo, n, nrhs, ap, afp, ipiv, b, ldb, x, ldx, rcond, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn cpbrfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    afb: *const __LAPACK_float_complex,
    ldafb: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cpbrfs_.unwrap()(
        uplo, n, kd, nrhs, ab, ldab, afb, ldafb, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn cptsvx_(
    fact: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f32,
    e: *const __LAPACK_float_complex,
    df: *mut f32,
    ef: *mut __LAPACK_float_complex,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cptsvx_.unwrap()(
        fact, n, nrhs, d, e, df, ef, b, ldb, x, ldx, rcond, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn cspsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_float_complex,
    afp: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cspsvx_.unwrap()(
        fact, uplo, n, nrhs, ap, afp, ipiv, b, ldb, x, ldx, rcond, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn csyrfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().csyrfs_.unwrap()(
        uplo, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn ctbrfs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *const __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ctbrfs_.unwrap()(
        uplo, trans, diag, n, kd, nrhs, ab, ldab, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn dbdsvdx_(
    uplo: *const c_char,
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    ns: *mut lapack_int,
    s: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dbdsvdx_.unwrap()(
        uplo, jobz, range, n, d, e, vl, vu, il, iu, ns, s, z, ldz, work, iwork, info,
    )
}

pub unsafe fn dgegs_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    vsl: *mut f64,
    ldvsl: *const lapack_int,
    vsr: *mut f64,
    ldvsr: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgegs_.unwrap()(
        jobvsl, jobvsr, n, a, lda, b, ldb, alphar, alphai, beta, vsl, ldvsl, vsr, ldvsr, work,
        lwork, info,
    )
}

pub unsafe fn dgegv_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    vl: *mut f64,
    ldvl: *const lapack_int,
    vr: *mut f64,
    ldvr: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgegv_.unwrap()(
        jobvl, jobvr, n, a, lda, b, ldb, alphar, alphai, beta, vl, ldvl, vr, ldvr, work, lwork,
        info,
    )
}

pub unsafe fn dgsvj0_(
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    d: *mut f64,
    sva: *mut f64,
    mv: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    eps: *const f64,
    sfmin: *const f64,
    tol: *const f64,
    nsweep: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgsvj0_.unwrap()(
        jobv, m, n, a, lda, d, sva, mv, v, ldv, eps, sfmin, tol, nsweep, work, lwork, info,
    )
}

pub unsafe fn dtpmlqt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    mb: *const lapack_int,
    v: *const f64,
    ldv: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtpmlqt_.unwrap()(
        side, trans, m, n, k, l, mb, v, ldv, t, ldt, a, lda, b, ldb, work, info,
    )
}

pub unsafe fn dtpmqrt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    nb: *const lapack_int,
    v: *const f64,
    ldv: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dtpmqrt_.unwrap()(
        side, trans, m, n, k, l, nb, v, ldv, t, ldt, a, lda, b, ldb, work, info,
    )
}

pub unsafe fn dgerfs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    af: *const f64,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgerfs_.unwrap()(
        trans, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn dtgex2_(
    wantq: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    j1: *const lapack_int,
    n1: *const lapack_int,
    n2: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtgex2_.unwrap()(
        wantq, wantz, n, a, lda, b, ldb, q, ldq, z, ldz, j1, n1, n2, work, lwork, info,
    )
}

pub unsafe fn dggev_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    vl: *mut f64,
    ldvl: *const lapack_int,
    vr: *mut f64,
    ldvr: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dggev_.unwrap()(
        jobvl, jobvr, n, a, lda, b, ldb, alphar, alphai, beta, vl, ldvl, vr, ldvr, work, lwork,
        info,
    )
}

pub unsafe fn dggev3_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    vl: *mut f64,
    ldvl: *const lapack_int,
    vr: *mut f64,
    ldvr: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dggev3_.unwrap()(
        jobvl, jobvr, n, a, lda, b, ldb, alphar, alphai, beta, vl, ldvl, vr, ldvr, work, lwork,
        info,
    )
}

pub unsafe fn dlaed2_(
    k: *mut lapack_int,
    n: *const lapack_int,
    n1: *const lapack_int,
    d: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    indxq: *mut lapack_int,
    rho: *mut f64,
    z: *mut f64,
    dlamda: *mut f64,
    w: *mut f64,
    q2: *mut f64,
    indx: *mut lapack_int,
    indxc: *mut lapack_int,
    indxp: *mut lapack_int,
    coltyp: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaed2_.unwrap()(
        k, n, n1, d, q, ldq, indxq, rho, z, dlamda, w, q2, indx, indxc, indxp, coltyp, info,
    )
}

pub unsafe fn dlarrb_(
    n: *const lapack_int,
    d: *const f64,
    lld: *const f64,
    ifirst: *const lapack_int,
    ilast: *const lapack_int,
    rtol1: *const f64,
    rtol2: *const f64,
    offset: *const lapack_int,
    w: *mut f64,
    wgap: *mut f64,
    werr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    pivmin: *const f64,
    spdiam: *const f64,
    twist: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlarrb_.unwrap()(
        n, d, lld, ifirst, ilast, rtol1, rtol2, offset, w, wgap, werr, work, iwork, pivmin, spdiam,
        twist, info,
    )
}

pub unsafe fn dpbrfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    afb: *const f64,
    ldafb: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpbrfs_.unwrap()(
        uplo, n, kd, nrhs, ab, ldab, afb, ldafb, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn dsbgvd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    bb: *mut f64,
    ldbb: *const lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsbgvd_.unwrap()(
        jobz, uplo, n, ka, kb, ab, ldab, bb, ldbb, w, z, ldz, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn dspsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f64,
    afp: *mut f64,
    ipiv: *mut lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dspsvx_.unwrap()(
        fact, uplo, n, nrhs, ap, afp, ipiv, b, ldb, x, ldx, rcond, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn dsyrfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    af: *const f64,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsyrfs_.unwrap()(
        uplo, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn dtbrfs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *const f64,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtbrfs_.unwrap()(
        uplo, trans, diag, n, kd, nrhs, ab, ldab, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn dtrsyl3_(
    trana: *const c_char,
    tranb: *const c_char,
    isgn: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    scale: *mut f64,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    swork: *mut f64,
    ldswork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtrsyl3_.unwrap()(
        trana, tranb, isgn, m, n, a, lda, b, ldb, c, ldc, scale, iwork, liwork, swork, ldswork,
        info,
    )
}

pub unsafe fn sgegs_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    vsl: *mut f32,
    ldvsl: *const lapack_int,
    vsr: *mut f32,
    ldvsr: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgegs_.unwrap()(
        jobvsl, jobvsr, n, a, lda, b, ldb, alphar, alphai, beta, vsl, ldvsl, vsr, ldvsr, work,
        lwork, info,
    )
}

pub unsafe fn sgegv_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    vl: *mut f32,
    ldvl: *const lapack_int,
    vr: *mut f32,
    ldvr: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgegv_.unwrap()(
        jobvl, jobvr, n, a, lda, b, ldb, alphar, alphai, beta, vl, ldvl, vr, ldvr, work, lwork,
        info,
    )
}

pub unsafe fn sgsvj0_(
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    d: *mut f32,
    sva: *mut f32,
    mv: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    eps: *const f32,
    sfmin: *const f32,
    tol: *const f32,
    nsweep: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgsvj0_.unwrap()(
        jobv, m, n, a, lda, d, sva, mv, v, ldv, eps, sfmin, tol, nsweep, work, lwork, info,
    )
}

pub unsafe fn stpmlqt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    mb: *const lapack_int,
    v: *const f32,
    ldv: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().stpmlqt_.unwrap()(
        side, trans, m, n, k, l, mb, v, ldv, t, ldt, a, lda, b, ldb, work, info,
    )
}

pub unsafe fn stpmqrt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    nb: *const lapack_int,
    v: *const f32,
    ldv: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().stpmqrt_.unwrap()(
        side, trans, m, n, k, l, nb, v, ldv, t, ldt, a, lda, b, ldb, work, info,
    )
}

pub unsafe fn sgerfs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    af: *const f32,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgerfs_.unwrap()(
        trans, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn stgex2_(
    wantq: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    j1: *const lapack_int,
    n1: *const lapack_int,
    n2: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stgex2_.unwrap()(
        wantq, wantz, n, a, lda, b, ldb, q, ldq, z, ldz, j1, n1, n2, work, lwork, info,
    )
}

pub unsafe fn sggev_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    vl: *mut f32,
    ldvl: *const lapack_int,
    vr: *mut f32,
    ldvr: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sggev_.unwrap()(
        jobvl, jobvr, n, a, lda, b, ldb, alphar, alphai, beta, vl, ldvl, vr, ldvr, work, lwork,
        info,
    )
}

pub unsafe fn sggev3_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    vl: *mut f32,
    ldvl: *const lapack_int,
    vr: *mut f32,
    ldvr: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sggev3_.unwrap()(
        jobvl, jobvr, n, a, lda, b, ldb, alphar, alphai, beta, vl, ldvl, vr, ldvr, work, lwork,
        info,
    )
}

pub unsafe fn spbrfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    afb: *const f32,
    ldafb: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spbrfs_.unwrap()(
        uplo, n, kd, nrhs, ab, ldab, afb, ldafb, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn ssbgvd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    bb: *mut f32,
    ldbb: *const lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssbgvd_.unwrap()(
        jobz, uplo, n, ka, kb, ab, ldab, bb, ldbb, w, z, ldz, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn sspsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const f32,
    afp: *mut f32,
    ipiv: *mut lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sspsvx_.unwrap()(
        fact, uplo, n, nrhs, ap, afp, ipiv, b, ldb, x, ldx, rcond, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn ssyrfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    af: *const f32,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssyrfs_.unwrap()(
        uplo, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn stbrfs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    x: *const f32,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stbrfs_.unwrap()(
        uplo, trans, diag, n, kd, nrhs, ab, ldab, b, ldb, x, ldx, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn strsyl3_(
    trana: *const c_char,
    tranb: *const c_char,
    isgn: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    scale: *mut f32,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    swork: *mut f32,
    ldswork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().strsyl3_.unwrap()(
        trana, tranb, isgn, m, n, a, lda, b, ldb, c, ldc, scale, iwork, liwork, swork, ldswork,
        info,
    )
}

pub unsafe fn ztrevc3_(
    side: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    vl: *mut __LAPACK_double_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_double_complex,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztrevc3_.unwrap()(
        side, howmny, select, n, t, ldt, vl, ldvl, vr, ldvr, mm, m, work, lwork, rwork, lrwork,
        info,
    )
}

pub unsafe fn zgegs_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    vsl: *mut __LAPACK_double_complex,
    ldvsl: *const lapack_int,
    vsr: *mut __LAPACK_double_complex,
    ldvsr: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgegs_.unwrap()(
        jobvsl, jobvsr, n, a, lda, b, ldb, alpha, beta, vsl, ldvsl, vsr, ldvsr, work, lwork, rwork,
        info,
    )
}

pub unsafe fn ztgevc_(
    side: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    s: *const __LAPACK_double_complex,
    lds: *const lapack_int,
    p: *const __LAPACK_double_complex,
    ldp: *const lapack_int,
    vl: *mut __LAPACK_double_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_double_complex,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().ztgevc_.unwrap()(
        side, howmny, select, n, s, lds, p, ldp, vl, ldvl, vr, ldvr, mm, m, work, rwork, info,
    )
}

pub unsafe fn zgegv_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    vl: *mut __LAPACK_double_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_double_complex,
    ldvr: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgegv_.unwrap()(
        jobvl, jobvr, n, a, lda, b, ldb, alpha, beta, vl, ldvl, vr, ldvr, work, lwork, rwork, info,
    )
}

pub unsafe fn zgsvj0_(
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    d: *mut __LAPACK_double_complex,
    sva: *mut f64,
    mv: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    eps: *const f64,
    sfmin: *const f64,
    tol: *const f64,
    nsweep: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgsvj0_.unwrap()(
        jobv, m, n, a, lda, d, sva, mv, v, ldv, eps, sfmin, tol, nsweep, work, lwork, info,
    )
}

pub unsafe fn ztpmlqt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    mb: *const lapack_int,
    v: *const __LAPACK_double_complex,
    ldv: *const lapack_int,
    t: *const __LAPACK_double_complex,
    ldt: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ztpmlqt_.unwrap()(
        side, trans, m, n, k, l, mb, v, ldv, t, ldt, a, lda, b, ldb, work, info,
    )
}

pub unsafe fn ztpmqrt_(
    side: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    nb: *const lapack_int,
    v: *const __LAPACK_double_complex,
    ldv: *const lapack_int,
    t: *const __LAPACK_double_complex,
    ldt: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().ztpmqrt_.unwrap()(
        side, trans, m, n, k, l, nb, v, ldv, t, ldt, a, lda, b, ldb, work, info,
    )
}

pub unsafe fn zgerfs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgerfs_.unwrap()(
        trans, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn zggev_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    vl: *mut __LAPACK_double_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_double_complex,
    ldvr: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zggev_.unwrap()(
        jobvl, jobvr, n, a, lda, b, ldb, alpha, beta, vl, ldvl, vr, ldvr, work, lwork, rwork, info,
    )
}

pub unsafe fn zggev3_(
    jobvl: *const c_char,
    jobvr: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    vl: *mut __LAPACK_double_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_double_complex,
    ldvr: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zggev3_.unwrap()(
        jobvl, jobvr, n, a, lda, b, ldb, alpha, beta, vl, ldvl, vr, ldvr, work, lwork, rwork, info,
    )
}

pub unsafe fn zherfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zherfs_.unwrap()(
        uplo, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn zhpsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    afp: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zhpsvx_.unwrap()(
        fact, uplo, n, nrhs, ap, afp, ipiv, b, ldb, x, ldx, rcond, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn zpbrfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    afb: *const __LAPACK_double_complex,
    ldafb: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zpbrfs_.unwrap()(
        uplo, n, kd, nrhs, ab, ldab, afb, ldafb, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn zptsvx_(
    fact: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    d: *const f64,
    e: *const __LAPACK_double_complex,
    df: *mut f64,
    ef: *mut __LAPACK_double_complex,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zptsvx_.unwrap()(
        fact, n, nrhs, d, e, df, ef, b, ldb, x, ldx, rcond, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn zspsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *const __LAPACK_double_complex,
    afp: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zspsvx_.unwrap()(
        fact, uplo, n, nrhs, ap, afp, ipiv, b, ldb, x, ldx, rcond, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn zsyrfs_(
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *const __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zsyrfs_.unwrap()(
        uplo, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn ztbrfs_(
    uplo: *const c_char,
    trans: *const c_char,
    diag: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *const __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().ztbrfs_.unwrap()(
        uplo, trans, diag, n, kd, nrhs, ab, ldab, b, ldb, x, ldx, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn cgeesx_(
    jobvs: *const c_char,
    sort: *const c_char,
    select: __LAPACK_cgees_func_ptr,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    sdim: *mut lapack_int,
    w: *mut __LAPACK_float_complex,
    vs: *mut __LAPACK_float_complex,
    ldvs: *const lapack_int,
    rconde: *mut f32,
    rcondv: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgeesx_.unwrap()(
        jobvs, sort, select, sense, n, a, lda, sdim, w, vs, ldvs, rconde, rcondv, work, lwork,
        rwork, bwork, info,
    )
}

pub unsafe fn ctrsna_(
    job: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    t: *const __LAPACK_float_complex,
    ldt: *const lapack_int,
    vl: *const __LAPACK_float_complex,
    ldvl: *const lapack_int,
    vr: *const __LAPACK_float_complex,
    ldvr: *const lapack_int,
    s: *mut f32,
    sep: *mut f32,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    ldwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ctrsna_.unwrap()(
        job, howmny, select, n, t, ldt, vl, ldvl, vr, ldvr, s, sep, mm, m, work, ldwork, rwork,
        info,
    )
}

pub unsafe fn cgsvj1_(
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    n1: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    d: *mut __LAPACK_float_complex,
    sva: *mut f32,
    mv: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    eps: *const f32,
    sfmin: *const f32,
    tol: *const f32,
    nsweep: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgsvj1_.unwrap()(
        jobv, m, n, n1, a, lda, d, sva, mv, v, ldv, eps, sfmin, tol, nsweep, work, lwork, info,
    )
}

pub unsafe fn ctprfb_(
    side: *const c_char,
    trans: *const c_char,
    direct: *const c_char,
    storev: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    v: *const __LAPACK_float_complex,
    ldv: *const lapack_int,
    t: *const __LAPACK_float_complex,
    ldt: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    ldwork: *const lapack_int,
) {
    dyload_lib().ctprfb_.unwrap()(
        side, trans, direct, storev, m, n, k, l, v, ldv, t, ldt, a, lda, b, ldb, work, ldwork,
    )
}

pub unsafe fn sstebz_(
    range: *const c_char,
    order: *const c_char,
    n: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    d: *const f32,
    e: *const f32,
    m: *mut lapack_int,
    nsplit: *mut lapack_int,
    w: *mut f32,
    iblock: *mut lapack_int,
    isplit: *mut lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sstebz_.unwrap()(
        range, order, n, vl, vu, il, iu, abstol, d, e, m, nsplit, w, iblock, isplit, work, iwork,
        info,
    )
}

pub unsafe fn sstevx_(
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sstevx_.unwrap()(
        jobz, range, n, d, e, vl, vu, il, iu, abstol, m, w, z, ldz, work, iwork, ifail, info,
    )
}

pub unsafe fn claqz1_(
    ilq: *const lapack_int,
    ilz: *const lapack_int,
    k: *const lapack_int,
    istartm: *const lapack_int,
    istopm: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    nq: *const lapack_int,
    qstart: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    nz: *const lapack_int,
    zstart: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
) {
    dyload_lib().claqz1_.unwrap()(
        ilq, ilz, k, istartm, istopm, ihi, a, lda, b, ldb, nq, qstart, q, ldq, nz, zstart, z, ldz,
    )
}

pub unsafe fn slarrf_(
    n: *const lapack_int,
    d: *const f32,
    l: *const f32,
    ld: *const f32,
    clstrt: *const lapack_int,
    clend: *const lapack_int,
    w: *const f32,
    wgap: *const f32,
    werr: *const f32,
    spdiam: *const f32,
    clgapl: *const f32,
    clgapr: *const f32,
    pivmin: *const f32,
    sigma: *mut f32,
    dplus: *mut f32,
    lplus: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slarrf_.unwrap()(
        n, d, l, ld, clstrt, clend, w, wgap, werr, spdiam, clgapl, clgapr, pivmin, sigma, dplus,
        lplus, work, info,
    )
}

pub unsafe fn cppsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    afp: *mut __LAPACK_float_complex,
    equed: *mut c_char,
    s: *mut f32,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cppsvx_.unwrap()(
        fact, uplo, n, nrhs, ap, afp, equed, s, b, ldb, x, ldx, rcond, ferr, berr, work, rwork,
        info,
    )
}

pub unsafe fn dstebz_(
    range: *const c_char,
    order: *const c_char,
    n: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    d: *const f64,
    e: *const f64,
    m: *mut lapack_int,
    nsplit: *mut lapack_int,
    w: *mut f64,
    iblock: *mut lapack_int,
    isplit: *mut lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dstebz_.unwrap()(
        range, order, n, vl, vu, il, iu, abstol, d, e, m, nsplit, w, iblock, isplit, work, iwork,
        info,
    )
}

pub unsafe fn dstevx_(
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dstevx_.unwrap()(
        jobz, range, n, d, e, vl, vu, il, iu, abstol, m, w, z, ldz, work, iwork, ifail, info,
    )
}

pub unsafe fn dgbbrd_(
    vect: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    ncc: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    pt: *mut f64,
    ldpt: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dgbbrd_.unwrap()(
        vect, m, n, ncc, kl, ku, ab, ldab, d, e, q, ldq, pt, ldpt, c, ldc, work, info,
    )
}

pub unsafe fn dlaln2_(
    ltrans: *const lapack_int,
    na: *const lapack_int,
    nw: *const lapack_int,
    smin: *const f64,
    ca: *const f64,
    a: *const f64,
    lda: *const lapack_int,
    d1: *const f64,
    d2: *const f64,
    b: *const f64,
    ldb: *const lapack_int,
    wr: *const f64,
    wi: *const f64,
    x: *mut f64,
    ldx: *const lapack_int,
    scale: *mut f64,
    xnorm: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlaln2_.unwrap()(
        ltrans, na, nw, smin, ca, a, lda, d1, d2, b, ldb, wr, wi, x, ldx, scale, xnorm, info,
    )
}

pub unsafe fn dtrsen_(
    job: *const c_char,
    compq: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    wr: *mut f64,
    wi: *mut f64,
    m: *mut lapack_int,
    s: *mut f64,
    sep: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtrsen_.unwrap()(
        job, compq, select, n, t, ldt, q, ldq, wr, wi, m, s, sep, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn dtrsna_(
    job: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    vl: *const f64,
    ldvl: *const lapack_int,
    vr: *const f64,
    ldvr: *const lapack_int,
    s: *mut f64,
    sep: *mut f64,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut f64,
    ldwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtrsna_.unwrap()(
        job, howmny, select, n, t, ldt, vl, ldvl, vr, ldvr, s, sep, mm, m, work, ldwork, iwork,
        info,
    )
}

pub unsafe fn dgsvj1_(
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    n1: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    d: *mut f64,
    sva: *mut f64,
    mv: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    eps: *const f64,
    sfmin: *const f64,
    tol: *const f64,
    nsweep: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgsvj1_.unwrap()(
        jobv, m, n, n1, a, lda, d, sva, mv, v, ldv, eps, sfmin, tol, nsweep, work, lwork, info,
    )
}

pub unsafe fn dtprfb_(
    side: *const c_char,
    trans: *const c_char,
    direct: *const c_char,
    storev: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    v: *const f64,
    ldv: *const lapack_int,
    t: *const f64,
    ldt: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    work: *mut f64,
    ldwork: *const lapack_int,
) {
    dyload_lib().dtprfb_.unwrap()(
        side, trans, direct, storev, m, n, k, l, v, ldv, t, ldt, a, lda, b, ldb, work, ldwork,
    )
}

pub unsafe fn dlaqz2_(
    ilq: *const lapack_int,
    ilz: *const lapack_int,
    k: *const lapack_int,
    istartm: *const lapack_int,
    istopm: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    nq: *const lapack_int,
    qstart: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    nz: *const lapack_int,
    zstart: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
) {
    dyload_lib().dlaqz2_.unwrap()(
        ilq, ilz, k, istartm, istopm, ihi, a, lda, b, ldb, nq, qstart, q, ldq, nz, zstart, z, ldz,
    )
}

pub unsafe fn dlarrf_(
    n: *const lapack_int,
    d: *const f64,
    l: *const f64,
    ld: *const f64,
    clstrt: *const lapack_int,
    clend: *const lapack_int,
    w: *const f64,
    wgap: *const f64,
    werr: *const f64,
    spdiam: *const f64,
    clgapl: *const f64,
    clgapr: *const f64,
    pivmin: *const f64,
    sigma: *mut f64,
    dplus: *mut f64,
    lplus: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlarrf_.unwrap()(
        n, d, l, ld, clstrt, clend, w, wgap, werr, spdiam, clgapl, clgapr, pivmin, sigma, dplus,
        lplus, work, info,
    )
}

pub unsafe fn dppsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut f64,
    afp: *mut f64,
    equed: *mut c_char,
    s: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dppsvx_.unwrap()(
        fact, uplo, n, nrhs, ap, afp, equed, s, b, ldb, x, ldx, rcond, ferr, berr, work, iwork,
        info,
    )
}

pub unsafe fn dspevx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dspevx_.unwrap()(
        jobz, range, uplo, n, ap, vl, vu, il, iu, abstol, m, w, z, ldz, work, iwork, ifail, info,
    )
}

pub unsafe fn sgbbrd_(
    vect: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    ncc: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    pt: *mut f32,
    ldpt: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sgbbrd_.unwrap()(
        vect, m, n, ncc, kl, ku, ab, ldab, d, e, q, ldq, pt, ldpt, c, ldc, work, info,
    )
}

pub unsafe fn slaln2_(
    ltrans: *const lapack_int,
    na: *const lapack_int,
    nw: *const lapack_int,
    smin: *const f32,
    ca: *const f32,
    a: *const f32,
    lda: *const lapack_int,
    d1: *const f32,
    d2: *const f32,
    b: *const f32,
    ldb: *const lapack_int,
    wr: *const f32,
    wi: *const f32,
    x: *mut f32,
    ldx: *const lapack_int,
    scale: *mut f32,
    xnorm: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slaln2_.unwrap()(
        ltrans, na, nw, smin, ca, a, lda, d1, d2, b, ldb, wr, wi, x, ldx, scale, xnorm, info,
    )
}

pub unsafe fn strsen_(
    job: *const c_char,
    compq: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    wr: *mut f32,
    wi: *mut f32,
    m: *mut lapack_int,
    s: *mut f32,
    sep: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().strsen_.unwrap()(
        job, compq, select, n, t, ldt, q, ldq, wr, wi, m, s, sep, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn strsna_(
    job: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    vl: *const f32,
    ldvl: *const lapack_int,
    vr: *const f32,
    ldvr: *const lapack_int,
    s: *mut f32,
    sep: *mut f32,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut f32,
    ldwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().strsna_.unwrap()(
        job, howmny, select, n, t, ldt, vl, ldvl, vr, ldvr, s, sep, mm, m, work, ldwork, iwork,
        info,
    )
}

pub unsafe fn sgsvj1_(
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    n1: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    d: *mut f32,
    sva: *mut f32,
    mv: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    eps: *const f32,
    sfmin: *const f32,
    tol: *const f32,
    nsweep: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgsvj1_.unwrap()(
        jobv, m, n, n1, a, lda, d, sva, mv, v, ldv, eps, sfmin, tol, nsweep, work, lwork, info,
    )
}

pub unsafe fn stprfb_(
    side: *const c_char,
    trans: *const c_char,
    direct: *const c_char,
    storev: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    v: *const f32,
    ldv: *const lapack_int,
    t: *const f32,
    ldt: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    work: *mut f32,
    ldwork: *const lapack_int,
) {
    dyload_lib().stprfb_.unwrap()(
        side, trans, direct, storev, m, n, k, l, v, ldv, t, ldt, a, lda, b, ldb, work, ldwork,
    )
}

pub unsafe fn slaqz2_(
    ilq: *const lapack_int,
    ilz: *const lapack_int,
    k: *const lapack_int,
    istartm: *const lapack_int,
    istopm: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    nq: *const lapack_int,
    qstart: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    nz: *const lapack_int,
    zstart: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
) {
    dyload_lib().slaqz2_.unwrap()(
        ilq, ilz, k, istartm, istopm, ihi, a, lda, b, ldb, nq, qstart, q, ldq, nz, zstart, z, ldz,
    )
}

pub unsafe fn sppsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut f32,
    afp: *mut f32,
    equed: *mut c_char,
    s: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sppsvx_.unwrap()(
        fact, uplo, n, nrhs, ap, afp, equed, s, b, ldb, x, ldx, rcond, ferr, berr, work, iwork,
        info,
    )
}

pub unsafe fn sspevx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sspevx_.unwrap()(
        jobz, range, uplo, n, ap, vl, vu, il, iu, abstol, m, w, z, ldz, work, iwork, ifail, info,
    )
}

pub unsafe fn zgeesx_(
    jobvs: *const c_char,
    sort: *const c_char,
    select: __LAPACK_zgees_func_ptr,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    sdim: *mut lapack_int,
    w: *mut __LAPACK_double_complex,
    vs: *mut __LAPACK_double_complex,
    ldvs: *const lapack_int,
    rconde: *mut f64,
    rcondv: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgeesx_.unwrap()(
        jobvs, sort, select, sense, n, a, lda, sdim, w, vs, ldvs, rconde, rcondv, work, lwork,
        rwork, bwork, info,
    )
}

pub unsafe fn ztrsna_(
    job: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    t: *const __LAPACK_double_complex,
    ldt: *const lapack_int,
    vl: *const __LAPACK_double_complex,
    ldvl: *const lapack_int,
    vr: *const __LAPACK_double_complex,
    ldvr: *const lapack_int,
    s: *mut f64,
    sep: *mut f64,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    ldwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().ztrsna_.unwrap()(
        job, howmny, select, n, t, ldt, vl, ldvl, vr, ldvr, s, sep, mm, m, work, ldwork, rwork,
        info,
    )
}

pub unsafe fn zgsvj1_(
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    n1: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    d: *mut __LAPACK_double_complex,
    sva: *mut f64,
    mv: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    eps: *const f64,
    sfmin: *const f64,
    tol: *const f64,
    nsweep: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgsvj1_.unwrap()(
        jobv, m, n, n1, a, lda, d, sva, mv, v, ldv, eps, sfmin, tol, nsweep, work, lwork, info,
    )
}

pub unsafe fn ztprfb_(
    side: *const c_char,
    trans: *const c_char,
    direct: *const c_char,
    storev: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    v: *const __LAPACK_double_complex,
    ldv: *const lapack_int,
    t: *const __LAPACK_double_complex,
    ldt: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    ldwork: *const lapack_int,
) {
    dyload_lib().ztprfb_.unwrap()(
        side, trans, direct, storev, m, n, k, l, v, ldv, t, ldt, a, lda, b, ldb, work, ldwork,
    )
}

pub unsafe fn zlaqz1_(
    ilq: *const lapack_int,
    ilz: *const lapack_int,
    k: *const lapack_int,
    istartm: *const lapack_int,
    istopm: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    nq: *const lapack_int,
    qstart: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    nz: *const lapack_int,
    zstart: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
) {
    dyload_lib().zlaqz1_.unwrap()(
        ilq, ilz, k, istartm, istopm, ihi, a, lda, b, ldb, nq, qstart, q, ldq, nz, zstart, z, ldz,
    )
}

pub unsafe fn zppsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    afp: *mut __LAPACK_double_complex,
    equed: *mut c_char,
    s: *mut f64,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zppsvx_.unwrap()(
        fact, uplo, n, nrhs, ap, afp, equed, s, b, ldb, x, ldx, rcond, ferr, berr, work, rwork,
        info,
    )
}

pub unsafe fn cgbbrd_(
    vect: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    ncc: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    pt: *mut __LAPACK_float_complex,
    ldpt: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgbbrd_.unwrap()(
        vect, m, n, ncc, kl, ku, ab, ldab, d, e, q, ldq, pt, ldpt, c, ldc, work, rwork, info,
    )
}

pub unsafe fn cgbrfs_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const __LAPACK_float_complex,
    ldab: *const lapack_int,
    afb: *const __LAPACK_float_complex,
    ldafb: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgbrfs_.unwrap()(
        trans, n, kl, ku, nrhs, ab, ldab, afb, ldafb, ipiv, b, ldb, x, ldx, ferr, berr, work,
        rwork, info,
    )
}

pub unsafe fn chbgvd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    bb: *mut __LAPACK_float_complex,
    ldbb: *const lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chbgvd_.unwrap()(
        jobz, uplo, n, ka, kb, ab, ldab, bb, ldbb, w, z, ldz, work, lwork, rwork, lrwork, iwork,
        liwork, info,
    )
}

pub unsafe fn chpevx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chpevx_.unwrap()(
        jobz, range, uplo, n, ap, vl, vu, il, iu, abstol, m, w, z, ldz, work, rwork, iwork, ifail,
        info,
    )
}

pub unsafe fn chsein_(
    side: *const c_char,
    eigsrc: *const c_char,
    initv: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    h: *const __LAPACK_float_complex,
    ldh: *const lapack_int,
    w: *mut __LAPACK_float_complex,
    vl: *mut __LAPACK_float_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_float_complex,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    ifaill: *mut lapack_int,
    ifailr: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chsein_.unwrap()(
        side, eigsrc, initv, select, n, h, ldh, w, vl, ldvl, vr, ldvr, mm, m, work, rwork, ifaill,
        ifailr, info,
    )
}

pub unsafe fn dgbrfs_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const f64,
    ldab: *const lapack_int,
    afb: *const f64,
    ldafb: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgbrfs_.unwrap()(
        trans, n, kl, ku, nrhs, ab, ldab, afb, ldafb, ipiv, b, ldb, x, ldx, ferr, berr, work,
        iwork, info,
    )
}

pub unsafe fn dgejsv_(
    joba: *const c_char,
    jobu: *const c_char,
    jobv: *const c_char,
    jobr: *const c_char,
    jobt: *const c_char,
    jobp: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    sva: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgejsv_.unwrap()(
        joba, jobu, jobv, jobr, jobt, jobp, m, n, a, lda, sva, u, ldu, v, ldv, work, lwork, iwork,
        info,
    )
}

pub unsafe fn dhsein_(
    side: *const c_char,
    eigsrc: *const c_char,
    initv: *const c_char,
    select: *mut lapack_int,
    n: *const lapack_int,
    h: *const f64,
    ldh: *const lapack_int,
    wr: *mut f64,
    wi: *const f64,
    vl: *mut f64,
    ldvl: *const lapack_int,
    vr: *mut f64,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut f64,
    ifaill: *mut lapack_int,
    ifailr: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dhsein_.unwrap()(
        side, eigsrc, initv, select, n, h, ldh, wr, wi, vl, ldvl, vr, ldvr, mm, m, work, ifaill,
        ifailr, info,
    )
}

pub unsafe fn sgbrfs_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const f32,
    ldab: *const lapack_int,
    afb: *const f32,
    ldafb: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgbrfs_.unwrap()(
        trans, n, kl, ku, nrhs, ab, ldab, afb, ldafb, ipiv, b, ldb, x, ldx, ferr, berr, work,
        iwork, info,
    )
}

pub unsafe fn sgejsv_(
    joba: *const c_char,
    jobu: *const c_char,
    jobv: *const c_char,
    jobr: *const c_char,
    jobt: *const c_char,
    jobp: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    sva: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgejsv_.unwrap()(
        joba, jobu, jobv, jobr, jobt, jobp, m, n, a, lda, sva, u, ldu, v, ldv, work, lwork, iwork,
        info,
    )
}

pub unsafe fn shsein_(
    side: *const c_char,
    eigsrc: *const c_char,
    initv: *const c_char,
    select: *mut lapack_int,
    n: *const lapack_int,
    h: *const f32,
    ldh: *const lapack_int,
    wr: *mut f32,
    wi: *const f32,
    vl: *mut f32,
    ldvl: *const lapack_int,
    vr: *mut f32,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut f32,
    ifaill: *mut lapack_int,
    ifailr: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().shsein_.unwrap()(
        side, eigsrc, initv, select, n, h, ldh, wr, wi, vl, ldvl, vr, ldvr, mm, m, work, ifaill,
        ifailr, info,
    )
}

pub unsafe fn zgbbrd_(
    vect: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    ncc: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    pt: *mut __LAPACK_double_complex,
    ldpt: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgbbrd_.unwrap()(
        vect, m, n, ncc, kl, ku, ab, ldab, d, e, q, ldq, pt, ldpt, c, ldc, work, rwork, info,
    )
}

pub unsafe fn zgbrfs_(
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *const __LAPACK_double_complex,
    ldab: *const lapack_int,
    afb: *const __LAPACK_double_complex,
    ldafb: *const lapack_int,
    ipiv: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgbrfs_.unwrap()(
        trans, n, kl, ku, nrhs, ab, ldab, afb, ldafb, ipiv, b, ldb, x, ldx, ferr, berr, work,
        rwork, info,
    )
}

pub unsafe fn zhbgvd_(
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    bb: *mut __LAPACK_double_complex,
    ldbb: *const lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhbgvd_.unwrap()(
        jobz, uplo, n, ka, kb, ab, ldab, bb, ldbb, w, z, ldz, work, lwork, rwork, lrwork, iwork,
        liwork, info,
    )
}

pub unsafe fn zhpevx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhpevx_.unwrap()(
        jobz, range, uplo, n, ap, vl, vu, il, iu, abstol, m, w, z, ldz, work, rwork, iwork, ifail,
        info,
    )
}

pub unsafe fn zhsein_(
    side: *const c_char,
    eigsrc: *const c_char,
    initv: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    h: *const __LAPACK_double_complex,
    ldh: *const lapack_int,
    w: *mut __LAPACK_double_complex,
    vl: *mut __LAPACK_double_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_double_complex,
    ldvr: *const lapack_int,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    ifaill: *mut lapack_int,
    ifailr: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhsein_.unwrap()(
        side, eigsrc, initv, select, n, h, ldh, w, vl, ldvl, vr, ldvr, mm, m, work, rwork, ifaill,
        ifailr, info,
    )
}

pub unsafe fn slasq3_(
    i0: *const lapack_int,
    n0: *mut lapack_int,
    z: *mut f32,
    pp: *mut lapack_int,
    dmin: *mut f32,
    sigma: *mut f32,
    desig: *mut f32,
    qmax: *mut f32,
    nfail: *mut lapack_int,
    iter: *mut lapack_int,
    ndiv: *mut lapack_int,
    ieee: *const lapack_int,
    ttype: *mut lapack_int,
    dmin1: *mut f32,
    dmin2: *mut f32,
    dn: *mut f32,
    dn1: *mut f32,
    dn2: *mut f32,
    g: *mut f32,
    tau: *mut f32,
) {
    dyload_lib().slasq3_.unwrap()(
        i0, n0, z, pp, dmin, sigma, desig, qmax, nfail, iter, ndiv, ieee, ttype, dmin1, dmin2, dn,
        dn1, dn2, g, tau,
    )
}

pub unsafe fn chgeqz_(
    job: *const c_char,
    compq: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut __LAPACK_float_complex,
    ldh: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().chgeqz_.unwrap()(
        job, compq, compz, n, ilo, ihi, h, ldh, t, ldt, alpha, beta, q, ldq, z, ldz, work, lwork,
        rwork, info,
    )
}

pub unsafe fn slasd3_(
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    k: *const lapack_int,
    d: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    dsigma: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    u2: *const f32,
    ldu2: *const lapack_int,
    vt: *mut f32,
    ldvt: *const lapack_int,
    vt2: *mut f32,
    ldvt2: *const lapack_int,
    idxc: *const lapack_int,
    ctot: *const lapack_int,
    z: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slasd3_.unwrap()(
        nl, nr, sqre, k, d, q, ldq, dsigma, u, ldu, u2, ldu2, vt, ldvt, vt2, ldvt2, idxc, ctot, z,
        info,
    )
}

pub unsafe fn slaebz_(
    ijob: *const lapack_int,
    nitmax: *const lapack_int,
    n: *const lapack_int,
    mmax: *const lapack_int,
    minp: *const lapack_int,
    nbmin: *const lapack_int,
    abstol: *const f32,
    reltol: *const f32,
    pivmin: *const f32,
    d: *const f32,
    e: *const f32,
    e2: *const f32,
    nval: *mut lapack_int,
    ab: *mut f32,
    c: *mut f32,
    mout: *mut lapack_int,
    nab: *mut lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaebz_.unwrap()(
        ijob, nitmax, n, mmax, minp, nbmin, abstol, reltol, pivmin, d, e, e2, nval, ab, c, mout,
        nab, work, iwork, info,
    )
}

pub unsafe fn ctgsy2_(
    trans: *const c_char,
    ijob: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    d: *const __LAPACK_float_complex,
    ldd: *const lapack_int,
    e: *const __LAPACK_float_complex,
    lde: *const lapack_int,
    f: *mut __LAPACK_float_complex,
    ldf: *const lapack_int,
    scale: *mut f32,
    rdsum: *mut f32,
    rdscal: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().ctgsy2_.unwrap()(
        trans, ijob, m, n, a, lda, b, ldb, c, ldc, d, ldd, e, lde, f, ldf, scale, rdsum, rdscal,
        info,
    )
}

pub unsafe fn ctgsna_(
    job: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    vl: *const __LAPACK_float_complex,
    ldvl: *const lapack_int,
    vr: *const __LAPACK_float_complex,
    ldvr: *const lapack_int,
    s: *mut f32,
    dif: *mut f32,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctgsna_.unwrap()(
        job, howmny, select, n, a, lda, b, ldb, vl, ldvl, vr, ldvr, s, dif, mm, m, work, lwork,
        iwork, info,
    )
}

pub unsafe fn cgtrfs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const __LAPACK_float_complex,
    d: *const __LAPACK_float_complex,
    du: *const __LAPACK_float_complex,
    dlf: *const __LAPACK_float_complex,
    df: *const __LAPACK_float_complex,
    duf: *const __LAPACK_float_complex,
    du2: *const __LAPACK_float_complex,
    ipiv: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgtrfs_.unwrap()(
        trans, n, nrhs, dl, d, du, dlf, df, duf, du2, ipiv, b, ldb, x, ldx, ferr, berr, work,
        rwork, info,
    )
}

pub unsafe fn chesvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *mut __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().chesvx_.unwrap()(
        fact, uplo, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, rcond, ferr, berr, work,
        lwork, rwork, info,
    )
}

pub unsafe fn cposvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *mut __LAPACK_float_complex,
    ldaf: *const lapack_int,
    equed: *mut c_char,
    s: *mut f32,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cposvx_.unwrap()(
        fact, uplo, n, nrhs, a, lda, af, ldaf, equed, s, b, ldb, x, ldx, rcond, ferr, berr, work,
        rwork, info,
    )
}

pub unsafe fn cstegr_(
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cstegr_.unwrap()(
        jobz, range, n, d, e, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork, iwork,
        liwork, info,
    )
}

pub unsafe fn csysvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *mut __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().csysvx_.unwrap()(
        fact, uplo, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, rcond, ferr, berr, work,
        lwork, rwork, info,
    )
}

pub unsafe fn dlasd3_(
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    k: *const lapack_int,
    d: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    dsigma: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    u2: *const f64,
    ldu2: *const lapack_int,
    vt: *mut f64,
    ldvt: *const lapack_int,
    vt2: *mut f64,
    ldvt2: *const lapack_int,
    idxc: *const lapack_int,
    ctot: *const lapack_int,
    z: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlasd3_.unwrap()(
        nl, nr, sqre, k, d, q, ldq, dsigma, u, ldu, u2, ldu2, vt, ldvt, vt2, ldvt2, idxc, ctot, z,
        info,
    )
}

pub unsafe fn dlasq3_(
    i0: *const lapack_int,
    n0: *mut lapack_int,
    z: *mut f64,
    pp: *mut lapack_int,
    dmin: *mut f64,
    sigma: *mut f64,
    desig: *mut f64,
    qmax: *mut f64,
    nfail: *mut lapack_int,
    iter: *mut lapack_int,
    ndiv: *mut lapack_int,
    ieee: *const lapack_int,
    ttype: *mut lapack_int,
    dmin1: *mut f64,
    dmin2: *mut f64,
    dn: *mut f64,
    dn1: *mut f64,
    dn2: *mut f64,
    g: *mut f64,
    tau: *mut f64,
) {
    dyload_lib().dlasq3_.unwrap()(
        i0, n0, z, pp, dmin, sigma, desig, qmax, nfail, iter, ndiv, ieee, ttype, dmin1, dmin2, dn,
        dn1, dn2, g, tau,
    )
}

pub unsafe fn dlaebz_(
    ijob: *const lapack_int,
    nitmax: *const lapack_int,
    n: *const lapack_int,
    mmax: *const lapack_int,
    minp: *const lapack_int,
    nbmin: *const lapack_int,
    abstol: *const f64,
    reltol: *const f64,
    pivmin: *const f64,
    d: *const f64,
    e: *const f64,
    e2: *const f64,
    nval: *mut lapack_int,
    ab: *mut f64,
    c: *mut f64,
    mout: *mut lapack_int,
    nab: *mut lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaebz_.unwrap()(
        ijob, nitmax, n, mmax, minp, nbmin, abstol, reltol, pivmin, d, e, e2, nval, ab, c, mout,
        nab, work, iwork, info,
    )
}

pub unsafe fn dgeesx_(
    jobvs: *const c_char,
    sort: *const c_char,
    select: __LAPACK_dgees_func_ptr,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    sdim: *mut lapack_int,
    wr: *mut f64,
    wi: *mut f64,
    vs: *mut f64,
    ldvs: *const lapack_int,
    rconde: *mut f64,
    rcondv: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgeesx_.unwrap()(
        jobvs, sort, select, sense, n, a, lda, sdim, wr, wi, vs, ldvs, rconde, rcondv, work, lwork,
        iwork, liwork, bwork, info,
    )
}

pub unsafe fn dhgeqz_(
    job: *const c_char,
    compq: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut f64,
    ldh: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dhgeqz_.unwrap()(
        job, compq, compz, n, ilo, ihi, h, ldh, t, ldt, alphar, alphai, beta, q, ldq, z, ldz, work,
        lwork, info,
    )
}

pub unsafe fn dtgsna_(
    job: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    vl: *const f64,
    ldvl: *const lapack_int,
    vr: *const f64,
    ldvr: *const lapack_int,
    s: *mut f64,
    dif: *mut f64,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtgsna_.unwrap()(
        job, howmny, select, n, a, lda, b, ldb, vl, ldvl, vr, ldvr, s, dif, mm, m, work, lwork,
        iwork, info,
    )
}

pub unsafe fn dgtrfs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    dlf: *const f64,
    df: *const f64,
    duf: *const f64,
    du2: *const f64,
    ipiv: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgtrfs_.unwrap()(
        trans, n, nrhs, dl, d, du, dlf, df, duf, du2, ipiv, b, ldb, x, ldx, ferr, berr, work,
        iwork, info,
    )
}

pub unsafe fn dposvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    af: *mut f64,
    ldaf: *const lapack_int,
    equed: *mut c_char,
    s: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dposvx_.unwrap()(
        fact, uplo, n, nrhs, a, lda, af, ldaf, equed, s, b, ldb, x, ldx, rcond, ferr, berr, work,
        iwork, info,
    )
}

pub unsafe fn dspgvx_(
    itype: *const lapack_int,
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f64,
    bp: *mut f64,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dspgvx_.unwrap()(
        itype, jobz, range, uplo, n, ap, bp, vl, vu, il, iu, abstol, m, w, z, ldz, work, iwork,
        ifail, info,
    )
}

pub unsafe fn dstegr_(
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dstegr_.unwrap()(
        jobz, range, n, d, e, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork, iwork,
        liwork, info,
    )
}

pub unsafe fn dstevr_(
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dstevr_.unwrap()(
        jobz, range, n, d, e, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork, iwork,
        liwork, info,
    )
}

pub unsafe fn dsyevx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsyevx_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, work, lwork, iwork,
        ifail, info,
    )
}

pub unsafe fn dsyevx_2stage_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsyevx_2stage_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, work, lwork, iwork,
        ifail, info,
    )
}

pub unsafe fn dsysvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    af: *mut f64,
    ldaf: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsysvx_.unwrap()(
        fact, uplo, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, rcond, ferr, berr, work,
        lwork, iwork, info,
    )
}

pub unsafe fn sgeesx_(
    jobvs: *const c_char,
    sort: *const c_char,
    select: __LAPACK_sgees_func_ptr,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    sdim: *mut lapack_int,
    wr: *mut f32,
    wi: *mut f32,
    vs: *mut f32,
    ldvs: *const lapack_int,
    rconde: *mut f32,
    rcondv: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgeesx_.unwrap()(
        jobvs, sort, select, sense, n, a, lda, sdim, wr, wi, vs, ldvs, rconde, rcondv, work, lwork,
        iwork, liwork, bwork, info,
    )
}

pub unsafe fn shgeqz_(
    job: *const c_char,
    compq: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut f32,
    ldh: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().shgeqz_.unwrap()(
        job, compq, compz, n, ilo, ihi, h, ldh, t, ldt, alphar, alphai, beta, q, ldq, z, ldz, work,
        lwork, info,
    )
}

pub unsafe fn stgsna_(
    job: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    vl: *const f32,
    ldvl: *const lapack_int,
    vr: *const f32,
    ldvr: *const lapack_int,
    s: *mut f32,
    dif: *mut f32,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stgsna_.unwrap()(
        job, howmny, select, n, a, lda, b, ldb, vl, ldvl, vr, ldvr, s, dif, mm, m, work, lwork,
        iwork, info,
    )
}

pub unsafe fn sgtrfs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    dlf: *const f32,
    df: *const f32,
    duf: *const f32,
    du2: *const f32,
    ipiv: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgtrfs_.unwrap()(
        trans, n, nrhs, dl, d, du, dlf, df, duf, du2, ipiv, b, ldb, x, ldx, ferr, berr, work,
        iwork, info,
    )
}

pub unsafe fn sposvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    af: *mut f32,
    ldaf: *const lapack_int,
    equed: *mut c_char,
    s: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sposvx_.unwrap()(
        fact, uplo, n, nrhs, a, lda, af, ldaf, equed, s, b, ldb, x, ldx, rcond, ferr, berr, work,
        iwork, info,
    )
}

pub unsafe fn sspgvx_(
    itype: *const lapack_int,
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut f32,
    bp: *mut f32,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sspgvx_.unwrap()(
        itype, jobz, range, uplo, n, ap, bp, vl, vu, il, iu, abstol, m, w, z, ldz, work, iwork,
        ifail, info,
    )
}

pub unsafe fn sstegr_(
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sstegr_.unwrap()(
        jobz, range, n, d, e, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork, iwork,
        liwork, info,
    )
}

pub unsafe fn sstevr_(
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sstevr_.unwrap()(
        jobz, range, n, d, e, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork, iwork,
        liwork, info,
    )
}

pub unsafe fn ssyevx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssyevx_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, work, lwork, iwork,
        ifail, info,
    )
}

pub unsafe fn ssyevx_2stage_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssyevx_2stage_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, work, lwork, iwork,
        ifail, info,
    )
}

pub unsafe fn ssysvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    af: *mut f32,
    ldaf: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssysvx_.unwrap()(
        fact, uplo, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, rcond, ferr, berr, work,
        lwork, iwork, info,
    )
}

pub unsafe fn zhgeqz_(
    job: *const c_char,
    compq: *const c_char,
    compz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    h: *mut __LAPACK_double_complex,
    ldh: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zhgeqz_.unwrap()(
        job, compq, compz, n, ilo, ihi, h, ldh, t, ldt, alpha, beta, q, ldq, z, ldz, work, lwork,
        rwork, info,
    )
}

pub unsafe fn ztgsy2_(
    trans: *const c_char,
    ijob: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    d: *const __LAPACK_double_complex,
    ldd: *const lapack_int,
    e: *const __LAPACK_double_complex,
    lde: *const lapack_int,
    f: *mut __LAPACK_double_complex,
    ldf: *const lapack_int,
    scale: *mut f64,
    rdsum: *mut f64,
    rdscal: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().ztgsy2_.unwrap()(
        trans, ijob, m, n, a, lda, b, ldb, c, ldc, d, ldd, e, lde, f, ldf, scale, rdsum, rdscal,
        info,
    )
}

pub unsafe fn ztgsna_(
    job: *const c_char,
    howmny: *const c_char,
    select: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    vl: *const __LAPACK_double_complex,
    ldvl: *const lapack_int,
    vr: *const __LAPACK_double_complex,
    ldvr: *const lapack_int,
    s: *mut f64,
    dif: *mut f64,
    mm: *const lapack_int,
    m: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztgsna_.unwrap()(
        job, howmny, select, n, a, lda, b, ldb, vl, ldvl, vr, ldvr, s, dif, mm, m, work, lwork,
        iwork, info,
    )
}

pub unsafe fn zgtrfs_(
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const __LAPACK_double_complex,
    d: *const __LAPACK_double_complex,
    du: *const __LAPACK_double_complex,
    dlf: *const __LAPACK_double_complex,
    df: *const __LAPACK_double_complex,
    duf: *const __LAPACK_double_complex,
    du2: *const __LAPACK_double_complex,
    ipiv: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgtrfs_.unwrap()(
        trans, n, nrhs, dl, d, du, dlf, df, duf, du2, ipiv, b, ldb, x, ldx, ferr, berr, work,
        rwork, info,
    )
}

pub unsafe fn zhesvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *mut __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zhesvx_.unwrap()(
        fact, uplo, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, rcond, ferr, berr, work,
        lwork, rwork, info,
    )
}

pub unsafe fn zposvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *mut __LAPACK_double_complex,
    ldaf: *const lapack_int,
    equed: *mut c_char,
    s: *mut f64,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zposvx_.unwrap()(
        fact, uplo, n, nrhs, a, lda, af, ldaf, equed, s, b, ldb, x, ldx, rcond, ferr, berr, work,
        rwork, info,
    )
}

pub unsafe fn zstegr_(
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zstegr_.unwrap()(
        jobz, range, n, d, e, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork, iwork,
        liwork, info,
    )
}

pub unsafe fn zsysvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *mut __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *mut lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zsysvx_.unwrap()(
        fact, uplo, n, nrhs, a, lda, af, ldaf, ipiv, b, ldb, x, ldx, rcond, ferr, berr, work,
        lwork, rwork, info,
    )
}

pub unsafe fn cgejsv_(
    joba: *const c_char,
    jobu: *const c_char,
    jobv: *const c_char,
    jobr: *const c_char,
    jobt: *const c_char,
    jobp: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    sva: *mut f32,
    u: *mut __LAPACK_float_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    cwork: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgejsv_.unwrap()(
        joba, jobu, jobv, jobr, jobt, jobp, m, n, a, lda, sva, u, ldu, v, ldv, cwork, lwork, rwork,
        lrwork, iwork, info,
    )
}

pub unsafe fn cgges_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    sort: *const c_char,
    selctg: __LAPACK_cgges_func_ptr,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    sdim: *mut lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    vsl: *mut __LAPACK_float_complex,
    ldvsl: *const lapack_int,
    vsr: *mut __LAPACK_float_complex,
    ldvsr: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgges_.unwrap()(
        jobvsl, jobvsr, sort, selctg, n, a, lda, b, ldb, sdim, alpha, beta, vsl, ldvsl, vsr, ldvsr,
        work, lwork, rwork, bwork, info,
    )
}

pub unsafe fn claqz0_(
    wants: *const c_char,
    wantq: *const c_char,
    wantz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    rec: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().claqz0_.unwrap()(
        wants, wantq, wantz, n, ilo, ihi, a, lda, b, ldb, alpha, beta, q, ldq, z, ldz, work, lwork,
        rwork, rec, info,
    )
}

pub unsafe fn cgges3_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    sort: *const c_char,
    selctg: __LAPACK_cgges_func_ptr,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    sdim: *mut lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    vsl: *mut __LAPACK_float_complex,
    ldvsl: *const lapack_int,
    vsr: *mut __LAPACK_float_complex,
    ldvsr: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgges3_.unwrap()(
        jobvsl, jobvsr, sort, selctg, n, a, lda, b, ldb, sdim, alpha, beta, vsl, ldvsl, vsr, ldvsr,
        work, lwork, rwork, bwork, info,
    )
}

pub unsafe fn claed8_(
    k: *mut lapack_int,
    n: *const lapack_int,
    qsiz: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    d: *mut f32,
    rho: *mut f32,
    cutpnt: *const lapack_int,
    z: *mut f32,
    dlamda: *mut f32,
    q2: *mut __LAPACK_float_complex,
    ldq2: *const lapack_int,
    w: *mut f32,
    indxp: *mut lapack_int,
    indx: *mut lapack_int,
    indxq: *mut lapack_int,
    perm: *mut lapack_int,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    givnum: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().claed8_.unwrap()(
        k, n, qsiz, q, ldq, d, rho, cutpnt, z, dlamda, q2, ldq2, w, indxp, indx, indxq, perm,
        givptr, givcol, givnum, info,
    )
}

pub unsafe fn clar1v_(
    n: *const lapack_int,
    b1: *const lapack_int,
    bn: *const lapack_int,
    lambda: *const f32,
    d: *const f32,
    l: *const f32,
    ld: *const f32,
    lld: *const f32,
    pivmin: *const f32,
    gaptol: *const f32,
    z: *mut __LAPACK_float_complex,
    wantnc: *const lapack_int,
    negcnt: *mut lapack_int,
    ztz: *mut f32,
    mingma: *mut f32,
    r: *mut lapack_int,
    isuppz: *mut lapack_int,
    nrminv: *mut f32,
    resid: *mut f32,
    rqcorr: *mut f32,
    work: *mut f32,
) {
    dyload_lib().clar1v_.unwrap()(
        n, b1, bn, lambda, d, l, ld, lld, pivmin, gaptol, z, wantnc, negcnt, ztz, mingma, r,
        isuppz, nrminv, resid, rqcorr, work,
    )
}

pub unsafe fn cstemr_(
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    nzc: *const lapack_int,
    isuppz: *mut lapack_int,
    tryrac: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cstemr_.unwrap()(
        jobz, range, n, d, e, vl, vu, il, iu, m, w, z, ldz, nzc, isuppz, tryrac, work, lwork,
        iwork, liwork, info,
    )
}

pub unsafe fn cheevx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cheevx_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, work, lwork, rwork,
        iwork, ifail, info,
    )
}

pub unsafe fn cheevx_2stage_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cheevx_2stage_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, work, lwork, rwork,
        iwork, ifail, info,
    )
}

pub unsafe fn chpgvx_(
    itype: *const lapack_int,
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_float_complex,
    bp: *mut __LAPACK_float_complex,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chpgvx_.unwrap()(
        itype, jobz, range, uplo, n, ap, bp, vl, vu, il, iu, abstol, m, w, z, ldz, work, rwork,
        iwork, ifail, info,
    )
}

pub unsafe fn cpbsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    afb: *mut __LAPACK_float_complex,
    ldafb: *const lapack_int,
    equed: *mut c_char,
    s: *mut f32,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cpbsvx_.unwrap()(
        fact, uplo, n, kd, nrhs, ab, ldab, afb, ldafb, equed, s, b, ldb, x, ldx, rcond, ferr, berr,
        work, rwork, info,
    )
}

pub unsafe fn dgesvdx_(
    jobu: *const c_char,
    jobvt: *const c_char,
    range: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    ns: *mut lapack_int,
    s: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    vt: *mut f64,
    ldvt: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgesvdx_.unwrap()(
        jobu, jobvt, range, m, n, a, lda, vl, vu, il, iu, ns, s, u, ldu, vt, ldvt, work, lwork,
        iwork, info,
    )
}

pub unsafe fn dgges_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    sort: *const c_char,
    selctg: __LAPACK_dgges_func_ptr,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    sdim: *mut lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    vsl: *mut f64,
    ldvsl: *const lapack_int,
    vsr: *mut f64,
    ldvsr: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgges_.unwrap()(
        jobvsl, jobvsr, sort, selctg, n, a, lda, b, ldb, sdim, alphar, alphai, beta, vsl, ldvsl,
        vsr, ldvsr, work, lwork, bwork, info,
    )
}

pub unsafe fn dlaqz0_(
    wants: *const c_char,
    wantq: *const c_char,
    wantz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    rec: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaqz0_.unwrap()(
        wants, wantq, wantz, n, ilo, ihi, a, lda, b, ldb, alphar, alphai, beta, q, ldq, z, ldz,
        work, lwork, rec, info,
    )
}

pub unsafe fn dgges3_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    sort: *const c_char,
    selctg: __LAPACK_dgges_func_ptr,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    sdim: *mut lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    vsl: *mut f64,
    ldvsl: *const lapack_int,
    vsr: *mut f64,
    ldvsr: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgges3_.unwrap()(
        jobvsl, jobvsr, sort, selctg, n, a, lda, b, ldb, sdim, alphar, alphai, beta, vsl, ldvsl,
        vsr, ldvsr, work, lwork, bwork, info,
    )
}

pub unsafe fn dlar1v_(
    n: *const lapack_int,
    b1: *const lapack_int,
    bn: *const lapack_int,
    lambda: *const f64,
    d: *const f64,
    l: *const f64,
    ld: *const f64,
    lld: *const f64,
    pivmin: *const f64,
    gaptol: *const f64,
    z: *mut f64,
    wantnc: *const lapack_int,
    negcnt: *mut lapack_int,
    ztz: *mut f64,
    mingma: *mut f64,
    r: *mut lapack_int,
    isuppz: *mut lapack_int,
    nrminv: *mut f64,
    resid: *mut f64,
    rqcorr: *mut f64,
    work: *mut f64,
) {
    dyload_lib().dlar1v_.unwrap()(
        n, b1, bn, lambda, d, l, ld, lld, pivmin, gaptol, z, wantnc, negcnt, ztz, mingma, r,
        isuppz, nrminv, resid, rqcorr, work,
    )
}

pub unsafe fn dorcsd2by1_(
    jobu1: *const c_char,
    jobu2: *const c_char,
    jobv1t: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f64,
    ldx11: *const lapack_int,
    x21: *mut f64,
    ldx21: *const lapack_int,
    theta: *mut f64,
    u1: *mut f64,
    ldu1: *const lapack_int,
    u2: *mut f64,
    ldu2: *const lapack_int,
    v1t: *mut f64,
    ldv1t: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorcsd2by1_.unwrap()(
        jobu1, jobu2, jobv1t, m, p, q, x11, ldx11, x21, ldx21, theta, u1, ldu1, u2, ldu2, v1t,
        ldv1t, work, lwork, iwork, info,
    )
}

pub unsafe fn dpbsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    afb: *mut f64,
    ldafb: *const lapack_int,
    equed: *mut c_char,
    s: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dpbsvx_.unwrap()(
        fact, uplo, n, kd, nrhs, ab, ldab, afb, ldafb, equed, s, b, ldb, x, ldx, rcond, ferr, berr,
        work, iwork, info,
    )
}

pub unsafe fn dstemr_(
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    nzc: *const lapack_int,
    isuppz: *mut lapack_int,
    tryrac: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dstemr_.unwrap()(
        jobz, range, n, d, e, vl, vu, il, iu, m, w, z, ldz, nzc, isuppz, tryrac, work, lwork,
        iwork, liwork, info,
    )
}

pub unsafe fn dsyevr_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsyevr_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork,
        iwork, liwork, info,
    )
}

pub unsafe fn dsyevr_2stage_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsyevr_2stage_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork,
        iwork, liwork, info,
    )
}

pub unsafe fn sgesvdx_(
    jobu: *const c_char,
    jobvt: *const c_char,
    range: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    ns: *mut lapack_int,
    s: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    vt: *mut f32,
    ldvt: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgesvdx_.unwrap()(
        jobu, jobvt, range, m, n, a, lda, vl, vu, il, iu, ns, s, u, ldu, vt, ldvt, work, lwork,
        iwork, info,
    )
}

pub unsafe fn sgges_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    sort: *const c_char,
    selctg: __LAPACK_sgges_func_ptr,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    sdim: *mut lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    vsl: *mut f32,
    ldvsl: *const lapack_int,
    vsr: *mut f32,
    ldvsr: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgges_.unwrap()(
        jobvsl, jobvsr, sort, selctg, n, a, lda, b, ldb, sdim, alphar, alphai, beta, vsl, ldvsl,
        vsr, ldvsr, work, lwork, bwork, info,
    )
}

pub unsafe fn slaqz0_(
    wants: *const c_char,
    wantq: *const c_char,
    wantz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    rec: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaqz0_.unwrap()(
        wants, wantq, wantz, n, ilo, ihi, a, lda, b, ldb, alphar, alphai, beta, q, ldq, z, ldz,
        work, lwork, rec, info,
    )
}

pub unsafe fn sgges3_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    sort: *const c_char,
    selctg: __LAPACK_sgges_func_ptr,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    sdim: *mut lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    vsl: *mut f32,
    ldvsl: *const lapack_int,
    vsr: *mut f32,
    ldvsr: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgges3_.unwrap()(
        jobvsl, jobvsr, sort, selctg, n, a, lda, b, ldb, sdim, alphar, alphai, beta, vsl, ldvsl,
        vsr, ldvsr, work, lwork, bwork, info,
    )
}

pub unsafe fn slar1v_(
    n: *const lapack_int,
    b1: *const lapack_int,
    bn: *const lapack_int,
    lambda: *const f32,
    d: *const f32,
    l: *const f32,
    ld: *const f32,
    lld: *const f32,
    pivmin: *const f32,
    gaptol: *const f32,
    z: *mut f32,
    wantnc: *const lapack_int,
    negcnt: *mut lapack_int,
    ztz: *mut f32,
    mingma: *mut f32,
    r: *mut lapack_int,
    isuppz: *mut lapack_int,
    nrminv: *mut f32,
    resid: *mut f32,
    rqcorr: *mut f32,
    work: *mut f32,
) {
    dyload_lib().slar1v_.unwrap()(
        n, b1, bn, lambda, d, l, ld, lld, pivmin, gaptol, z, wantnc, negcnt, ztz, mingma, r,
        isuppz, nrminv, resid, rqcorr, work,
    )
}

pub unsafe fn sorcsd2by1_(
    jobu1: *const c_char,
    jobu2: *const c_char,
    jobv1t: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f32,
    ldx11: *const lapack_int,
    x21: *mut f32,
    ldx21: *const lapack_int,
    theta: *mut f32,
    u1: *mut f32,
    ldu1: *const lapack_int,
    u2: *mut f32,
    ldu2: *const lapack_int,
    v1t: *mut f32,
    ldv1t: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorcsd2by1_.unwrap()(
        jobu1, jobu2, jobv1t, m, p, q, x11, ldx11, x21, ldx21, theta, u1, ldu1, u2, ldu2, v1t,
        ldv1t, work, lwork, iwork, info,
    )
}

pub unsafe fn spbsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    afb: *mut f32,
    ldafb: *const lapack_int,
    equed: *mut c_char,
    s: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().spbsvx_.unwrap()(
        fact, uplo, n, kd, nrhs, ab, ldab, afb, ldafb, equed, s, b, ldb, x, ldx, rcond, ferr, berr,
        work, iwork, info,
    )
}

pub unsafe fn sstemr_(
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    nzc: *const lapack_int,
    isuppz: *mut lapack_int,
    tryrac: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sstemr_.unwrap()(
        jobz, range, n, d, e, vl, vu, il, iu, m, w, z, ldz, nzc, isuppz, tryrac, work, lwork,
        iwork, liwork, info,
    )
}

pub unsafe fn ssyevr_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssyevr_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork,
        iwork, liwork, info,
    )
}

pub unsafe fn ssyevr_2stage_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssyevr_2stage_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork,
        iwork, liwork, info,
    )
}

pub unsafe fn zgejsv_(
    joba: *const c_char,
    jobu: *const c_char,
    jobv: *const c_char,
    jobr: *const c_char,
    jobt: *const c_char,
    jobp: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    sva: *mut f64,
    u: *mut __LAPACK_double_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    cwork: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgejsv_.unwrap()(
        joba, jobu, jobv, jobr, jobt, jobp, m, n, a, lda, sva, u, ldu, v, ldv, cwork, lwork, rwork,
        lrwork, iwork, info,
    )
}

pub unsafe fn zgges_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    sort: *const c_char,
    selctg: __LAPACK_zgges_func_ptr,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    sdim: *mut lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    vsl: *mut __LAPACK_double_complex,
    ldvsl: *const lapack_int,
    vsr: *mut __LAPACK_double_complex,
    ldvsr: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgges_.unwrap()(
        jobvsl, jobvsr, sort, selctg, n, a, lda, b, ldb, sdim, alpha, beta, vsl, ldvsl, vsr, ldvsr,
        work, lwork, rwork, bwork, info,
    )
}

pub unsafe fn zlaqz0_(
    wants: *const c_char,
    wantq: *const c_char,
    wantz: *const c_char,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    rec: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlaqz0_.unwrap()(
        wants, wantq, wantz, n, ilo, ihi, a, lda, b, ldb, alpha, beta, q, ldq, z, ldz, work, lwork,
        rwork, rec, info,
    )
}

pub unsafe fn zgges3_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    sort: *const c_char,
    selctg: __LAPACK_zgges_func_ptr,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    sdim: *mut lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    vsl: *mut __LAPACK_double_complex,
    ldvsl: *const lapack_int,
    vsr: *mut __LAPACK_double_complex,
    ldvsr: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgges3_.unwrap()(
        jobvsl, jobvsr, sort, selctg, n, a, lda, b, ldb, sdim, alpha, beta, vsl, ldvsl, vsr, ldvsr,
        work, lwork, rwork, bwork, info,
    )
}

pub unsafe fn zlaed8_(
    k: *mut lapack_int,
    n: *const lapack_int,
    qsiz: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    d: *mut f64,
    rho: *mut f64,
    cutpnt: *const lapack_int,
    z: *mut f64,
    dlamda: *mut f64,
    q2: *mut __LAPACK_double_complex,
    ldq2: *const lapack_int,
    w: *mut f64,
    indxp: *mut lapack_int,
    indx: *mut lapack_int,
    indxq: *mut lapack_int,
    perm: *mut lapack_int,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    givnum: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zlaed8_.unwrap()(
        k, n, qsiz, q, ldq, d, rho, cutpnt, z, dlamda, q2, ldq2, w, indxp, indx, indxq, perm,
        givptr, givcol, givnum, info,
    )
}

pub unsafe fn zlar1v_(
    n: *const lapack_int,
    b1: *const lapack_int,
    bn: *const lapack_int,
    lambda: *const f64,
    d: *const f64,
    l: *const f64,
    ld: *const f64,
    lld: *const f64,
    pivmin: *const f64,
    gaptol: *const f64,
    z: *mut __LAPACK_double_complex,
    wantnc: *const lapack_int,
    negcnt: *mut lapack_int,
    ztz: *mut f64,
    mingma: *mut f64,
    r: *mut lapack_int,
    isuppz: *mut lapack_int,
    nrminv: *mut f64,
    resid: *mut f64,
    rqcorr: *mut f64,
    work: *mut f64,
) {
    dyload_lib().zlar1v_.unwrap()(
        n, b1, bn, lambda, d, l, ld, lld, pivmin, gaptol, z, wantnc, negcnt, ztz, mingma, r,
        isuppz, nrminv, resid, rqcorr, work,
    )
}

pub unsafe fn zstemr_(
    jobz: *const c_char,
    range: *const c_char,
    n: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    nzc: *const lapack_int,
    isuppz: *mut lapack_int,
    tryrac: *mut lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zstemr_.unwrap()(
        jobz, range, n, d, e, vl, vu, il, iu, m, w, z, ldz, nzc, isuppz, tryrac, work, lwork,
        iwork, liwork, info,
    )
}

pub unsafe fn zheevx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zheevx_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, work, lwork, rwork,
        iwork, ifail, info,
    )
}

pub unsafe fn zheevx_2stage_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zheevx_2stage_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, work, lwork, rwork,
        iwork, ifail, info,
    )
}

pub unsafe fn zhpgvx_(
    itype: *const lapack_int,
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ap: *mut __LAPACK_double_complex,
    bp: *mut __LAPACK_double_complex,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhpgvx_.unwrap()(
        itype, jobz, range, uplo, n, ap, bp, vl, vu, il, iu, abstol, m, w, z, ldz, work, rwork,
        iwork, ifail, info,
    )
}

pub unsafe fn zpbsvx_(
    fact: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    afb: *mut __LAPACK_double_complex,
    ldafb: *const lapack_int,
    equed: *mut c_char,
    s: *mut f64,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zpbsvx_.unwrap()(
        fact, uplo, n, kd, nrhs, ab, ldab, afb, ldafb, equed, s, b, ldb, x, ldx, rcond, ferr, berr,
        work, rwork, info,
    )
}

pub unsafe fn cgeevx_(
    balanc: *const c_char,
    jobvl: *const c_char,
    jobvr: *const c_char,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    w: *mut __LAPACK_float_complex,
    vl: *mut __LAPACK_float_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_float_complex,
    ldvr: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    scale: *mut f32,
    abnrm: *mut f32,
    rconde: *mut f32,
    rcondv: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgeevx_.unwrap()(
        balanc, jobvl, jobvr, sense, n, a, lda, w, vl, ldvl, vr, ldvr, ilo, ihi, scale, abnrm,
        rconde, rcondv, work, lwork, rwork, info,
    )
}

pub unsafe fn cgesvdq_(
    joba: *const c_char,
    jobp: *const c_char,
    jobr: *const c_char,
    jobu: *const c_char,
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    s: *mut f32,
    u: *mut __LAPACK_float_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    numrank: *mut lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    cwork: *mut __LAPACK_float_complex,
    lcwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgesvdq_.unwrap()(
        joba, jobp, jobr, jobu, jobv, m, n, a, lda, s, u, ldu, v, ldv, numrank, iwork, liwork,
        cwork, lcwork, rwork, lrwork, info,
    )
}

pub unsafe fn cgesvdx_(
    jobu: *const c_char,
    jobvt: *const c_char,
    range: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    ns: *mut lapack_int,
    s: *mut f32,
    u: *mut __LAPACK_float_complex,
    ldu: *const lapack_int,
    vt: *mut __LAPACK_float_complex,
    ldvt: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgesvdx_.unwrap()(
        jobu, jobvt, range, m, n, a, lda, vl, vu, il, iu, ns, s, u, ldu, vt, ldvt, work, lwork,
        rwork, iwork, info,
    )
}

pub unsafe fn cgesvx_(
    fact: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    af: *mut __LAPACK_float_complex,
    ldaf: *const lapack_int,
    ipiv: *mut lapack_int,
    equed: *mut c_char,
    r: *mut f32,
    c: *mut f32,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgesvx_.unwrap()(
        fact, trans, n, nrhs, a, lda, af, ldaf, ipiv, equed, r, c, b, ldb, x, ldx, rcond, ferr,
        berr, work, rwork, info,
    )
}

pub unsafe fn ctgsyl_(
    trans: *const c_char,
    ijob: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    c: *mut __LAPACK_float_complex,
    ldc: *const lapack_int,
    d: *const __LAPACK_float_complex,
    ldd: *const lapack_int,
    e: *const __LAPACK_float_complex,
    lde: *const lapack_int,
    f: *mut __LAPACK_float_complex,
    ldf: *const lapack_int,
    scale: *mut f32,
    dif: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctgsyl_.unwrap()(
        trans, ijob, m, n, a, lda, b, ldb, c, ldc, d, ldd, e, lde, f, ldf, scale, dif, work, lwork,
        iwork, info,
    )
}

pub unsafe fn cgtsvx_(
    fact: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const __LAPACK_float_complex,
    d: *const __LAPACK_float_complex,
    du: *const __LAPACK_float_complex,
    dlf: *mut __LAPACK_float_complex,
    df: *mut __LAPACK_float_complex,
    duf: *mut __LAPACK_float_complex,
    du2: *mut __LAPACK_float_complex,
    ipiv: *mut lapack_int,
    b: *const __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgtsvx_.unwrap()(
        fact, trans, n, nrhs, dl, d, du, dlf, df, duf, du2, ipiv, b, ldb, x, ldx, rcond, ferr,
        berr, work, rwork, info,
    )
}

pub unsafe fn claed7_(
    n: *const lapack_int,
    cutpnt: *const lapack_int,
    qsiz: *const lapack_int,
    tlvls: *const lapack_int,
    curlvl: *const lapack_int,
    curpbm: *const lapack_int,
    d: *mut f32,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    rho: *mut f32,
    indxq: *mut lapack_int,
    qstore: *mut f32,
    qptr: *mut lapack_int,
    prmptr: *mut lapack_int,
    perm: *mut lapack_int,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    givnum: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().claed7_.unwrap()(
        n, cutpnt, qsiz, tlvls, curlvl, curpbm, d, q, ldq, rho, indxq, qstore, qptr, prmptr, perm,
        givptr, givcol, givnum, work, rwork, iwork, info,
    )
}

pub unsafe fn slaed8_(
    icompq: *const lapack_int,
    k: *mut lapack_int,
    n: *const lapack_int,
    qsiz: *const lapack_int,
    d: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    indxq: *mut lapack_int,
    rho: *mut f32,
    cutpnt: *const lapack_int,
    z: *mut f32,
    dlamda: *mut f32,
    q2: *mut f32,
    ldq2: *const lapack_int,
    w: *mut f32,
    perm: *mut lapack_int,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    givnum: *mut f32,
    indxp: *mut lapack_int,
    indx: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaed8_.unwrap()(
        icompq, k, n, qsiz, d, q, ldq, indxq, rho, cutpnt, z, dlamda, q2, ldq2, w, perm, givptr,
        givcol, givnum, indxp, indx, info,
    )
}

pub unsafe fn slaed7_(
    icompq: *const lapack_int,
    n: *const lapack_int,
    qsiz: *const lapack_int,
    tlvls: *const lapack_int,
    curlvl: *const lapack_int,
    curpbm: *const lapack_int,
    d: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    indxq: *mut lapack_int,
    rho: *mut f32,
    cutpnt: *const lapack_int,
    qstore: *mut f32,
    qptr: *mut lapack_int,
    prmptr: *mut lapack_int,
    perm: *mut lapack_int,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    givnum: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaed7_.unwrap()(
        icompq, n, qsiz, tlvls, curlvl, curpbm, d, q, ldq, indxq, rho, cutpnt, qstore, qptr,
        prmptr, perm, givptr, givcol, givnum, work, iwork, info,
    )
}

pub unsafe fn cunbdb_(
    trans: *const c_char,
    signs: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_float_complex,
    ldx11: *const lapack_int,
    x12: *mut __LAPACK_float_complex,
    ldx12: *const lapack_int,
    x21: *mut __LAPACK_float_complex,
    ldx21: *const lapack_int,
    x22: *mut __LAPACK_float_complex,
    ldx22: *const lapack_int,
    theta: *mut f32,
    phi: *mut f32,
    taup1: *mut __LAPACK_float_complex,
    taup2: *mut __LAPACK_float_complex,
    tauq1: *mut __LAPACK_float_complex,
    tauq2: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cunbdb_.unwrap()(
        trans, signs, m, p, q, x11, ldx11, x12, ldx12, x21, ldx21, x22, ldx22, theta, phi, taup1,
        taup2, tauq1, tauq2, work, lwork, info,
    )
}

pub unsafe fn dgesvdq_(
    joba: *const c_char,
    jobp: *const c_char,
    jobr: *const c_char,
    jobu: *const c_char,
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    s: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    numrank: *mut lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgesvdq_.unwrap()(
        joba, jobp, jobr, jobu, jobv, m, n, a, lda, s, u, ldu, v, ldv, numrank, iwork, liwork,
        work, lwork, rwork, lrwork, info,
    )
}

pub unsafe fn dgesvx_(
    fact: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    af: *mut f64,
    ldaf: *const lapack_int,
    ipiv: *mut lapack_int,
    equed: *mut c_char,
    r: *mut f64,
    c: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgesvx_.unwrap()(
        fact, trans, n, nrhs, a, lda, af, ldaf, ipiv, equed, r, c, b, ldb, x, ldx, rcond, ferr,
        berr, work, iwork, info,
    )
}

pub unsafe fn dtgsy2_(
    trans: *const c_char,
    ijob: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    d: *const f64,
    ldd: *const lapack_int,
    e: *const f64,
    lde: *const lapack_int,
    f: *mut f64,
    ldf: *const lapack_int,
    scale: *mut f64,
    rdsum: *mut f64,
    rdscal: *mut f64,
    iwork: *mut lapack_int,
    pq: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtgsy2_.unwrap()(
        trans, ijob, m, n, a, lda, b, ldb, c, ldc, d, ldd, e, lde, f, ldf, scale, rdsum, rdscal,
        iwork, pq, info,
    )
}

pub unsafe fn dtgsyl_(
    trans: *const c_char,
    ijob: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f64,
    lda: *const lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    c: *mut f64,
    ldc: *const lapack_int,
    d: *const f64,
    ldd: *const lapack_int,
    e: *const f64,
    lde: *const lapack_int,
    f: *mut f64,
    ldf: *const lapack_int,
    scale: *mut f64,
    dif: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtgsyl_.unwrap()(
        trans, ijob, m, n, a, lda, b, ldb, c, ldc, d, ldd, e, lde, f, ldf, scale, dif, work, lwork,
        iwork, info,
    )
}

pub unsafe fn dgtsvx_(
    fact: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const f64,
    d: *const f64,
    du: *const f64,
    dlf: *mut f64,
    df: *mut f64,
    duf: *mut f64,
    du2: *mut f64,
    ipiv: *mut lapack_int,
    b: *const f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgtsvx_.unwrap()(
        fact, trans, n, nrhs, dl, d, du, dlf, df, duf, du2, ipiv, b, ldb, x, ldx, rcond, ferr,
        berr, work, iwork, info,
    )
}

pub unsafe fn dlaed8_(
    icompq: *const lapack_int,
    k: *mut lapack_int,
    n: *const lapack_int,
    qsiz: *const lapack_int,
    d: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    indxq: *mut lapack_int,
    rho: *mut f64,
    cutpnt: *const lapack_int,
    z: *mut f64,
    dlamda: *mut f64,
    q2: *mut f64,
    ldq2: *const lapack_int,
    w: *mut f64,
    perm: *mut lapack_int,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    givnum: *mut f64,
    indxp: *mut lapack_int,
    indx: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaed8_.unwrap()(
        icompq, k, n, qsiz, d, q, ldq, indxq, rho, cutpnt, z, dlamda, q2, ldq2, w, perm, givptr,
        givcol, givnum, indxp, indx, info,
    )
}

pub unsafe fn dlaed7_(
    icompq: *const lapack_int,
    n: *const lapack_int,
    qsiz: *const lapack_int,
    tlvls: *const lapack_int,
    curlvl: *const lapack_int,
    curpbm: *const lapack_int,
    d: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    indxq: *mut lapack_int,
    rho: *mut f64,
    cutpnt: *const lapack_int,
    qstore: *mut f64,
    qptr: *mut lapack_int,
    prmptr: *mut lapack_int,
    perm: *mut lapack_int,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    givnum: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaed7_.unwrap()(
        icompq, n, qsiz, tlvls, curlvl, curpbm, d, q, ldq, indxq, rho, cutpnt, qstore, qptr,
        prmptr, perm, givptr, givcol, givnum, work, iwork, info,
    )
}

pub unsafe fn dorbdb_(
    trans: *const c_char,
    signs: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f64,
    ldx11: *const lapack_int,
    x12: *mut f64,
    ldx12: *const lapack_int,
    x21: *mut f64,
    ldx21: *const lapack_int,
    x22: *mut f64,
    ldx22: *const lapack_int,
    theta: *mut f64,
    phi: *mut f64,
    taup1: *mut f64,
    taup2: *mut f64,
    tauq1: *mut f64,
    tauq2: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorbdb_.unwrap()(
        trans, signs, m, p, q, x11, ldx11, x12, ldx12, x21, ldx21, x22, ldx22, theta, phi, taup1,
        taup2, tauq1, tauq2, work, lwork, info,
    )
}

pub unsafe fn dsbevx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsbevx_.unwrap()(
        jobz, range, uplo, n, kd, ab, ldab, q, ldq, vl, vu, il, iu, abstol, m, w, z, ldz, work,
        iwork, ifail, info,
    )
}

pub unsafe fn sgesvdq_(
    joba: *const c_char,
    jobp: *const c_char,
    jobr: *const c_char,
    jobu: *const c_char,
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    s: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    numrank: *mut lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgesvdq_.unwrap()(
        joba, jobp, jobr, jobu, jobv, m, n, a, lda, s, u, ldu, v, ldv, numrank, iwork, liwork,
        work, lwork, rwork, lrwork, info,
    )
}

pub unsafe fn sgesvx_(
    fact: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    af: *mut f32,
    ldaf: *const lapack_int,
    ipiv: *mut lapack_int,
    equed: *mut c_char,
    r: *mut f32,
    c: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgesvx_.unwrap()(
        fact, trans, n, nrhs, a, lda, af, ldaf, ipiv, equed, r, c, b, ldb, x, ldx, rcond, ferr,
        berr, work, iwork, info,
    )
}

pub unsafe fn stgsy2_(
    trans: *const c_char,
    ijob: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    d: *const f32,
    ldd: *const lapack_int,
    e: *const f32,
    lde: *const lapack_int,
    f: *mut f32,
    ldf: *const lapack_int,
    scale: *mut f32,
    rdsum: *mut f32,
    rdscal: *mut f32,
    iwork: *mut lapack_int,
    pq: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stgsy2_.unwrap()(
        trans, ijob, m, n, a, lda, b, ldb, c, ldc, d, ldd, e, lde, f, ldf, scale, rdsum, rdscal,
        iwork, pq, info,
    )
}

pub unsafe fn stgsyl_(
    trans: *const c_char,
    ijob: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const f32,
    lda: *const lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    c: *mut f32,
    ldc: *const lapack_int,
    d: *const f32,
    ldd: *const lapack_int,
    e: *const f32,
    lde: *const lapack_int,
    f: *mut f32,
    ldf: *const lapack_int,
    scale: *mut f32,
    dif: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stgsyl_.unwrap()(
        trans, ijob, m, n, a, lda, b, ldb, c, ldc, d, ldd, e, lde, f, ldf, scale, dif, work, lwork,
        iwork, info,
    )
}

pub unsafe fn sgtsvx_(
    fact: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const f32,
    d: *const f32,
    du: *const f32,
    dlf: *mut f32,
    df: *mut f32,
    duf: *mut f32,
    du2: *mut f32,
    ipiv: *mut lapack_int,
    b: *const f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgtsvx_.unwrap()(
        fact, trans, n, nrhs, dl, d, du, dlf, df, duf, du2, ipiv, b, ldb, x, ldx, rcond, ferr,
        berr, work, iwork, info,
    )
}

pub unsafe fn sorbdb_(
    trans: *const c_char,
    signs: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f32,
    ldx11: *const lapack_int,
    x12: *mut f32,
    ldx12: *const lapack_int,
    x21: *mut f32,
    ldx21: *const lapack_int,
    x22: *mut f32,
    ldx22: *const lapack_int,
    theta: *mut f32,
    phi: *mut f32,
    taup1: *mut f32,
    taup2: *mut f32,
    tauq1: *mut f32,
    tauq2: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorbdb_.unwrap()(
        trans, signs, m, p, q, x11, ldx11, x12, ldx12, x21, ldx21, x22, ldx22, theta, phi, taup1,
        taup2, tauq1, tauq2, work, lwork, info,
    )
}

pub unsafe fn ssbevx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssbevx_.unwrap()(
        jobz, range, uplo, n, kd, ab, ldab, q, ldq, vl, vu, il, iu, abstol, m, w, z, ldz, work,
        iwork, ifail, info,
    )
}

pub unsafe fn zgeevx_(
    balanc: *const c_char,
    jobvl: *const c_char,
    jobvr: *const c_char,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    w: *mut __LAPACK_double_complex,
    vl: *mut __LAPACK_double_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_double_complex,
    ldvr: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    scale: *mut f64,
    abnrm: *mut f64,
    rconde: *mut f64,
    rcondv: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgeevx_.unwrap()(
        balanc, jobvl, jobvr, sense, n, a, lda, w, vl, ldvl, vr, ldvr, ilo, ihi, scale, abnrm,
        rconde, rcondv, work, lwork, rwork, info,
    )
}

pub unsafe fn zgesvdq_(
    joba: *const c_char,
    jobp: *const c_char,
    jobr: *const c_char,
    jobu: *const c_char,
    jobv: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    s: *mut f64,
    u: *mut __LAPACK_double_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    numrank: *mut lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    cwork: *mut __LAPACK_double_complex,
    lcwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgesvdq_.unwrap()(
        joba, jobp, jobr, jobu, jobv, m, n, a, lda, s, u, ldu, v, ldv, numrank, iwork, liwork,
        cwork, lcwork, rwork, lrwork, info,
    )
}

pub unsafe fn zgesvdx_(
    jobu: *const c_char,
    jobvt: *const c_char,
    range: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    ns: *mut lapack_int,
    s: *mut f64,
    u: *mut __LAPACK_double_complex,
    ldu: *const lapack_int,
    vt: *mut __LAPACK_double_complex,
    ldvt: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgesvdx_.unwrap()(
        jobu, jobvt, range, m, n, a, lda, vl, vu, il, iu, ns, s, u, ldu, vt, ldvt, work, lwork,
        rwork, iwork, info,
    )
}

pub unsafe fn zgesvx_(
    fact: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    af: *mut __LAPACK_double_complex,
    ldaf: *const lapack_int,
    ipiv: *mut lapack_int,
    equed: *mut c_char,
    r: *mut f64,
    c: *mut f64,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgesvx_.unwrap()(
        fact, trans, n, nrhs, a, lda, af, ldaf, ipiv, equed, r, c, b, ldb, x, ldx, rcond, ferr,
        berr, work, rwork, info,
    )
}

pub unsafe fn ztgsyl_(
    trans: *const c_char,
    ijob: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    c: *mut __LAPACK_double_complex,
    ldc: *const lapack_int,
    d: *const __LAPACK_double_complex,
    ldd: *const lapack_int,
    e: *const __LAPACK_double_complex,
    lde: *const lapack_int,
    f: *mut __LAPACK_double_complex,
    ldf: *const lapack_int,
    scale: *mut f64,
    dif: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztgsyl_.unwrap()(
        trans, ijob, m, n, a, lda, b, ldb, c, ldc, d, ldd, e, lde, f, ldf, scale, dif, work, lwork,
        iwork, info,
    )
}

pub unsafe fn zgtsvx_(
    fact: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    dl: *const __LAPACK_double_complex,
    d: *const __LAPACK_double_complex,
    du: *const __LAPACK_double_complex,
    dlf: *mut __LAPACK_double_complex,
    df: *mut __LAPACK_double_complex,
    duf: *mut __LAPACK_double_complex,
    du2: *mut __LAPACK_double_complex,
    ipiv: *mut lapack_int,
    b: *const __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgtsvx_.unwrap()(
        fact, trans, n, nrhs, dl, d, du, dlf, df, duf, du2, ipiv, b, ldb, x, ldx, rcond, ferr,
        berr, work, rwork, info,
    )
}

pub unsafe fn zlaed7_(
    n: *const lapack_int,
    cutpnt: *const lapack_int,
    qsiz: *const lapack_int,
    tlvls: *const lapack_int,
    curlvl: *const lapack_int,
    curpbm: *const lapack_int,
    d: *mut f64,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    rho: *mut f64,
    indxq: *mut lapack_int,
    qstore: *mut f64,
    qptr: *mut lapack_int,
    prmptr: *mut lapack_int,
    perm: *mut lapack_int,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    givnum: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlaed7_.unwrap()(
        n, cutpnt, qsiz, tlvls, curlvl, curpbm, d, q, ldq, rho, indxq, qstore, qptr, prmptr, perm,
        givptr, givcol, givnum, work, rwork, iwork, info,
    )
}

pub unsafe fn zunbdb_(
    trans: *const c_char,
    signs: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_double_complex,
    ldx11: *const lapack_int,
    x12: *mut __LAPACK_double_complex,
    ldx12: *const lapack_int,
    x21: *mut __LAPACK_double_complex,
    ldx21: *const lapack_int,
    x22: *mut __LAPACK_double_complex,
    ldx22: *const lapack_int,
    theta: *mut f64,
    phi: *mut f64,
    taup1: *mut __LAPACK_double_complex,
    taup2: *mut __LAPACK_double_complex,
    tauq1: *mut __LAPACK_double_complex,
    tauq2: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zunbdb_.unwrap()(
        trans, signs, m, p, q, x11, ldx11, x12, ldx12, x21, ldx21, x22, ldx22, theta, phi, taup1,
        taup2, tauq1, tauq2, work, lwork, info,
    )
}

pub unsafe fn slasd2_(
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    k: *mut lapack_int,
    d: *mut f32,
    z: *mut f32,
    alpha: *const f32,
    beta: *const f32,
    u: *mut f32,
    ldu: *const lapack_int,
    vt: *mut f32,
    ldvt: *const lapack_int,
    dsigma: *mut f32,
    u2: *mut f32,
    ldu2: *const lapack_int,
    vt2: *mut f32,
    ldvt2: *const lapack_int,
    idxp: *mut lapack_int,
    idx: *mut lapack_int,
    idxc: *mut lapack_int,
    idxq: *mut lapack_int,
    coltyp: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slasd2_.unwrap()(
        nl, nr, sqre, k, d, z, alpha, beta, u, ldu, vt, ldvt, dsigma, u2, ldu2, vt2, ldvt2, idxp,
        idx, idxc, idxq, coltyp, info,
    )
}

pub unsafe fn chbevx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chbevx_.unwrap()(
        jobz, range, uplo, n, kd, ab, ldab, q, ldq, vl, vu, il, iu, abstol, m, w, z, ldz, work,
        rwork, iwork, ifail, info,
    )
}

pub unsafe fn cheevr_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cheevr_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork,
        rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn cheevr_2stage_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cheevr_2stage_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork,
        rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn cuncsd2by1_(
    jobu1: *const c_char,
    jobu2: *const c_char,
    jobv1t: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_float_complex,
    ldx11: *const lapack_int,
    x21: *mut __LAPACK_float_complex,
    ldx21: *const lapack_int,
    theta: *mut f32,
    u1: *mut __LAPACK_float_complex,
    ldu1: *const lapack_int,
    u2: *mut __LAPACK_float_complex,
    ldu2: *const lapack_int,
    v1t: *mut __LAPACK_float_complex,
    ldv1t: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cuncsd2by1_.unwrap()(
        jobu1, jobu2, jobv1t, m, p, q, x11, ldx11, x21, ldx21, theta, u1, ldu1, u2, ldu2, v1t,
        ldv1t, work, lwork, rwork, lrwork, iwork, info,
    )
}

pub unsafe fn dlasd2_(
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    k: *mut lapack_int,
    d: *mut f64,
    z: *mut f64,
    alpha: *const f64,
    beta: *const f64,
    u: *mut f64,
    ldu: *const lapack_int,
    vt: *mut f64,
    ldvt: *const lapack_int,
    dsigma: *mut f64,
    u2: *mut f64,
    ldu2: *const lapack_int,
    vt2: *mut f64,
    ldvt2: *const lapack_int,
    idxp: *mut lapack_int,
    idx: *mut lapack_int,
    idxc: *mut lapack_int,
    idxq: *mut lapack_int,
    coltyp: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlasd2_.unwrap()(
        nl, nr, sqre, k, d, z, alpha, beta, u, ldu, vt, ldvt, dsigma, u2, ldu2, vt2, ldvt2, idxp,
        idx, idxc, idxq, coltyp, info,
    )
}

pub unsafe fn dgeevx_(
    balanc: *const c_char,
    jobvl: *const c_char,
    jobvr: *const c_char,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    wr: *mut f64,
    wi: *mut f64,
    vl: *mut f64,
    ldvl: *const lapack_int,
    vr: *mut f64,
    ldvr: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    scale: *mut f64,
    abnrm: *mut f64,
    rconde: *mut f64,
    rcondv: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgeevx_.unwrap()(
        balanc, jobvl, jobvr, sense, n, a, lda, wr, wi, vl, ldvl, vr, ldvr, ilo, ihi, scale, abnrm,
        rconde, rcondv, work, lwork, iwork, info,
    )
}

pub unsafe fn dggsvd_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    p: *const lapack_int,
    k: *mut lapack_int,
    l: *mut lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    alpha: *mut f64,
    beta: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dggsvd_.unwrap()(
        jobu, jobv, jobq, m, n, p, k, l, a, lda, b, ldb, alpha, beta, u, ldu, v, ldv, q, ldq, work,
        iwork, info,
    )
}

pub unsafe fn dsbevx_2stage_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    q: *const f64,
    ldq: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsbevx_2stage_.unwrap()(
        jobz, range, uplo, n, kd, ab, ldab, q, ldq, vl, vu, il, iu, abstol, m, w, z, ldz, work,
        lwork, iwork, ifail, info,
    )
}

pub unsafe fn dsygvx_(
    itype: *const lapack_int,
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsygvx_.unwrap()(
        itype, jobz, range, uplo, n, a, lda, b, ldb, vl, vu, il, iu, abstol, m, w, z, ldz, work,
        lwork, iwork, ifail, info,
    )
}

pub unsafe fn sgeevx_(
    balanc: *const c_char,
    jobvl: *const c_char,
    jobvr: *const c_char,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    wr: *mut f32,
    wi: *mut f32,
    vl: *mut f32,
    ldvl: *const lapack_int,
    vr: *mut f32,
    ldvr: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    scale: *mut f32,
    abnrm: *mut f32,
    rconde: *mut f32,
    rcondv: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgeevx_.unwrap()(
        balanc, jobvl, jobvr, sense, n, a, lda, wr, wi, vl, ldvl, vr, ldvr, ilo, ihi, scale, abnrm,
        rconde, rcondv, work, lwork, iwork, info,
    )
}

pub unsafe fn sggsvd_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    p: *const lapack_int,
    k: *mut lapack_int,
    l: *mut lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    alpha: *mut f32,
    beta: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sggsvd_.unwrap()(
        jobu, jobv, jobq, m, n, p, k, l, a, lda, b, ldb, alpha, beta, u, ldu, v, ldv, q, ldq, work,
        iwork, info,
    )
}

pub unsafe fn ssbevx_2stage_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    q: *const f32,
    ldq: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssbevx_2stage_.unwrap()(
        jobz, range, uplo, n, kd, ab, ldab, q, ldq, vl, vu, il, iu, abstol, m, w, z, ldz, work,
        lwork, iwork, ifail, info,
    )
}

pub unsafe fn ssygvx_(
    itype: *const lapack_int,
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssygvx_.unwrap()(
        itype, jobz, range, uplo, n, a, lda, b, ldb, vl, vu, il, iu, abstol, m, w, z, ldz, work,
        lwork, iwork, ifail, info,
    )
}

pub unsafe fn zhbevx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhbevx_.unwrap()(
        jobz, range, uplo, n, kd, ab, ldab, q, ldq, vl, vu, il, iu, abstol, m, w, z, ldz, work,
        rwork, iwork, ifail, info,
    )
}

pub unsafe fn zheevr_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zheevr_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork,
        rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn zheevr_2stage_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zheevr_2stage_.unwrap()(
        jobz, range, uplo, n, a, lda, vl, vu, il, iu, abstol, m, w, z, ldz, isuppz, work, lwork,
        rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn zuncsd2by1_(
    jobu1: *const c_char,
    jobu2: *const c_char,
    jobv1t: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_double_complex,
    ldx11: *const lapack_int,
    x21: *mut __LAPACK_double_complex,
    ldx21: *const lapack_int,
    theta: *mut f64,
    u1: *mut __LAPACK_double_complex,
    ldu1: *const lapack_int,
    u2: *mut __LAPACK_double_complex,
    ldu2: *const lapack_int,
    v1t: *mut __LAPACK_double_complex,
    ldv1t: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zuncsd2by1_.unwrap()(
        jobu1, jobu2, jobv1t, m, p, q, x11, ldx11, x21, ldx21, theta, u1, ldu1, u2, ldu2, v1t,
        ldv1t, work, lwork, rwork, lrwork, iwork, info,
    )
}

pub unsafe fn cgbsvx_(
    fact: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    afb: *mut __LAPACK_float_complex,
    ldafb: *const lapack_int,
    ipiv: *mut lapack_int,
    equed: *mut c_char,
    r: *mut f32,
    c: *mut f32,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().cgbsvx_.unwrap()(
        fact, trans, n, kl, ku, nrhs, ab, ldab, afb, ldafb, ipiv, equed, r, c, b, ldb, x, ldx,
        rcond, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn claqr5_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    kacc22: *const lapack_int,
    n: *const lapack_int,
    ktop: *const lapack_int,
    kbot: *const lapack_int,
    nshfts: *const lapack_int,
    s: *const __LAPACK_float_complex,
    h: *mut __LAPACK_float_complex,
    ldh: *const lapack_int,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    u: *mut __LAPACK_float_complex,
    ldu: *const lapack_int,
    nv: *const lapack_int,
    wv: *mut __LAPACK_float_complex,
    ldwv: *const lapack_int,
    nh: *const lapack_int,
    wh: *mut __LAPACK_float_complex,
    ldwh: *const lapack_int,
) {
    dyload_lib().claqr5_.unwrap()(
        wantt, wantz, kacc22, n, ktop, kbot, nshfts, s, h, ldh, iloz, ihiz, z, ldz, v, ldv, u, ldu,
        nv, wv, ldwv, nh, wh, ldwh,
    )
}

pub unsafe fn clals0_(
    icompq: *const lapack_int,
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    nrhs: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    bx: *mut __LAPACK_float_complex,
    ldbx: *const lapack_int,
    perm: *const lapack_int,
    givptr: *const lapack_int,
    givcol: *const lapack_int,
    ldgcol: *const lapack_int,
    givnum: *const f32,
    ldgnum: *const lapack_int,
    poles: *const f32,
    difl: *const f32,
    difr: *const f32,
    z: *const f32,
    k: *const lapack_int,
    c: *const f32,
    s: *const f32,
    rwork: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().clals0_.unwrap()(
        icompq, nl, nr, sqre, nrhs, b, ldb, bx, ldbx, perm, givptr, givcol, ldgcol, givnum, ldgnum,
        poles, difl, difr, z, k, c, s, rwork, info,
    )
}

pub unsafe fn slasda_(
    icompq: *const lapack_int,
    smlsiz: *const lapack_int,
    n: *const lapack_int,
    sqre: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    vt: *mut f32,
    k: *mut lapack_int,
    difl: *mut f32,
    difr: *mut f32,
    z: *mut f32,
    poles: *mut f32,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    ldgcol: *const lapack_int,
    perm: *mut lapack_int,
    givnum: *mut f32,
    c: *mut f32,
    s: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slasda_.unwrap()(
        icompq, smlsiz, n, sqre, d, e, u, ldu, vt, k, difl, difr, z, poles, givptr, givcol, ldgcol,
        perm, givnum, c, s, work, iwork, info,
    )
}

pub unsafe fn ctgsen_(
    ijob: *const lapack_int,
    wantq: *const lapack_int,
    wantz: *const lapack_int,
    select: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    m: *mut lapack_int,
    pl: *mut f32,
    pr: *mut f32,
    dif: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctgsen_.unwrap()(
        ijob, wantq, wantz, select, n, a, lda, b, ldb, alpha, beta, q, ldq, z, ldz, m, pl, pr, dif,
        work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn cggsvd_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    p: *const lapack_int,
    k: *mut lapack_int,
    l: *mut lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    alpha: *mut f32,
    beta: *mut f32,
    u: *mut __LAPACK_float_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cggsvd_.unwrap()(
        jobu, jobv, jobq, m, n, p, k, l, a, lda, b, ldb, alpha, beta, u, ldu, v, ldv, q, ldq, work,
        rwork, iwork, info,
    )
}

pub unsafe fn chbevx_2stage_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    q: *const __LAPACK_float_complex,
    ldq: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chbevx_2stage_.unwrap()(
        jobz, range, uplo, n, kd, ab, ldab, q, ldq, vl, vu, il, iu, abstol, m, w, z, ldz, work,
        lwork, rwork, iwork, ifail, info,
    )
}

pub unsafe fn chegvx_(
    itype: *const lapack_int,
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chegvx_.unwrap()(
        itype, jobz, range, uplo, n, a, lda, b, ldb, vl, vu, il, iu, abstol, m, w, z, ldz, work,
        lwork, rwork, iwork, ifail, info,
    )
}

pub unsafe fn dlasda_(
    icompq: *const lapack_int,
    smlsiz: *const lapack_int,
    n: *const lapack_int,
    sqre: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    vt: *mut f64,
    k: *mut lapack_int,
    difl: *mut f64,
    difr: *mut f64,
    z: *mut f64,
    poles: *mut f64,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    ldgcol: *const lapack_int,
    perm: *mut lapack_int,
    givnum: *mut f64,
    c: *mut f64,
    s: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlasda_.unwrap()(
        icompq, smlsiz, n, sqre, d, e, u, ldu, vt, k, difl, difr, z, poles, givptr, givcol, ldgcol,
        perm, givnum, c, s, work, iwork, info,
    )
}

pub unsafe fn dgbsvx_(
    fact: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    afb: *mut f64,
    ldafb: *const lapack_int,
    ipiv: *mut lapack_int,
    equed: *mut c_char,
    r: *mut f64,
    c: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgbsvx_.unwrap()(
        fact, trans, n, kl, ku, nrhs, ab, ldab, afb, ldafb, ipiv, equed, r, c, b, ldb, x, ldx,
        rcond, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn dlals0_(
    icompq: *const lapack_int,
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    nrhs: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    bx: *mut f64,
    ldbx: *const lapack_int,
    perm: *const lapack_int,
    givptr: *const lapack_int,
    givcol: *const lapack_int,
    ldgcol: *const lapack_int,
    givnum: *const f64,
    ldgnum: *const lapack_int,
    poles: *const f64,
    difl: *const f64,
    difr: *const f64,
    z: *const f64,
    k: *const lapack_int,
    c: *const f64,
    s: *const f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlals0_.unwrap()(
        icompq, nl, nr, sqre, nrhs, b, ldb, bx, ldbx, perm, givptr, givcol, ldgcol, givnum, ldgnum,
        poles, difl, difr, z, k, c, s, work, info,
    )
}

pub unsafe fn dggsvp_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    tola: *const f64,
    tolb: *const f64,
    k: *mut lapack_int,
    l: *mut lapack_int,
    u: *mut f64,
    ldu: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    iwork: *mut lapack_int,
    tau: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dggsvp_.unwrap()(
        jobu, jobv, jobq, m, p, n, a, lda, b, ldb, tola, tolb, k, l, u, ldu, v, ldv, q, ldq, iwork,
        tau, work, info,
    )
}

pub unsafe fn dggsvd3_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    p: *const lapack_int,
    k: *mut lapack_int,
    l: *mut lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    alpha: *mut f64,
    beta: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dggsvd3_.unwrap()(
        jobu, jobv, jobq, m, n, p, k, l, a, lda, b, ldb, alpha, beta, u, ldu, v, ldv, q, ldq, work,
        lwork, iwork, info,
    )
}

pub unsafe fn sgbsvx_(
    fact: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    afb: *mut f32,
    ldafb: *const lapack_int,
    ipiv: *mut lapack_int,
    equed: *mut c_char,
    r: *mut f32,
    c: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    rcond: *mut f32,
    ferr: *mut f32,
    berr: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgbsvx_.unwrap()(
        fact, trans, n, kl, ku, nrhs, ab, ldab, afb, ldafb, ipiv, equed, r, c, b, ldb, x, ldx,
        rcond, ferr, berr, work, iwork, info,
    )
}

pub unsafe fn slals0_(
    icompq: *const lapack_int,
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    nrhs: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    bx: *mut f32,
    ldbx: *const lapack_int,
    perm: *const lapack_int,
    givptr: *const lapack_int,
    givcol: *const lapack_int,
    ldgcol: *const lapack_int,
    givnum: *const f32,
    ldgnum: *const lapack_int,
    poles: *const f32,
    difl: *const f32,
    difr: *const f32,
    z: *const f32,
    k: *const lapack_int,
    c: *const f32,
    s: *const f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slals0_.unwrap()(
        icompq, nl, nr, sqre, nrhs, b, ldb, bx, ldbx, perm, givptr, givcol, ldgcol, givnum, ldgnum,
        poles, difl, difr, z, k, c, s, work, info,
    )
}

pub unsafe fn sggsvp_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    tola: *const f32,
    tolb: *const f32,
    k: *mut lapack_int,
    l: *mut lapack_int,
    u: *mut f32,
    ldu: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    iwork: *mut lapack_int,
    tau: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().sggsvp_.unwrap()(
        jobu, jobv, jobq, m, p, n, a, lda, b, ldb, tola, tolb, k, l, u, ldu, v, ldv, q, ldq, iwork,
        tau, work, info,
    )
}

pub unsafe fn sggsvd3_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    p: *const lapack_int,
    k: *mut lapack_int,
    l: *mut lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    alpha: *mut f32,
    beta: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sggsvd3_.unwrap()(
        jobu, jobv, jobq, m, n, p, k, l, a, lda, b, ldb, alpha, beta, u, ldu, v, ldv, q, ldq, work,
        lwork, iwork, info,
    )
}

pub unsafe fn zgbsvx_(
    fact: *const c_char,
    trans: *const c_char,
    n: *const lapack_int,
    kl: *const lapack_int,
    ku: *const lapack_int,
    nrhs: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    afb: *mut __LAPACK_double_complex,
    ldafb: *const lapack_int,
    ipiv: *mut lapack_int,
    equed: *mut c_char,
    r: *mut f64,
    c: *mut f64,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    rcond: *mut f64,
    ferr: *mut f64,
    berr: *mut f64,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zgbsvx_.unwrap()(
        fact, trans, n, kl, ku, nrhs, ab, ldab, afb, ldafb, ipiv, equed, r, c, b, ldb, x, ldx,
        rcond, ferr, berr, work, rwork, info,
    )
}

pub unsafe fn zlaqr5_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    kacc22: *const lapack_int,
    n: *const lapack_int,
    ktop: *const lapack_int,
    kbot: *const lapack_int,
    nshfts: *const lapack_int,
    s: *const __LAPACK_double_complex,
    h: *mut __LAPACK_double_complex,
    ldh: *const lapack_int,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    u: *mut __LAPACK_double_complex,
    ldu: *const lapack_int,
    nv: *const lapack_int,
    wv: *mut __LAPACK_double_complex,
    ldwv: *const lapack_int,
    nh: *const lapack_int,
    wh: *mut __LAPACK_double_complex,
    ldwh: *const lapack_int,
) {
    dyload_lib().zlaqr5_.unwrap()(
        wantt, wantz, kacc22, n, ktop, kbot, nshfts, s, h, ldh, iloz, ihiz, z, ldz, v, ldv, u, ldu,
        nv, wv, ldwv, nh, wh, ldwh,
    )
}

pub unsafe fn zlals0_(
    icompq: *const lapack_int,
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    nrhs: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    bx: *mut __LAPACK_double_complex,
    ldbx: *const lapack_int,
    perm: *const lapack_int,
    givptr: *const lapack_int,
    givcol: *const lapack_int,
    ldgcol: *const lapack_int,
    givnum: *const f64,
    ldgnum: *const lapack_int,
    poles: *const f64,
    difl: *const f64,
    difr: *const f64,
    z: *const f64,
    k: *const lapack_int,
    c: *const f64,
    s: *const f64,
    rwork: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().zlals0_.unwrap()(
        icompq, nl, nr, sqre, nrhs, b, ldb, bx, ldbx, perm, givptr, givcol, ldgcol, givnum, ldgnum,
        poles, difl, difr, z, k, c, s, rwork, info,
    )
}

pub unsafe fn ztgsen_(
    ijob: *const lapack_int,
    wantq: *const lapack_int,
    wantz: *const lapack_int,
    select: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    m: *mut lapack_int,
    pl: *mut f64,
    pr: *mut f64,
    dif: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztgsen_.unwrap()(
        ijob, wantq, wantz, select, n, a, lda, b, ldb, alpha, beta, q, ldq, z, ldz, m, pl, pr, dif,
        work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn zggsvd_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    p: *const lapack_int,
    k: *mut lapack_int,
    l: *mut lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    alpha: *mut f64,
    beta: *mut f64,
    u: *mut __LAPACK_double_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zggsvd_.unwrap()(
        jobu, jobv, jobq, m, n, p, k, l, a, lda, b, ldb, alpha, beta, u, ldu, v, ldv, q, ldq, work,
        rwork, iwork, info,
    )
}

pub unsafe fn zhbevx_2stage_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    kd: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    q: *const __LAPACK_double_complex,
    ldq: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhbevx_2stage_.unwrap()(
        jobz, range, uplo, n, kd, ab, ldab, q, ldq, vl, vu, il, iu, abstol, m, w, z, ldz, work,
        lwork, rwork, iwork, ifail, info,
    )
}

pub unsafe fn zhegvx_(
    itype: *const lapack_int,
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhegvx_.unwrap()(
        itype, jobz, range, uplo, n, a, lda, b, ldb, vl, vu, il, iu, abstol, m, w, z, ldz, work,
        lwork, rwork, iwork, ifail, info,
    )
}

pub unsafe fn claqr2_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ktop: *const lapack_int,
    kbot: *const lapack_int,
    nw: *const lapack_int,
    h: *mut __LAPACK_float_complex,
    ldh: *const lapack_int,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    ns: *mut lapack_int,
    nd: *mut lapack_int,
    sh: *mut __LAPACK_float_complex,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    nh: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    nv: *const lapack_int,
    wv: *mut __LAPACK_float_complex,
    ldwv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
) {
    dyload_lib().claqr2_.unwrap()(
        wantt, wantz, n, ktop, kbot, nw, h, ldh, iloz, ihiz, z, ldz, ns, nd, sh, v, ldv, nh, t,
        ldt, nv, wv, ldwv, work, lwork,
    )
}

pub unsafe fn claqr3_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ktop: *const lapack_int,
    kbot: *const lapack_int,
    nw: *const lapack_int,
    h: *mut __LAPACK_float_complex,
    ldh: *const lapack_int,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    ns: *mut lapack_int,
    nd: *mut lapack_int,
    sh: *mut __LAPACK_float_complex,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    nh: *const lapack_int,
    t: *mut __LAPACK_float_complex,
    ldt: *const lapack_int,
    nv: *const lapack_int,
    wv: *mut __LAPACK_float_complex,
    ldwv: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
) {
    dyload_lib().claqr3_.unwrap()(
        wantt, wantz, n, ktop, kbot, nw, h, ldh, iloz, ihiz, z, ldz, ns, nd, sh, v, ldv, nh, t,
        ldt, nv, wv, ldwv, work, lwork,
    )
}

pub unsafe fn claqz3_(
    ilschur: *const lapack_int,
    ilq: *const lapack_int,
    ilz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    nshifts: *const lapack_int,
    nblock_desired: *const lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    qc: *mut __LAPACK_float_complex,
    ldqc: *const lapack_int,
    zc: *mut __LAPACK_float_complex,
    ldzc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().claqz3_.unwrap()(
        ilschur,
        ilq,
        ilz,
        n,
        ilo,
        ihi,
        nshifts,
        nblock_desired,
        alpha,
        beta,
        a,
        lda,
        b,
        ldb,
        q,
        ldq,
        z,
        ldz,
        qc,
        ldqc,
        zc,
        ldzc,
        work,
        lwork,
        info,
    )
}

pub unsafe fn cggsvp_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    tola: *const f32,
    tolb: *const f32,
    k: *mut lapack_int,
    l: *mut lapack_int,
    u: *mut __LAPACK_float_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    iwork: *mut lapack_int,
    rwork: *mut f32,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().cggsvp_.unwrap()(
        jobu, jobv, jobq, m, p, n, a, lda, b, ldb, tola, tolb, k, l, u, ldu, v, ldv, q, ldq, iwork,
        rwork, tau, work, info,
    )
}

pub unsafe fn ctgsja_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    tola: *const f32,
    tolb: *const f32,
    alpha: *mut f32,
    beta: *mut f32,
    u: *mut __LAPACK_float_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    ncycle: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ctgsja_.unwrap()(
        jobu, jobv, jobq, m, p, n, k, l, a, lda, b, ldb, tola, tolb, alpha, beta, u, ldu, v, ldv,
        q, ldq, work, ncycle, info,
    )
}

pub unsafe fn cggsvd3_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    p: *const lapack_int,
    k: *mut lapack_int,
    l: *mut lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    alpha: *mut f32,
    beta: *mut f32,
    u: *mut __LAPACK_float_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cggsvd3_.unwrap()(
        jobu, jobv, jobq, m, n, p, k, l, a, lda, b, ldb, alpha, beta, u, ldu, v, ldv, q, ldq, work,
        lwork, rwork, iwork, info,
    )
}

pub unsafe fn clarrv_(
    n: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    d: *mut f32,
    l: *mut f32,
    pivmin: *const f32,
    isplit: *const lapack_int,
    m: *const lapack_int,
    dol: *const lapack_int,
    dou: *const lapack_int,
    minrgp: *const f32,
    rtol1: *mut f32,
    rtol2: *mut f32,
    w: *mut f32,
    werr: *mut f32,
    wgap: *mut f32,
    iblock: *const lapack_int,
    indexw: *const lapack_int,
    gers: *const f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clarrv_.unwrap()(
        n, vl, vu, d, l, pivmin, isplit, m, dol, dou, minrgp, rtol1, rtol2, w, werr, wgap, iblock,
        indexw, gers, z, ldz, isuppz, work, iwork, info,
    )
}

pub unsafe fn slarrd_(
    range: *const c_char,
    order: *const c_char,
    n: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    gers: *const f32,
    reltol: *const f32,
    d: *const f32,
    e: *const f32,
    e2: *const f32,
    pivmin: *const f32,
    nsplit: *const lapack_int,
    isplit: *const lapack_int,
    m: *mut lapack_int,
    w: *mut f32,
    werr: *mut f32,
    wl: *mut f32,
    wu: *mut f32,
    iblock: *mut lapack_int,
    indexw: *mut lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slarrd_.unwrap()(
        range, order, n, vl, vu, il, iu, gers, reltol, d, e, e2, pivmin, nsplit, isplit, m, w,
        werr, wl, wu, iblock, indexw, work, iwork, info,
    )
}

pub unsafe fn slarre_(
    range: *const c_char,
    n: *const lapack_int,
    vl: *mut f32,
    vu: *mut f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    d: *mut f32,
    e: *mut f32,
    e2: *mut f32,
    rtol1: *const f32,
    rtol2: *const f32,
    spltol: *const f32,
    nsplit: *mut lapack_int,
    isplit: *mut lapack_int,
    m: *mut lapack_int,
    w: *mut f32,
    werr: *mut f32,
    wgap: *mut f32,
    iblock: *mut lapack_int,
    indexw: *mut lapack_int,
    gers: *mut f32,
    pivmin: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slarre_.unwrap()(
        range, n, vl, vu, il, iu, d, e, e2, rtol1, rtol2, spltol, nsplit, isplit, m, w, werr, wgap,
        iblock, indexw, gers, pivmin, work, iwork, info,
    )
}

pub unsafe fn dlaqr5_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    kacc22: *const lapack_int,
    n: *const lapack_int,
    ktop: *const lapack_int,
    kbot: *const lapack_int,
    nshfts: *const lapack_int,
    sr: *mut f64,
    si: *mut f64,
    h: *mut f64,
    ldh: *const lapack_int,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    u: *mut f64,
    ldu: *const lapack_int,
    nv: *const lapack_int,
    wv: *mut f64,
    ldwv: *const lapack_int,
    nh: *const lapack_int,
    wh: *mut f64,
    ldwh: *const lapack_int,
) {
    dyload_lib().dlaqr5_.unwrap()(
        wantt, wantz, kacc22, n, ktop, kbot, nshfts, sr, si, h, ldh, iloz, ihiz, z, ldz, v, ldv, u,
        ldu, nv, wv, ldwv, nh, wh, ldwh,
    )
}

pub unsafe fn dtgsen_(
    ijob: *const lapack_int,
    wantq: *const lapack_int,
    wantz: *const lapack_int,
    select: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    q: *mut f64,
    ldq: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    m: *mut lapack_int,
    pl: *mut f64,
    pr: *mut f64,
    dif: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtgsen_.unwrap()(
        ijob, wantq, wantz, select, n, a, lda, b, ldb, alphar, alphai, beta, q, ldq, z, ldz, m, pl,
        pr, dif, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn dtgsja_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    tola: *const f64,
    tolb: *const f64,
    alpha: *mut f64,
    beta: *mut f64,
    u: *mut f64,
    ldu: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    work: *mut f64,
    ncycle: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dtgsja_.unwrap()(
        jobu, jobv, jobq, m, p, n, k, l, a, lda, b, ldb, tola, tolb, alpha, beta, u, ldu, v, ldv,
        q, ldq, work, ncycle, info,
    )
}

pub unsafe fn dggsvp3_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    tola: *const f64,
    tolb: *const f64,
    k: *mut lapack_int,
    l: *mut lapack_int,
    u: *mut f64,
    ldu: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    iwork: *mut lapack_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dggsvp3_.unwrap()(
        jobu, jobv, jobq, m, p, n, a, lda, b, ldb, tola, tolb, k, l, u, ldu, v, ldv, q, ldq, iwork,
        tau, work, lwork, info,
    )
}

pub unsafe fn dlarrd_(
    range: *const c_char,
    order: *const c_char,
    n: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    gers: *const f64,
    reltol: *const f64,
    d: *const f64,
    e: *const f64,
    e2: *const f64,
    pivmin: *const f64,
    nsplit: *const lapack_int,
    isplit: *const lapack_int,
    m: *mut lapack_int,
    w: *mut f64,
    werr: *mut f64,
    wl: *mut f64,
    wu: *mut f64,
    iblock: *mut lapack_int,
    indexw: *mut lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlarrd_.unwrap()(
        range, order, n, vl, vu, il, iu, gers, reltol, d, e, e2, pivmin, nsplit, isplit, m, w,
        werr, wl, wu, iblock, indexw, work, iwork, info,
    )
}

pub unsafe fn dlarre_(
    range: *const c_char,
    n: *const lapack_int,
    vl: *mut f64,
    vu: *mut f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    d: *mut f64,
    e: *mut f64,
    e2: *mut f64,
    rtol1: *const f64,
    rtol2: *const f64,
    spltol: *const f64,
    nsplit: *mut lapack_int,
    isplit: *mut lapack_int,
    m: *mut lapack_int,
    w: *mut f64,
    werr: *mut f64,
    wgap: *mut f64,
    iblock: *mut lapack_int,
    indexw: *mut lapack_int,
    gers: *mut f64,
    pivmin: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlarre_.unwrap()(
        range, n, vl, vu, il, iu, d, e, e2, rtol1, rtol2, spltol, nsplit, isplit, m, w, werr, wgap,
        iblock, indexw, gers, pivmin, work, iwork, info,
    )
}

pub unsafe fn dlarrv_(
    n: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    d: *mut f64,
    l: *mut f64,
    pivmin: *const f64,
    isplit: *const lapack_int,
    m: *const lapack_int,
    dol: *const lapack_int,
    dou: *const lapack_int,
    minrgp: *const f64,
    rtol1: *mut f64,
    rtol2: *mut f64,
    w: *mut f64,
    werr: *mut f64,
    wgap: *mut f64,
    iblock: *const lapack_int,
    indexw: *const lapack_int,
    gers: *const f64,
    z: *mut f64,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlarrv_.unwrap()(
        n, vl, vu, d, l, pivmin, isplit, m, dol, dou, minrgp, rtol1, rtol2, w, werr, wgap, iblock,
        indexw, gers, z, ldz, isuppz, work, iwork, info,
    )
}

pub unsafe fn dsbgvx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut f64,
    ldab: *const lapack_int,
    bb: *mut f64,
    ldbb: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dsbgvx_.unwrap()(
        jobz, range, uplo, n, ka, kb, ab, ldab, bb, ldbb, q, ldq, vl, vu, il, iu, abstol, m, w, z,
        ldz, work, iwork, ifail, info,
    )
}

pub unsafe fn slaqr5_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    kacc22: *const lapack_int,
    n: *const lapack_int,
    ktop: *const lapack_int,
    kbot: *const lapack_int,
    nshfts: *const lapack_int,
    sr: *mut f32,
    si: *mut f32,
    h: *mut f32,
    ldh: *const lapack_int,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    u: *mut f32,
    ldu: *const lapack_int,
    nv: *const lapack_int,
    wv: *mut f32,
    ldwv: *const lapack_int,
    nh: *const lapack_int,
    wh: *mut f32,
    ldwh: *const lapack_int,
) {
    dyload_lib().slaqr5_.unwrap()(
        wantt, wantz, kacc22, n, ktop, kbot, nshfts, sr, si, h, ldh, iloz, ihiz, z, ldz, v, ldv, u,
        ldu, nv, wv, ldwv, nh, wh, ldwh,
    )
}

pub unsafe fn stgsen_(
    ijob: *const lapack_int,
    wantq: *const lapack_int,
    wantz: *const lapack_int,
    select: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    q: *mut f32,
    ldq: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    m: *mut lapack_int,
    pl: *mut f32,
    pr: *mut f32,
    dif: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stgsen_.unwrap()(
        ijob, wantq, wantz, select, n, a, lda, b, ldb, alphar, alphai, beta, q, ldq, z, ldz, m, pl,
        pr, dif, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn stgsja_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    tola: *const f32,
    tolb: *const f32,
    alpha: *mut f32,
    beta: *mut f32,
    u: *mut f32,
    ldu: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    work: *mut f32,
    ncycle: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().stgsja_.unwrap()(
        jobu, jobv, jobq, m, p, n, k, l, a, lda, b, ldb, tola, tolb, alpha, beta, u, ldu, v, ldv,
        q, ldq, work, ncycle, info,
    )
}

pub unsafe fn sggsvp3_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    tola: *const f32,
    tolb: *const f32,
    k: *mut lapack_int,
    l: *mut lapack_int,
    u: *mut f32,
    ldu: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    iwork: *mut lapack_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sggsvp3_.unwrap()(
        jobu, jobv, jobq, m, p, n, a, lda, b, ldb, tola, tolb, k, l, u, ldu, v, ldv, q, ldq, iwork,
        tau, work, lwork, info,
    )
}

pub unsafe fn slarrv_(
    n: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    d: *mut f32,
    l: *mut f32,
    pivmin: *const f32,
    isplit: *const lapack_int,
    m: *const lapack_int,
    dol: *const lapack_int,
    dou: *const lapack_int,
    minrgp: *const f32,
    rtol1: *mut f32,
    rtol2: *mut f32,
    w: *mut f32,
    werr: *mut f32,
    wgap: *mut f32,
    iblock: *const lapack_int,
    indexw: *const lapack_int,
    gers: *const f32,
    z: *mut f32,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slarrv_.unwrap()(
        n, vl, vu, d, l, pivmin, isplit, m, dol, dou, minrgp, rtol1, rtol2, w, werr, wgap, iblock,
        indexw, gers, z, ldz, isuppz, work, iwork, info,
    )
}

pub unsafe fn ssbgvx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut f32,
    ldab: *const lapack_int,
    bb: *mut f32,
    ldbb: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    work: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ssbgvx_.unwrap()(
        jobz, range, uplo, n, ka, kb, ab, ldab, bb, ldbb, q, ldq, vl, vu, il, iu, abstol, m, w, z,
        ldz, work, iwork, ifail, info,
    )
}

pub unsafe fn zlaqr2_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ktop: *const lapack_int,
    kbot: *const lapack_int,
    nw: *const lapack_int,
    h: *mut __LAPACK_double_complex,
    ldh: *const lapack_int,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    ns: *mut lapack_int,
    nd: *mut lapack_int,
    sh: *mut __LAPACK_double_complex,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    nh: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    nv: *const lapack_int,
    wv: *mut __LAPACK_double_complex,
    ldwv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
) {
    dyload_lib().zlaqr2_.unwrap()(
        wantt, wantz, n, ktop, kbot, nw, h, ldh, iloz, ihiz, z, ldz, ns, nd, sh, v, ldv, nh, t,
        ldt, nv, wv, ldwv, work, lwork,
    )
}

pub unsafe fn zlaqr3_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ktop: *const lapack_int,
    kbot: *const lapack_int,
    nw: *const lapack_int,
    h: *mut __LAPACK_double_complex,
    ldh: *const lapack_int,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    ns: *mut lapack_int,
    nd: *mut lapack_int,
    sh: *mut __LAPACK_double_complex,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    nh: *const lapack_int,
    t: *mut __LAPACK_double_complex,
    ldt: *const lapack_int,
    nv: *const lapack_int,
    wv: *mut __LAPACK_double_complex,
    ldwv: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
) {
    dyload_lib().zlaqr3_.unwrap()(
        wantt, wantz, n, ktop, kbot, nw, h, ldh, iloz, ihiz, z, ldz, ns, nd, sh, v, ldv, nh, t,
        ldt, nv, wv, ldwv, work, lwork,
    )
}

pub unsafe fn zlaqz3_(
    ilschur: *const lapack_int,
    ilq: *const lapack_int,
    ilz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    nshifts: *const lapack_int,
    nblock_desired: *const lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    qc: *mut __LAPACK_double_complex,
    ldqc: *const lapack_int,
    zc: *mut __LAPACK_double_complex,
    ldzc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlaqz3_.unwrap()(
        ilschur,
        ilq,
        ilz,
        n,
        ilo,
        ihi,
        nshifts,
        nblock_desired,
        alpha,
        beta,
        a,
        lda,
        b,
        ldb,
        q,
        ldq,
        z,
        ldz,
        qc,
        ldqc,
        zc,
        ldzc,
        work,
        lwork,
        info,
    )
}

pub unsafe fn zggsvp_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    tola: *const f64,
    tolb: *const f64,
    k: *mut lapack_int,
    l: *mut lapack_int,
    u: *mut __LAPACK_double_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    iwork: *mut lapack_int,
    rwork: *mut f64,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zggsvp_.unwrap()(
        jobu, jobv, jobq, m, p, n, a, lda, b, ldb, tola, tolb, k, l, u, ldu, v, ldv, q, ldq, iwork,
        rwork, tau, work, info,
    )
}

pub unsafe fn ztgsja_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    k: *const lapack_int,
    l: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    tola: *const f64,
    tolb: *const f64,
    alpha: *mut f64,
    beta: *mut f64,
    u: *mut __LAPACK_double_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    ncycle: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().ztgsja_.unwrap()(
        jobu, jobv, jobq, m, p, n, k, l, a, lda, b, ldb, tola, tolb, alpha, beta, u, ldu, v, ldv,
        q, ldq, work, ncycle, info,
    )
}

pub unsafe fn zggsvd3_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    n: *const lapack_int,
    p: *const lapack_int,
    k: *mut lapack_int,
    l: *mut lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    alpha: *mut f64,
    beta: *mut f64,
    u: *mut __LAPACK_double_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zggsvd3_.unwrap()(
        jobu, jobv, jobq, m, n, p, k, l, a, lda, b, ldb, alpha, beta, u, ldu, v, ldv, q, ldq, work,
        lwork, rwork, iwork, info,
    )
}

pub unsafe fn zlarrv_(
    n: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    d: *mut f64,
    l: *mut f64,
    pivmin: *const f64,
    isplit: *const lapack_int,
    m: *const lapack_int,
    dol: *const lapack_int,
    dou: *const lapack_int,
    minrgp: *const f64,
    rtol1: *mut f64,
    rtol2: *mut f64,
    w: *mut f64,
    werr: *mut f64,
    wgap: *mut f64,
    iblock: *const lapack_int,
    indexw: *const lapack_int,
    gers: *const f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    isuppz: *mut lapack_int,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlarrv_.unwrap()(
        n, vl, vu, d, l, pivmin, isplit, m, dol, dou, minrgp, rtol1, rtol2, w, werr, wgap, iblock,
        indexw, gers, z, ldz, isuppz, work, iwork, info,
    )
}

pub unsafe fn clalsa_(
    icompq: *const lapack_int,
    smlsiz: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    bx: *mut __LAPACK_float_complex,
    ldbx: *const lapack_int,
    u: *const f32,
    ldu: *const lapack_int,
    vt: *const f32,
    k: *const lapack_int,
    difl: *const f32,
    difr: *const f32,
    z: *const f32,
    poles: *const f32,
    givptr: *const lapack_int,
    givcol: *const lapack_int,
    ldgcol: *const lapack_int,
    perm: *const lapack_int,
    givnum: *const f32,
    c: *const f32,
    s: *const f32,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().clalsa_.unwrap()(
        icompq, smlsiz, n, nrhs, b, ldb, bx, ldbx, u, ldu, vt, k, difl, difr, z, poles, givptr,
        givcol, ldgcol, perm, givnum, c, s, rwork, iwork, info,
    )
}

pub unsafe fn slasd6_(
    icompq: *const lapack_int,
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    d: *mut f32,
    vf: *mut f32,
    vl: *mut f32,
    alpha: *mut f32,
    beta: *mut f32,
    idxq: *mut lapack_int,
    perm: *mut lapack_int,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    ldgcol: *const lapack_int,
    givnum: *mut f32,
    ldgnum: *const lapack_int,
    poles: *mut f32,
    difl: *mut f32,
    difr: *mut f32,
    z: *mut f32,
    k: *mut lapack_int,
    c: *mut f32,
    s: *mut f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slasd6_.unwrap()(
        icompq, nl, nr, sqre, d, vf, vl, alpha, beta, idxq, perm, givptr, givcol, ldgcol, givnum,
        ldgnum, poles, difl, difr, z, k, c, s, work, iwork, info,
    )
}

pub unsafe fn cggesx_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    sort: *const c_char,
    selctg: __LAPACK_cgges_func_ptr,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    sdim: *mut lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    vsl: *mut __LAPACK_float_complex,
    ldvsl: *const lapack_int,
    vsr: *mut __LAPACK_float_complex,
    ldvsr: *const lapack_int,
    rconde: *mut f32,
    rcondv: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cggesx_.unwrap()(
        jobvsl, jobvsr, sort, selctg, sense, n, a, lda, b, ldb, sdim, alpha, beta, vsl, ldvsl, vsr,
        ldvsr, rconde, rcondv, work, lwork, rwork, iwork, liwork, bwork, info,
    )
}

pub unsafe fn cggsvp3_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    tola: *const f32,
    tolb: *const f32,
    k: *mut lapack_int,
    l: *mut lapack_int,
    u: *mut __LAPACK_float_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    iwork: *mut lapack_int,
    rwork: *mut f32,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cggsvp3_.unwrap()(
        jobu, jobv, jobq, m, p, n, a, lda, b, ldb, tola, tolb, k, l, u, ldu, v, ldv, q, ldq, iwork,
        rwork, tau, work, lwork, info,
    )
}

pub unsafe fn chbgvx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut __LAPACK_float_complex,
    ldab: *const lapack_int,
    bb: *mut __LAPACK_float_complex,
    ldbb: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    vl: *const f32,
    vu: *const f32,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f32,
    m: *mut lapack_int,
    w: *mut f32,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().chbgvx_.unwrap()(
        jobz, range, uplo, n, ka, kb, ab, ldab, bb, ldbb, q, ldq, vl, vu, il, iu, abstol, m, w, z,
        ldz, work, rwork, iwork, ifail, info,
    )
}

pub unsafe fn dlasd6_(
    icompq: *const lapack_int,
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    d: *mut f64,
    vf: *mut f64,
    vl: *mut f64,
    alpha: *mut f64,
    beta: *mut f64,
    idxq: *mut lapack_int,
    perm: *mut lapack_int,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    ldgcol: *const lapack_int,
    givnum: *mut f64,
    ldgnum: *const lapack_int,
    poles: *mut f64,
    difl: *mut f64,
    difr: *mut f64,
    z: *mut f64,
    k: *mut lapack_int,
    c: *mut f64,
    s: *mut f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlasd6_.unwrap()(
        icompq, nl, nr, sqre, d, vf, vl, alpha, beta, idxq, perm, givptr, givcol, ldgcol, givnum,
        ldgnum, poles, difl, difr, z, k, c, s, work, iwork, info,
    )
}

pub unsafe fn dlaqr2_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ktop: *const lapack_int,
    kbot: *const lapack_int,
    nw: *const lapack_int,
    h: *mut f64,
    ldh: *const lapack_int,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    ns: *mut lapack_int,
    nd: *mut lapack_int,
    sr: *mut f64,
    si: *mut f64,
    v: *mut f64,
    ldv: *const lapack_int,
    nh: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    nv: *const lapack_int,
    wv: *mut f64,
    ldwv: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
) {
    dyload_lib().dlaqr2_.unwrap()(
        wantt, wantz, n, ktop, kbot, nw, h, ldh, iloz, ihiz, z, ldz, ns, nd, sr, si, v, ldv, nh, t,
        ldt, nv, wv, ldwv, work, lwork,
    )
}

pub unsafe fn dlaqr3_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ktop: *const lapack_int,
    kbot: *const lapack_int,
    nw: *const lapack_int,
    h: *mut f64,
    ldh: *const lapack_int,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    ns: *mut lapack_int,
    nd: *mut lapack_int,
    sr: *mut f64,
    si: *mut f64,
    v: *mut f64,
    ldv: *const lapack_int,
    nh: *const lapack_int,
    t: *mut f64,
    ldt: *const lapack_int,
    nv: *const lapack_int,
    wv: *mut f64,
    ldwv: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
) {
    dyload_lib().dlaqr3_.unwrap()(
        wantt, wantz, n, ktop, kbot, nw, h, ldh, iloz, ihiz, z, ldz, ns, nd, sr, si, v, ldv, nh, t,
        ldt, nv, wv, ldwv, work, lwork,
    )
}

pub unsafe fn dlalsa_(
    icompq: *const lapack_int,
    smlsiz: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    bx: *mut f64,
    ldbx: *const lapack_int,
    u: *const f64,
    ldu: *const lapack_int,
    vt: *const f64,
    k: *const lapack_int,
    difl: *const f64,
    difr: *const f64,
    z: *const f64,
    poles: *const f64,
    givptr: *const lapack_int,
    givcol: *const lapack_int,
    ldgcol: *const lapack_int,
    perm: *const lapack_int,
    givnum: *const f64,
    c: *const f64,
    s: *const f64,
    work: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlalsa_.unwrap()(
        icompq, smlsiz, n, nrhs, b, ldb, bx, ldbx, u, ldu, vt, k, difl, difr, z, poles, givptr,
        givcol, ldgcol, perm, givnum, c, s, work, iwork, info,
    )
}

pub unsafe fn dlaqz4_(
    ilschur: *const lapack_int,
    ilq: *const lapack_int,
    ilz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    nshifts: *const lapack_int,
    nblock_desired: *const lapack_int,
    sr: *mut f64,
    si: *mut f64,
    ss: *mut f64,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    qc: *mut f64,
    ldqc: *const lapack_int,
    zc: *mut f64,
    ldzc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaqz4_.unwrap()(
        ilschur,
        ilq,
        ilz,
        n,
        ilo,
        ihi,
        nshifts,
        nblock_desired,
        sr,
        si,
        ss,
        a,
        lda,
        b,
        ldb,
        q,
        ldq,
        z,
        ldz,
        qc,
        ldqc,
        zc,
        ldzc,
        work,
        lwork,
        info,
    )
}

pub unsafe fn dggesx_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    sort: *const c_char,
    selctg: __LAPACK_dgges_func_ptr,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    sdim: *mut lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    vsl: *mut f64,
    ldvsl: *const lapack_int,
    vsr: *mut f64,
    ldvsr: *const lapack_int,
    rconde: *mut f64,
    rcondv: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dggesx_.unwrap()(
        jobvsl, jobvsr, sort, selctg, sense, n, a, lda, b, ldb, sdim, alphar, alphai, beta, vsl,
        ldvsl, vsr, ldvsr, rconde, rcondv, work, lwork, iwork, liwork, bwork, info,
    )
}

pub unsafe fn slaqr2_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ktop: *const lapack_int,
    kbot: *const lapack_int,
    nw: *const lapack_int,
    h: *mut f32,
    ldh: *const lapack_int,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    ns: *mut lapack_int,
    nd: *mut lapack_int,
    sr: *mut f32,
    si: *mut f32,
    v: *mut f32,
    ldv: *const lapack_int,
    nh: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    nv: *const lapack_int,
    wv: *mut f32,
    ldwv: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
) {
    dyload_lib().slaqr2_.unwrap()(
        wantt, wantz, n, ktop, kbot, nw, h, ldh, iloz, ihiz, z, ldz, ns, nd, sr, si, v, ldv, nh, t,
        ldt, nv, wv, ldwv, work, lwork,
    )
}

pub unsafe fn slaqr3_(
    wantt: *const lapack_int,
    wantz: *const lapack_int,
    n: *const lapack_int,
    ktop: *const lapack_int,
    kbot: *const lapack_int,
    nw: *const lapack_int,
    h: *mut f32,
    ldh: *const lapack_int,
    iloz: *const lapack_int,
    ihiz: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    ns: *mut lapack_int,
    nd: *mut lapack_int,
    sr: *mut f32,
    si: *mut f32,
    v: *mut f32,
    ldv: *const lapack_int,
    nh: *const lapack_int,
    t: *mut f32,
    ldt: *const lapack_int,
    nv: *const lapack_int,
    wv: *mut f32,
    ldwv: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
) {
    dyload_lib().slaqr3_.unwrap()(
        wantt, wantz, n, ktop, kbot, nw, h, ldh, iloz, ihiz, z, ldz, ns, nd, sr, si, v, ldv, nh, t,
        ldt, nv, wv, ldwv, work, lwork,
    )
}

pub unsafe fn slalsa_(
    icompq: *const lapack_int,
    smlsiz: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    bx: *mut f32,
    ldbx: *const lapack_int,
    u: *const f32,
    ldu: *const lapack_int,
    vt: *const f32,
    k: *const lapack_int,
    difl: *const f32,
    difr: *const f32,
    z: *const f32,
    poles: *const f32,
    givptr: *const lapack_int,
    givcol: *const lapack_int,
    ldgcol: *const lapack_int,
    perm: *const lapack_int,
    givnum: *const f32,
    c: *const f32,
    s: *const f32,
    work: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slalsa_.unwrap()(
        icompq, smlsiz, n, nrhs, b, ldb, bx, ldbx, u, ldu, vt, k, difl, difr, z, poles, givptr,
        givcol, ldgcol, perm, givnum, c, s, work, iwork, info,
    )
}

pub unsafe fn slaqz4_(
    ilschur: *const lapack_int,
    ilq: *const lapack_int,
    ilz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    nshifts: *const lapack_int,
    nblock_desired: *const lapack_int,
    sr: *mut f32,
    si: *mut f32,
    ss: *mut f32,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    qc: *mut f32,
    ldqc: *const lapack_int,
    zc: *mut f32,
    ldzc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaqz4_.unwrap()(
        ilschur,
        ilq,
        ilz,
        n,
        ilo,
        ihi,
        nshifts,
        nblock_desired,
        sr,
        si,
        ss,
        a,
        lda,
        b,
        ldb,
        q,
        ldq,
        z,
        ldz,
        qc,
        ldqc,
        zc,
        ldzc,
        work,
        lwork,
        info,
    )
}

pub unsafe fn sggesx_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    sort: *const c_char,
    selctg: __LAPACK_sgges_func_ptr,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    sdim: *mut lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    vsl: *mut f32,
    ldvsl: *const lapack_int,
    vsr: *mut f32,
    ldvsr: *const lapack_int,
    rconde: *mut f32,
    rcondv: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sggesx_.unwrap()(
        jobvsl, jobvsr, sort, selctg, sense, n, a, lda, b, ldb, sdim, alphar, alphai, beta, vsl,
        ldvsl, vsr, ldvsr, rconde, rcondv, work, lwork, iwork, liwork, bwork, info,
    )
}

pub unsafe fn zlalsa_(
    icompq: *const lapack_int,
    smlsiz: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    bx: *mut __LAPACK_double_complex,
    ldbx: *const lapack_int,
    u: *const f64,
    ldu: *const lapack_int,
    vt: *const f64,
    k: *const lapack_int,
    difl: *const f64,
    difr: *const f64,
    z: *const f64,
    poles: *const f64,
    givptr: *const lapack_int,
    givcol: *const lapack_int,
    ldgcol: *const lapack_int,
    perm: *const lapack_int,
    givnum: *const f64,
    c: *const f64,
    s: *const f64,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlalsa_.unwrap()(
        icompq, smlsiz, n, nrhs, b, ldb, bx, ldbx, u, ldu, vt, k, difl, difr, z, poles, givptr,
        givcol, ldgcol, perm, givnum, c, s, rwork, iwork, info,
    )
}

pub unsafe fn zggesx_(
    jobvsl: *const c_char,
    jobvsr: *const c_char,
    sort: *const c_char,
    selctg: __LAPACK_zgges_func_ptr,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    sdim: *mut lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    vsl: *mut __LAPACK_double_complex,
    ldvsl: *const lapack_int,
    vsr: *mut __LAPACK_double_complex,
    ldvsr: *const lapack_int,
    rconde: *mut f64,
    rcondv: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zggesx_.unwrap()(
        jobvsl, jobvsr, sort, selctg, sense, n, a, lda, b, ldb, sdim, alpha, beta, vsl, ldvsl, vsr,
        ldvsr, rconde, rcondv, work, lwork, rwork, iwork, liwork, bwork, info,
    )
}

pub unsafe fn zggsvp3_(
    jobu: *const c_char,
    jobv: *const c_char,
    jobq: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    tola: *const f64,
    tolb: *const f64,
    k: *mut lapack_int,
    l: *mut lapack_int,
    u: *mut __LAPACK_double_complex,
    ldu: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    iwork: *mut lapack_int,
    rwork: *mut f64,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zggsvp3_.unwrap()(
        jobu, jobv, jobq, m, p, n, a, lda, b, ldb, tola, tolb, k, l, u, ldu, v, ldv, q, ldq, iwork,
        rwork, tau, work, lwork, info,
    )
}

pub unsafe fn zhbgvx_(
    jobz: *const c_char,
    range: *const c_char,
    uplo: *const c_char,
    n: *const lapack_int,
    ka: *const lapack_int,
    kb: *const lapack_int,
    ab: *mut __LAPACK_double_complex,
    ldab: *const lapack_int,
    bb: *mut __LAPACK_double_complex,
    ldbb: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    vl: *const f64,
    vu: *const f64,
    il: *const lapack_int,
    iu: *const lapack_int,
    abstol: *const f64,
    m: *mut lapack_int,
    w: *mut f64,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    ifail: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zhbgvx_.unwrap()(
        jobz, range, uplo, n, ka, kb, ab, ldab, bb, ldbb, q, ldq, vl, vu, il, iu, abstol, m, w, z,
        ldz, work, rwork, iwork, ifail, info,
    )
}

pub unsafe fn slasd7_(
    icompq: *const lapack_int,
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    k: *mut lapack_int,
    d: *mut f32,
    z: *mut f32,
    zw: *mut f32,
    vf: *mut f32,
    vfw: *mut f32,
    vl: *mut f32,
    vlw: *mut f32,
    alpha: *const f32,
    beta: *const f32,
    dsigma: *mut f32,
    idx: *mut lapack_int,
    idxp: *mut lapack_int,
    idxq: *mut lapack_int,
    perm: *mut lapack_int,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    ldgcol: *const lapack_int,
    givnum: *mut f32,
    ldgnum: *const lapack_int,
    c: *mut f32,
    s: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slasd7_.unwrap()(
        icompq, nl, nr, sqre, k, d, z, zw, vf, vfw, vl, vlw, alpha, beta, dsigma, idx, idxp, idxq,
        perm, givptr, givcol, ldgcol, givnum, ldgnum, c, s, info,
    )
}

pub unsafe fn dlasd7_(
    icompq: *const lapack_int,
    nl: *const lapack_int,
    nr: *const lapack_int,
    sqre: *const lapack_int,
    k: *mut lapack_int,
    d: *mut f64,
    z: *mut f64,
    zw: *mut f64,
    vf: *mut f64,
    vfw: *mut f64,
    vl: *mut f64,
    vlw: *mut f64,
    alpha: *const f64,
    beta: *const f64,
    dsigma: *mut f64,
    idx: *mut lapack_int,
    idxp: *mut lapack_int,
    idxq: *mut lapack_int,
    perm: *mut lapack_int,
    givptr: *mut lapack_int,
    givcol: *mut lapack_int,
    ldgcol: *const lapack_int,
    givnum: *mut f64,
    ldgnum: *const lapack_int,
    c: *mut f64,
    s: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlasd7_.unwrap()(
        icompq, nl, nr, sqre, k, d, z, zw, vf, vfw, vl, vlw, alpha, beta, dsigma, idx, idxp, idxq,
        perm, givptr, givcol, ldgcol, givnum, ldgnum, c, s, info,
    )
}

pub unsafe fn claqz2_(
    ilschur: *const lapack_int,
    ilq: *const lapack_int,
    ilz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    nw: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    q: *mut __LAPACK_float_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_float_complex,
    ldz: *const lapack_int,
    ns: *mut lapack_int,
    nd: *mut lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    qc: *mut __LAPACK_float_complex,
    ldqc: *const lapack_int,
    zc: *mut __LAPACK_float_complex,
    ldzc: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    rec: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().claqz2_.unwrap()(
        ilschur, ilq, ilz, n, ilo, ihi, nw, a, lda, b, ldb, q, ldq, z, ldz, ns, nd, alpha, beta,
        qc, ldqc, zc, ldzc, work, lwork, rwork, rec, info,
    )
}

pub unsafe fn dlaqz3_(
    ilschur: *const lapack_int,
    ilq: *const lapack_int,
    ilz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    nw: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    q: *mut f64,
    ldq: *const lapack_int,
    z: *mut f64,
    ldz: *const lapack_int,
    ns: *mut lapack_int,
    nd: *mut lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    qc: *mut f64,
    ldqc: *const lapack_int,
    zc: *mut f64,
    ldzc: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    rec: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaqz3_.unwrap()(
        ilschur, ilq, ilz, n, ilo, ihi, nw, a, lda, b, ldb, q, ldq, z, ldz, ns, nd, alphar, alphai,
        beta, qc, ldqc, zc, ldzc, work, lwork, rec, info,
    )
}

pub unsafe fn slaqz3_(
    ilschur: *const lapack_int,
    ilq: *const lapack_int,
    ilz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    nw: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    q: *mut f32,
    ldq: *const lapack_int,
    z: *mut f32,
    ldz: *const lapack_int,
    ns: *mut lapack_int,
    nd: *mut lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    qc: *mut f32,
    ldqc: *const lapack_int,
    zc: *mut f32,
    ldzc: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    rec: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaqz3_.unwrap()(
        ilschur, ilq, ilz, n, ilo, ihi, nw, a, lda, b, ldb, q, ldq, z, ldz, ns, nd, alphar, alphai,
        beta, qc, ldqc, zc, ldzc, work, lwork, rec, info,
    )
}

pub unsafe fn zlaqz2_(
    ilschur: *const lapack_int,
    ilq: *const lapack_int,
    ilz: *const lapack_int,
    n: *const lapack_int,
    ilo: *const lapack_int,
    ihi: *const lapack_int,
    nw: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    q: *mut __LAPACK_double_complex,
    ldq: *const lapack_int,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    ns: *mut lapack_int,
    nd: *mut lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    qc: *mut __LAPACK_double_complex,
    ldqc: *const lapack_int,
    zc: *mut __LAPACK_double_complex,
    ldzc: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    rec: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlaqz2_.unwrap()(
        ilschur, ilq, ilz, n, ilo, ihi, nw, a, lda, b, ldb, q, ldq, z, ldz, ns, nd, alpha, beta,
        qc, ldqc, zc, ldzc, work, lwork, rwork, rec, info,
    )
}

pub unsafe fn cbbcsd_(
    jobu1: *const c_char,
    jobu2: *const c_char,
    jobv1t: *const c_char,
    jobv2t: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    theta: *mut f32,
    phi: *mut f32,
    u1: *mut __LAPACK_float_complex,
    ldu1: *const lapack_int,
    u2: *mut __LAPACK_float_complex,
    ldu2: *const lapack_int,
    v1t: *mut __LAPACK_float_complex,
    ldv1t: *const lapack_int,
    v2t: *mut __LAPACK_float_complex,
    ldv2t: *const lapack_int,
    b11d: *mut f32,
    b11e: *mut f32,
    b12d: *mut f32,
    b12e: *mut f32,
    b21d: *mut f32,
    b21e: *mut f32,
    b22d: *mut f32,
    b22e: *mut f32,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cbbcsd_.unwrap()(
        jobu1, jobu2, jobv1t, jobv2t, trans, m, p, q, theta, phi, u1, ldu1, u2, ldu2, v1t, ldv1t,
        v2t, ldv2t, b11d, b11e, b12d, b12e, b21d, b21e, b22d, b22e, rwork, lrwork, info,
    )
}

pub unsafe fn cggevx_(
    balanc: *const c_char,
    jobvl: *const c_char,
    jobvr: *const c_char,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_float_complex,
    beta: *mut __LAPACK_float_complex,
    vl: *mut __LAPACK_float_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_float_complex,
    ldvr: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    lscale: *mut f32,
    rscale: *mut f32,
    abnrm: *mut f32,
    bbnrm: *mut f32,
    rconde: *mut f32,
    rcondv: *mut f32,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cggevx_.unwrap()(
        balanc, jobvl, jobvr, sense, n, a, lda, b, ldb, alpha, beta, vl, ldvl, vr, ldvr, ilo, ihi,
        lscale, rscale, abnrm, bbnrm, rconde, rcondv, work, lwork, rwork, iwork, bwork, info,
    )
}

pub unsafe fn dbbcsd_(
    jobu1: *const c_char,
    jobu2: *const c_char,
    jobv1t: *const c_char,
    jobv2t: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    theta: *mut f64,
    phi: *mut f64,
    u1: *mut f64,
    ldu1: *const lapack_int,
    u2: *mut f64,
    ldu2: *const lapack_int,
    v1t: *mut f64,
    ldv1t: *const lapack_int,
    v2t: *mut f64,
    ldv2t: *const lapack_int,
    b11d: *mut f64,
    b11e: *mut f64,
    b12d: *mut f64,
    b12e: *mut f64,
    b21d: *mut f64,
    b21e: *mut f64,
    b22d: *mut f64,
    b22e: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dbbcsd_.unwrap()(
        jobu1, jobu2, jobv1t, jobv2t, trans, m, p, q, theta, phi, u1, ldu1, u2, ldu2, v1t, ldv1t,
        v2t, ldv2t, b11d, b11e, b12d, b12e, b21d, b21e, b22d, b22e, work, lwork, info,
    )
}

pub unsafe fn dggevx_(
    balanc: *const c_char,
    jobvl: *const c_char,
    jobvr: *const c_char,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut f64,
    lda: *const lapack_int,
    b: *mut f64,
    ldb: *const lapack_int,
    alphar: *mut f64,
    alphai: *mut f64,
    beta: *mut f64,
    vl: *mut f64,
    ldvl: *const lapack_int,
    vr: *mut f64,
    ldvr: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    lscale: *mut f64,
    rscale: *mut f64,
    abnrm: *mut f64,
    bbnrm: *mut f64,
    rconde: *mut f64,
    rcondv: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dggevx_.unwrap()(
        balanc, jobvl, jobvr, sense, n, a, lda, b, ldb, alphar, alphai, beta, vl, ldvl, vr, ldvr,
        ilo, ihi, lscale, rscale, abnrm, bbnrm, rconde, rcondv, work, lwork, iwork, bwork, info,
    )
}

pub unsafe fn sbbcsd_(
    jobu1: *const c_char,
    jobu2: *const c_char,
    jobv1t: *const c_char,
    jobv2t: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    theta: *mut f32,
    phi: *mut f32,
    u1: *mut f32,
    ldu1: *const lapack_int,
    u2: *mut f32,
    ldu2: *const lapack_int,
    v1t: *mut f32,
    ldv1t: *const lapack_int,
    v2t: *mut f32,
    ldv2t: *const lapack_int,
    b11d: *mut f32,
    b11e: *mut f32,
    b12d: *mut f32,
    b12e: *mut f32,
    b21d: *mut f32,
    b21e: *mut f32,
    b22d: *mut f32,
    b22e: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sbbcsd_.unwrap()(
        jobu1, jobu2, jobv1t, jobv2t, trans, m, p, q, theta, phi, u1, ldu1, u2, ldu2, v1t, ldv1t,
        v2t, ldv2t, b11d, b11e, b12d, b12e, b21d, b21e, b22d, b22e, work, lwork, info,
    )
}

pub unsafe fn sggevx_(
    balanc: *const c_char,
    jobvl: *const c_char,
    jobvr: *const c_char,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut f32,
    lda: *const lapack_int,
    b: *mut f32,
    ldb: *const lapack_int,
    alphar: *mut f32,
    alphai: *mut f32,
    beta: *mut f32,
    vl: *mut f32,
    ldvl: *const lapack_int,
    vr: *mut f32,
    ldvr: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    lscale: *mut f32,
    rscale: *mut f32,
    abnrm: *mut f32,
    bbnrm: *mut f32,
    rconde: *mut f32,
    rcondv: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sggevx_.unwrap()(
        balanc, jobvl, jobvr, sense, n, a, lda, b, ldb, alphar, alphai, beta, vl, ldvl, vr, ldvr,
        ilo, ihi, lscale, rscale, abnrm, bbnrm, rconde, rcondv, work, lwork, iwork, bwork, info,
    )
}

pub unsafe fn zbbcsd_(
    jobu1: *const c_char,
    jobu2: *const c_char,
    jobv1t: *const c_char,
    jobv2t: *const c_char,
    trans: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    theta: *mut f64,
    phi: *mut f64,
    u1: *mut __LAPACK_double_complex,
    ldu1: *const lapack_int,
    u2: *mut __LAPACK_double_complex,
    ldu2: *const lapack_int,
    v1t: *mut __LAPACK_double_complex,
    ldv1t: *const lapack_int,
    v2t: *mut __LAPACK_double_complex,
    ldv2t: *const lapack_int,
    b11d: *mut f64,
    b11e: *mut f64,
    b12d: *mut f64,
    b12e: *mut f64,
    b21d: *mut f64,
    b21e: *mut f64,
    b22d: *mut f64,
    b22e: *mut f64,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zbbcsd_.unwrap()(
        jobu1, jobu2, jobv1t, jobv2t, trans, m, p, q, theta, phi, u1, ldu1, u2, ldu2, v1t, ldv1t,
        v2t, ldv2t, b11d, b11e, b12d, b12e, b21d, b21e, b22d, b22e, rwork, lrwork, info,
    )
}

pub unsafe fn zggevx_(
    balanc: *const c_char,
    jobvl: *const c_char,
    jobvr: *const c_char,
    sense: *const c_char,
    n: *const lapack_int,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    alpha: *mut __LAPACK_double_complex,
    beta: *mut __LAPACK_double_complex,
    vl: *mut __LAPACK_double_complex,
    ldvl: *const lapack_int,
    vr: *mut __LAPACK_double_complex,
    ldvr: *const lapack_int,
    ilo: *mut lapack_int,
    ihi: *mut lapack_int,
    lscale: *mut f64,
    rscale: *mut f64,
    abnrm: *mut f64,
    bbnrm: *mut f64,
    rconde: *mut f64,
    rcondv: *mut f64,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    bwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zggevx_.unwrap()(
        balanc, jobvl, jobvr, sense, n, a, lda, b, ldb, alpha, beta, vl, ldvl, vr, ldvr, ilo, ihi,
        lscale, rscale, abnrm, bbnrm, rconde, rcondv, work, lwork, rwork, iwork, bwork, info,
    )
}

pub unsafe fn dorcsd_(
    jobu1: *const c_char,
    jobu2: *const c_char,
    jobv1t: *const c_char,
    jobv2t: *const c_char,
    trans: *const c_char,
    signs: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f64,
    ldx11: *const lapack_int,
    x12: *mut f64,
    ldx12: *const lapack_int,
    x21: *mut f64,
    ldx21: *const lapack_int,
    x22: *mut f64,
    ldx22: *const lapack_int,
    theta: *mut f64,
    u1: *mut f64,
    ldu1: *const lapack_int,
    u2: *mut f64,
    ldu2: *const lapack_int,
    v1t: *mut f64,
    ldv1t: *const lapack_int,
    v2t: *mut f64,
    ldv2t: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dorcsd_.unwrap()(
        jobu1, jobu2, jobv1t, jobv2t, trans, signs, m, p, q, x11, ldx11, x12, ldx12, x21, ldx21,
        x22, ldx22, theta, u1, ldu1, u2, ldu2, v1t, ldv1t, v2t, ldv2t, work, lwork, iwork, info,
    )
}

pub unsafe fn sorcsd_(
    jobu1: *const c_char,
    jobu2: *const c_char,
    jobv1t: *const c_char,
    jobv2t: *const c_char,
    trans: *const c_char,
    signs: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut f32,
    ldx11: *const lapack_int,
    x12: *mut f32,
    ldx12: *const lapack_int,
    x21: *mut f32,
    ldx21: *const lapack_int,
    x22: *mut f32,
    ldx22: *const lapack_int,
    theta: *mut f32,
    u1: *mut f32,
    ldu1: *const lapack_int,
    u2: *mut f32,
    ldu2: *const lapack_int,
    v1t: *mut f32,
    ldv1t: *const lapack_int,
    v2t: *mut f32,
    ldv2t: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sorcsd_.unwrap()(
        jobu1, jobu2, jobv1t, jobv2t, trans, signs, m, p, q, x11, ldx11, x12, ldx12, x21, ldx21,
        x22, ldx22, theta, u1, ldu1, u2, ldu2, v1t, ldv1t, v2t, ldv2t, work, lwork, iwork, info,
    )
}

pub unsafe fn cuncsd_(
    jobu1: *const c_char,
    jobu2: *const c_char,
    jobv1t: *const c_char,
    jobv2t: *const c_char,
    trans: *const c_char,
    signs: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_float_complex,
    ldx11: *const lapack_int,
    x12: *mut __LAPACK_float_complex,
    ldx12: *const lapack_int,
    x21: *mut __LAPACK_float_complex,
    ldx21: *const lapack_int,
    x22: *mut __LAPACK_float_complex,
    ldx22: *const lapack_int,
    theta: *mut f32,
    u1: *mut __LAPACK_float_complex,
    ldu1: *const lapack_int,
    u2: *mut __LAPACK_float_complex,
    ldu2: *const lapack_int,
    v1t: *mut __LAPACK_float_complex,
    ldv1t: *const lapack_int,
    v2t: *mut __LAPACK_float_complex,
    ldv2t: *const lapack_int,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cuncsd_.unwrap()(
        jobu1, jobu2, jobv1t, jobv2t, trans, signs, m, p, q, x11, ldx11, x12, ldx12, x21, ldx21,
        x22, ldx22, theta, u1, ldu1, u2, ldu2, v1t, ldv1t, v2t, ldv2t, work, lwork, rwork, lrwork,
        iwork, info,
    )
}

pub unsafe fn zuncsd_(
    jobu1: *const c_char,
    jobu2: *const c_char,
    jobv1t: *const c_char,
    jobv2t: *const c_char,
    trans: *const c_char,
    signs: *const c_char,
    m: *const lapack_int,
    p: *const lapack_int,
    q: *const lapack_int,
    x11: *mut __LAPACK_double_complex,
    ldx11: *const lapack_int,
    x12: *mut __LAPACK_double_complex,
    ldx12: *const lapack_int,
    x21: *mut __LAPACK_double_complex,
    ldx21: *const lapack_int,
    x22: *mut __LAPACK_double_complex,
    ldx22: *const lapack_int,
    theta: *mut f64,
    u1: *mut __LAPACK_double_complex,
    ldu1: *const lapack_int,
    u2: *mut __LAPACK_double_complex,
    ldu2: *const lapack_int,
    v1t: *mut __LAPACK_double_complex,
    ldv1t: *const lapack_int,
    v2t: *mut __LAPACK_double_complex,
    ldv2t: *const lapack_int,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zuncsd_.unwrap()(
        jobu1, jobu2, jobv1t, jobv2t, trans, signs, m, p, q, x11, ldx11, x12, ldx12, x21, ldx21,
        x22, ldx22, theta, u1, ldu1, u2, ldu2, v1t, ldv1t, v2t, ldv2t, work, lwork, rwork, lrwork,
        iwork, info,
    )
}

pub unsafe fn cgedmd_(
    jobs: *const c_char,
    jobz: *const c_char,
    jobr: *const c_char,
    jobf: *const c_char,
    whtsvd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    y: *mut __LAPACK_float_complex,
    ldy: *const lapack_int,
    nrnk: *const lapack_int,
    tol: *const f32,
    k: *mut lapack_int,
    eigs: *mut __LAPACK_float_complex,
    z: *mut __LAPACK_float_complex,
    ldz: *mut lapack_int,
    res: *mut f32,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    w: *mut __LAPACK_float_complex,
    ldw: *const lapack_int,
    s: *mut __LAPACK_float_complex,
    lds: *const lapack_int,
    zwork: *mut __LAPACK_float_complex,
    lzwork: *const lapack_int,
    rwork: *mut f32,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgedmd_.unwrap()(
        jobs, jobz, jobr, jobf, whtsvd, m, n, x, ldx, y, ldy, nrnk, tol, k, eigs, z, ldz, res, b,
        ldb, w, ldw, s, lds, zwork, lzwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn zgedmd_(
    jobs: *const c_char,
    jobz: *const c_char,
    jobr: *const c_char,
    jobf: *const c_char,
    whtsvd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    y: *mut __LAPACK_double_complex,
    ldy: *const lapack_int,
    nrnk: *const lapack_int,
    tol: *const f64,
    k: *mut lapack_int,
    eigs: *mut __LAPACK_double_complex,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    res: *mut f64,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    w: *mut __LAPACK_double_complex,
    ldw: *const lapack_int,
    s: *mut __LAPACK_double_complex,
    lds: *const lapack_int,
    zwork: *mut __LAPACK_double_complex,
    lzwork: *const lapack_int,
    rwork: *mut f64,
    lrwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgedmd_.unwrap()(
        jobs, jobz, jobr, jobf, whtsvd, m, n, x, ldx, y, ldy, nrnk, tol, k, eigs, z, ldz, res, b,
        ldb, w, ldw, s, lds, zwork, lzwork, rwork, lrwork, iwork, liwork, info,
    )
}

pub unsafe fn dgedmd_(
    jobs: *const c_char,
    jobz: *const c_char,
    jobr: *const c_char,
    jobf: *const c_char,
    whtsvd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    y: *mut f64,
    ldy: *const lapack_int,
    nrnk: *const lapack_int,
    tol: *const f64,
    k: *mut lapack_int,
    reig: *mut f64,
    imeig: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    res: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    w: *mut f64,
    ldw: *const lapack_int,
    s: *mut f64,
    lds: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgedmd_.unwrap()(
        jobs, jobz, jobr, jobf, whtsvd, m, n, x, ldx, y, ldy, nrnk, tol, k, reig, imeig, z, ldz,
        res, b, ldb, w, ldw, s, lds, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn sgedmd_(
    jobs: *const c_char,
    jobz: *const c_char,
    jobr: *const c_char,
    jobf: *const c_char,
    whtsvd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    y: *mut f32,
    ldy: *const lapack_int,
    nrnk: *const lapack_int,
    tol: *const f32,
    k: *mut lapack_int,
    reig: *mut f32,
    imeig: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    res: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    w: *mut f32,
    ldw: *const lapack_int,
    s: *mut f32,
    lds: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgedmd_.unwrap()(
        jobs, jobz, jobr, jobf, whtsvd, m, n, x, ldx, y, ldy, nrnk, tol, k, reig, imeig, z, ldz,
        res, b, ldb, w, ldw, s, lds, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn dgedmdq_(
    jobs: *const c_char,
    jobz: *const c_char,
    jobr: *const c_char,
    jobq: *const c_char,
    jobt: *const c_char,
    jobf: *const c_char,
    whtsvd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    f: *mut f64,
    ldf: *const lapack_int,
    x: *mut f64,
    ldx: *const lapack_int,
    y: *mut f64,
    ldy: *const lapack_int,
    nrnk: *const lapack_int,
    tol: *const f64,
    k: *mut lapack_int,
    reig: *mut f64,
    imeig: *mut f64,
    z: *mut f64,
    ldz: *const lapack_int,
    res: *mut f64,
    b: *mut f64,
    ldb: *const lapack_int,
    v: *mut f64,
    ldv: *const lapack_int,
    s: *mut f64,
    lds: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgedmdq_.unwrap()(
        jobs, jobz, jobr, jobq, jobt, jobf, whtsvd, m, n, f, ldf, x, ldx, y, ldy, nrnk, tol, k,
        reig, imeig, z, ldz, res, b, ldb, v, ldv, s, lds, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn sgedmdq_(
    jobs: *const c_char,
    jobz: *const c_char,
    jobr: *const c_char,
    jobq: *const c_char,
    jobt: *const c_char,
    jobf: *const c_char,
    whtsvd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    f: *mut f32,
    ldf: *const lapack_int,
    x: *mut f32,
    ldx: *const lapack_int,
    y: *mut f32,
    ldy: *const lapack_int,
    nrnk: *const lapack_int,
    tol: *const f32,
    k: *mut lapack_int,
    reig: *mut f32,
    imeig: *mut f32,
    z: *mut f32,
    ldz: *const lapack_int,
    res: *mut f32,
    b: *mut f32,
    ldb: *const lapack_int,
    v: *mut f32,
    ldv: *const lapack_int,
    s: *mut f32,
    lds: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgedmdq_.unwrap()(
        jobs, jobz, jobr, jobq, jobt, jobf, whtsvd, m, n, f, ldf, x, ldx, y, ldy, nrnk, tol, k,
        reig, imeig, z, ldz, res, b, ldb, v, ldv, s, lds, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn cgedmdq_(
    jobs: *const c_char,
    jobz: *const c_char,
    jobr: *const c_char,
    jobq: *const c_char,
    jobt: *const c_char,
    jobf: *const c_char,
    whtsvd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    f: *mut __LAPACK_float_complex,
    ldf: *const lapack_int,
    x: *mut __LAPACK_float_complex,
    ldx: *const lapack_int,
    y: *mut __LAPACK_float_complex,
    ldy: *const lapack_int,
    nrnk: *const lapack_int,
    tol: *const f32,
    k: *mut lapack_int,
    eigs: *mut __LAPACK_float_complex,
    z: *mut __LAPACK_float_complex,
    ldz: *mut lapack_int,
    res: *mut f32,
    b: *mut __LAPACK_float_complex,
    ldb: *const lapack_int,
    v: *mut __LAPACK_float_complex,
    ldv: *const lapack_int,
    s: *mut __LAPACK_float_complex,
    lds: *const lapack_int,
    zwork: *mut __LAPACK_float_complex,
    lzwork: *const lapack_int,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgedmdq_.unwrap()(
        jobs, jobz, jobr, jobq, jobt, jobf, whtsvd, m, n, f, ldf, x, ldx, y, ldy, nrnk, tol, k,
        eigs, z, ldz, res, b, ldb, v, ldv, s, lds, zwork, lzwork, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn zgedmdq_(
    jobs: *const c_char,
    jobz: *const c_char,
    jobr: *const c_char,
    jobq: *const c_char,
    jobt: *const c_char,
    jobf: *const c_char,
    whtsvd: *const lapack_int,
    m: *const lapack_int,
    n: *const lapack_int,
    f: *mut __LAPACK_double_complex,
    ldf: *const lapack_int,
    x: *mut __LAPACK_double_complex,
    ldx: *const lapack_int,
    y: *mut __LAPACK_double_complex,
    ldy: *const lapack_int,
    nrnk: *const lapack_int,
    tol: *const f64,
    k: *mut lapack_int,
    eigs: *mut __LAPACK_double_complex,
    z: *mut __LAPACK_double_complex,
    ldz: *const lapack_int,
    res: *mut f64,
    b: *mut __LAPACK_double_complex,
    ldb: *const lapack_int,
    v: *mut __LAPACK_double_complex,
    ldv: *const lapack_int,
    s: *mut __LAPACK_double_complex,
    lds: *const lapack_int,
    zwork: *mut __LAPACK_double_complex,
    lzwork: *const lapack_int,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    liwork: *const lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgedmdq_.unwrap()(
        jobs, jobz, jobr, jobq, jobt, jobf, whtsvd, m, n, f, ldf, x, ldx, y, ldy, nrnk, tol, k,
        eigs, z, ldz, res, b, ldb, v, ldv, s, lds, zwork, lzwork, work, lwork, iwork, liwork, info,
    )
}

pub unsafe fn claqp2rk_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ioffset: *const lapack_int,
    kmax: *mut lapack_int,
    abstol: *const f32,
    reltol: *const f32,
    kp1: *const lapack_int,
    maxc2nrm: *const f32,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    k: *mut lapack_int,
    maxc2nrmk: *mut f32,
    relmaxc2nrmk: *mut f32,
    jpiv: *mut lapack_int,
    tau: *mut __LAPACK_float_complex,
    vn1: *mut f32,
    vn2: *mut f32,
    work: *mut __LAPACK_float_complex,
    info: *mut lapack_int,
) {
    dyload_lib().claqp2rk_.unwrap()(
        m,
        n,
        nrhs,
        ioffset,
        kmax,
        abstol,
        reltol,
        kp1,
        maxc2nrm,
        a,
        lda,
        k,
        maxc2nrmk,
        relmaxc2nrmk,
        jpiv,
        tau,
        vn1,
        vn2,
        work,
        info,
    )
}

pub unsafe fn slaqp2rk_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ioffset: *const lapack_int,
    kmax: *mut lapack_int,
    abstol: *const f32,
    reltol: *const f32,
    kp1: *const lapack_int,
    maxc2nrm: *const f32,
    a: *mut f32,
    lda: *const lapack_int,
    k: *mut lapack_int,
    maxc2nrmk: *mut f32,
    relmaxc2nrmk: *mut f32,
    jpiv: *mut lapack_int,
    tau: *mut f32,
    vn1: *mut f32,
    vn2: *mut f32,
    work: *mut f32,
    info: *mut lapack_int,
) {
    dyload_lib().slaqp2rk_.unwrap()(
        m,
        n,
        nrhs,
        ioffset,
        kmax,
        abstol,
        reltol,
        kp1,
        maxc2nrm,
        a,
        lda,
        k,
        maxc2nrmk,
        relmaxc2nrmk,
        jpiv,
        tau,
        vn1,
        vn2,
        work,
        info,
    )
}

pub unsafe fn dlaqp2rk_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ioffset: *const lapack_int,
    kmax: *mut lapack_int,
    abstol: *const f64,
    reltol: *const f64,
    kp1: *const lapack_int,
    maxc2nrm: *const f64,
    a: *mut f64,
    lda: *const lapack_int,
    k: *mut lapack_int,
    maxc2nrmk: *mut f64,
    relmaxc2nrmk: *mut f64,
    jpiv: *mut lapack_int,
    tau: *mut f64,
    vn1: *mut f64,
    vn2: *mut f64,
    work: *mut f64,
    info: *mut lapack_int,
) {
    dyload_lib().dlaqp2rk_.unwrap()(
        m,
        n,
        nrhs,
        ioffset,
        kmax,
        abstol,
        reltol,
        kp1,
        maxc2nrm,
        a,
        lda,
        k,
        maxc2nrmk,
        relmaxc2nrmk,
        jpiv,
        tau,
        vn1,
        vn2,
        work,
        info,
    )
}

pub unsafe fn zlaqp2rk_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ioffset: *const lapack_int,
    kmax: *mut lapack_int,
    abstol: *const f64,
    reltol: *const f64,
    kp1: *const lapack_int,
    maxc2nrm: *const f64,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    k: *mut lapack_int,
    maxc2nrmk: *mut f64,
    relmaxc2nrmk: *mut f64,
    jpiv: *mut lapack_int,
    tau: *mut __LAPACK_double_complex,
    vn1: *mut f64,
    vn2: *mut f64,
    work: *mut __LAPACK_double_complex,
    info: *mut lapack_int,
) {
    dyload_lib().zlaqp2rk_.unwrap()(
        m,
        n,
        nrhs,
        ioffset,
        kmax,
        abstol,
        reltol,
        kp1,
        maxc2nrm,
        a,
        lda,
        k,
        maxc2nrmk,
        relmaxc2nrmk,
        jpiv,
        tau,
        vn1,
        vn2,
        work,
        info,
    )
}

pub unsafe fn slaqp3rk_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ioffset: *const lapack_int,
    nb: *mut lapack_int,
    abstol: *const f32,
    reltol: *const f32,
    kp1: *const lapack_int,
    maxc2nrm: *const f32,
    a: *mut f32,
    lda: *const lapack_int,
    done: *mut lapack_int,
    kb: *mut lapack_int,
    maxc2nrmk: *mut f32,
    relmaxc2nrmk: *mut f32,
    jpiv: *mut lapack_int,
    tau: *mut f32,
    vn1: *mut f32,
    vn2: *mut f32,
    auxv: *mut f32,
    f: *mut f32,
    ldf: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().slaqp3rk_.unwrap()(
        m,
        n,
        nrhs,
        ioffset,
        nb,
        abstol,
        reltol,
        kp1,
        maxc2nrm,
        a,
        lda,
        done,
        kb,
        maxc2nrmk,
        relmaxc2nrmk,
        jpiv,
        tau,
        vn1,
        vn2,
        auxv,
        f,
        ldf,
        iwork,
        info,
    )
}

pub unsafe fn dlaqp3rk_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ioffset: *const lapack_int,
    nb: *mut lapack_int,
    abstol: *const f64,
    reltol: *const f64,
    kp1: *const lapack_int,
    maxc2nrm: *const f64,
    a: *mut f64,
    lda: *const lapack_int,
    done: *mut lapack_int,
    kb: *mut lapack_int,
    maxc2nrmk: *mut f64,
    relmaxc2nrmk: *mut f64,
    jpiv: *mut lapack_int,
    tau: *mut f64,
    vn1: *mut f64,
    vn2: *mut f64,
    auxv: *mut f64,
    f: *mut f64,
    ldf: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dlaqp3rk_.unwrap()(
        m,
        n,
        nrhs,
        ioffset,
        nb,
        abstol,
        reltol,
        kp1,
        maxc2nrm,
        a,
        lda,
        done,
        kb,
        maxc2nrmk,
        relmaxc2nrmk,
        jpiv,
        tau,
        vn1,
        vn2,
        auxv,
        f,
        ldf,
        iwork,
        info,
    )
}

pub unsafe fn claqp3rk_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ioffset: *const lapack_int,
    nb: *mut lapack_int,
    abstol: *const f32,
    reltol: *const f32,
    kp1: *const lapack_int,
    maxc2nrm: *const f32,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    done: *mut lapack_int,
    kb: *mut lapack_int,
    maxc2nrmk: *mut f32,
    relmaxc2nrmk: *mut f32,
    jpiv: *mut lapack_int,
    tau: *mut __LAPACK_float_complex,
    vn1: *mut f32,
    vn2: *mut f32,
    auxv: *mut __LAPACK_float_complex,
    f: *mut __LAPACK_float_complex,
    ldf: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().claqp3rk_.unwrap()(
        m,
        n,
        nrhs,
        ioffset,
        nb,
        abstol,
        reltol,
        kp1,
        maxc2nrm,
        a,
        lda,
        done,
        kb,
        maxc2nrmk,
        relmaxc2nrmk,
        jpiv,
        tau,
        vn1,
        vn2,
        auxv,
        f,
        ldf,
        iwork,
        info,
    )
}

pub unsafe fn zlaqp3rk_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    ioffset: *const lapack_int,
    nb: *mut lapack_int,
    abstol: *const f64,
    reltol: *const f64,
    kp1: *const lapack_int,
    maxc2nrm: *const f64,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    done: *mut lapack_int,
    kb: *mut lapack_int,
    maxc2nrmk: *mut f64,
    relmaxc2nrmk: *mut f64,
    jpiv: *mut lapack_int,
    tau: *mut __LAPACK_double_complex,
    vn1: *mut f64,
    vn2: *mut f64,
    auxv: *mut __LAPACK_double_complex,
    f: *mut __LAPACK_double_complex,
    ldf: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zlaqp3rk_.unwrap()(
        m,
        n,
        nrhs,
        ioffset,
        nb,
        abstol,
        reltol,
        kp1,
        maxc2nrm,
        a,
        lda,
        done,
        kb,
        maxc2nrmk,
        relmaxc2nrmk,
        jpiv,
        tau,
        vn1,
        vn2,
        auxv,
        f,
        ldf,
        iwork,
        info,
    )
}

pub unsafe fn cgeqp3rk_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    kmax: *const lapack_int,
    abstol: *mut f32,
    reltol: *mut f32,
    a: *mut __LAPACK_float_complex,
    lda: *const lapack_int,
    k: *mut lapack_int,
    maxc2nrmk: *mut f32,
    relmaxc2nrmk: *mut f32,
    jpiv: *mut lapack_int,
    tau: *mut __LAPACK_float_complex,
    work: *mut __LAPACK_float_complex,
    lwork: *const lapack_int,
    rwork: *mut f32,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().cgeqp3rk_.unwrap()(
        m,
        n,
        nrhs,
        kmax,
        abstol,
        reltol,
        a,
        lda,
        k,
        maxc2nrmk,
        relmaxc2nrmk,
        jpiv,
        tau,
        work,
        lwork,
        rwork,
        iwork,
        info,
    )
}

pub unsafe fn sgeqp3rk_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    kmax: *const lapack_int,
    abstol: *mut f32,
    reltol: *mut f32,
    a: *mut f32,
    lda: *const lapack_int,
    k: *mut lapack_int,
    maxc2nrmk: *mut f32,
    relmaxc2nrmk: *mut f32,
    jpiv: *mut lapack_int,
    tau: *mut f32,
    work: *mut f32,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().sgeqp3rk_.unwrap()(
        m,
        n,
        nrhs,
        kmax,
        abstol,
        reltol,
        a,
        lda,
        k,
        maxc2nrmk,
        relmaxc2nrmk,
        jpiv,
        tau,
        work,
        lwork,
        iwork,
        info,
    )
}

pub unsafe fn dgeqp3rk_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    kmax: *const lapack_int,
    abstol: *mut f64,
    reltol: *mut f64,
    a: *mut f64,
    lda: *const lapack_int,
    k: *mut lapack_int,
    maxc2nrmk: *mut f64,
    relmaxc2nrmk: *mut f64,
    jpiv: *mut lapack_int,
    tau: *mut f64,
    work: *mut f64,
    lwork: *const lapack_int,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().dgeqp3rk_.unwrap()(
        m,
        n,
        nrhs,
        kmax,
        abstol,
        reltol,
        a,
        lda,
        k,
        maxc2nrmk,
        relmaxc2nrmk,
        jpiv,
        tau,
        work,
        lwork,
        iwork,
        info,
    )
}

pub unsafe fn zgeqp3rk_(
    m: *const lapack_int,
    n: *const lapack_int,
    nrhs: *const lapack_int,
    kmax: *const lapack_int,
    abstol: *mut f64,
    reltol: *mut f64,
    a: *mut __LAPACK_double_complex,
    lda: *const lapack_int,
    k: *mut lapack_int,
    maxc2nrmk: *mut f64,
    relmaxc2nrmk: *mut f64,
    jpiv: *mut lapack_int,
    tau: *mut __LAPACK_double_complex,
    work: *mut __LAPACK_double_complex,
    lwork: *const lapack_int,
    rwork: *mut f64,
    iwork: *mut lapack_int,
    info: *mut lapack_int,
) {
    dyload_lib().zgeqp3rk_.unwrap()(
        m,
        n,
        nrhs,
        kmax,
        abstol,
        reltol,
        a,
        lda,
        k,
        maxc2nrmk,
        relmaxc2nrmk,
        jpiv,
        tau,
        work,
        lwork,
        rwork,
        iwork,
        info,
    )
}

pub unsafe fn crscl_(
    n: *const lapack_int,
    a: *const __LAPACK_float_complex,
    x: *mut __LAPACK_float_complex,
    incx: *const lapack_int,
) {
    dyload_lib().crscl_.unwrap()(n, a, x, incx)
}

pub unsafe fn zrscl_(
    n: *const lapack_int,
    a: *const __LAPACK_double_complex,
    x: *mut __LAPACK_double_complex,
    incx: *const lapack_int,
) {
    dyload_lib().zrscl_.unwrap()(n, a, x, incx)
}
