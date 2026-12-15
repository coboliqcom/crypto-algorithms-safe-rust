//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `sha1`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type WORD = u32;
pub type BYTE = u8;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct SHA1_CTX {
    pub data: [u8; 64],
    pub datalen: u32,
    pub bitlen: u64,
    pub state: [u32; 5],
    pub k: [u32; 4],
}

impl Default for SHA1_CTX {
    fn default() -> Self {
        Self {
            data: [0; 64],
            datalen: 0,
            bitlen: 0,
            state: [0; 5],
            k: [0; 4],
        }
    }
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn sha1_transform_safe(ctx: &mut SHA1_CTX, data: &[u8]) {
        let mut a: u32 = 0;
        let mut b: u32 = 0;
        let mut c: u32 = 0;
        let mut d: u32 = 0;
        let mut e: u32 = 0;
        let mut i: u32 = 0;
        let mut j: u32 = 0;
        let mut t: u32 = 0;
        let mut m: [u32; 80] = [0; 80];
        i = ((0) as u32);
        j = ((0) as u32);
        while (i < ((16) as u32)) {
            m[(i) as usize] = ((((((((((data[(j) as usize])) as u32))) as u32).wrapping_shl((24) as u32))).wrapping_add((((((((data[((j).wrapping_add(((1) as u32))) as usize])) as u32))) as u32).wrapping_shl((16) as u32)))).wrapping_add((((((((data[((j).wrapping_add(((2) as u32))) as usize])) as u32))) as u32).wrapping_shl((8) as u32)))).wrapping_add((((data[((j).wrapping_add(((3) as u32))) as usize])) as u32));
            i = (i).wrapping_add(1);
            j = (j).wrapping_add(((4) as u32));
        }
        while (i < ((80) as u32)) {
            m[(i) as usize] = ((((m[((i).wrapping_sub(((3) as u32))) as usize] ^ m[((i).wrapping_sub(((8) as u32))) as usize]) ^ m[((i).wrapping_sub(((14) as u32))) as usize]) ^ m[((i).wrapping_sub(((16) as u32))) as usize]));
            m[(i) as usize] = ((((m[(i) as usize]) as u32).wrapping_shl((1) as u32)) | (((m[(i) as usize]) as u32).wrapping_shr((31) as u32)));
            i = (i).wrapping_add(1);
        }
        a = ctx.state[(0) as usize];
        b = ctx.state[(1) as usize];
        c = ctx.state[(2) as usize];
        d = ctx.state[(3) as usize];
        e = ctx.state[(4) as usize];
        i = ((0) as u32);
        while (i < ((20) as u32)) {
            t = ((((((((((a)) as u32).wrapping_shl(((5)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (5)))) as u32))))).wrapping_add(((((b & c)) ^ ((!b & d)))))).wrapping_add(e)).wrapping_add(ctx.k[(0) as usize])).wrapping_add(m[(i) as usize]);
            e = d;
            d = c;
            c = ((((((b)) as u32).wrapping_shl(((30)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (30)))) as u32))));
            b = a;
            a = t;
            i = (i).wrapping_add(1);
        }
        while (i < ((40) as u32)) {
            t = ((((((((((a)) as u32).wrapping_shl(((5)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (5)))) as u32))))).wrapping_add((((b ^ c) ^ d)))).wrapping_add(e)).wrapping_add(ctx.k[(1) as usize])).wrapping_add(m[(i) as usize]);
            e = d;
            d = c;
            c = ((((((b)) as u32).wrapping_shl(((30)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (30)))) as u32))));
            b = a;
            a = t;
            i = (i).wrapping_add(1);
        }
        while (i < ((60) as u32)) {
            t = ((((((((((a)) as u32).wrapping_shl(((5)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (5)))) as u32))))).wrapping_add((((((b & c)) ^ ((b & d))) ^ ((c & d)))))).wrapping_add(e)).wrapping_add(ctx.k[(2) as usize])).wrapping_add(m[(i) as usize]);
            e = d;
            d = c;
            c = ((((((b)) as u32).wrapping_shl(((30)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (30)))) as u32))));
            b = a;
            a = t;
            i = (i).wrapping_add(1);
        }
        while (i < ((80) as u32)) {
            t = ((((((((((a)) as u32).wrapping_shl(((5)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (5)))) as u32))))).wrapping_add((((b ^ c) ^ d)))).wrapping_add(e)).wrapping_add(ctx.k[(3) as usize])).wrapping_add(m[(i) as usize]);
            e = d;
            d = c;
            c = ((((((b)) as u32).wrapping_shl(((30)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (30)))) as u32))));
            b = a;
            a = t;
            i = (i).wrapping_add(1);
        }
        ctx.state[(0) as usize] = (ctx.state[(0) as usize]).wrapping_add(a);
        ctx.state[(1) as usize] = (ctx.state[(1) as usize]).wrapping_add(b);
        ctx.state[(2) as usize] = (ctx.state[(2) as usize]).wrapping_add(c);
        ctx.state[(3) as usize] = (ctx.state[(3) as usize]).wrapping_add(d);
        ctx.state[(4) as usize] = (ctx.state[(4) as usize]).wrapping_add(e);
    }

    pub fn sha1_init_safe(ctx: &mut SHA1_CTX) {
        ctx.datalen = ((0) as u32);
        ctx.bitlen = ((0) as u64);
        ctx.state[(0) as usize] = ((0x67452301) as u32);
        ctx.state[(1) as usize] = 0xEFCDAB89u32;
        ctx.state[(2) as usize] = 0x98BADCFEu32;
        ctx.state[(3) as usize] = ((0x10325476) as u32);
        ctx.state[(4) as usize] = 0xc3d2e1f0u32;
        ctx.k[(0) as usize] = ((0x5a827999) as u32);
        ctx.k[(1) as usize] = ((0x6ed9eba1) as u32);
        ctx.k[(2) as usize] = 0x8f1bbcdcu32;
        ctx.k[(3) as usize] = 0xca62c1d6u32;
    }

    pub fn sha1_update_safe(ctx: &mut SHA1_CTX, data: &[u8], mut len: usize) {
        let mut i: usize = ((0) as usize);
        i = ((0) as usize);
        while (i < len) {
            ctx.data[(ctx.datalen) as usize] = data[i];
            ctx.datalen = (ctx.datalen).wrapping_add(1);
            if (ctx.datalen == ((64) as u32)) {
                sha1_transform_safe(ctx, &{ let _tmp = ctx.data; _tmp });
                ctx.bitlen = (ctx.bitlen).wrapping_add(((512) as u64));
                ctx.datalen = ((0) as u32);
            }
            i = (i).wrapping_add(1);
        }
    }

    pub fn sha1_final_safe(ctx: &mut SHA1_CTX, hash: &mut [u8]) {
        let mut i: u32 = 0;
        i = ctx.datalen;
        if (ctx.datalen < ((56) as u32)) {
            ctx.data[(i) as usize] = ((0x80) as u8);
            i += 1;
            while (i < ((56) as u32)) {
                ctx.data[(i) as usize] = ((0x00) as u8);
                i += 1;
            }
        } else {
            ctx.data[(i) as usize] = ((0x80) as u8);
            i += 1;
            while (i < ((64) as u32)) {
                ctx.data[(i) as usize] = ((0x00) as u8);
                i += 1;
            }
            sha1_transform_safe(ctx, &{ let _tmp = ctx.data; _tmp });
            ctx.data[..((56) as usize)].fill(Default::default());
        }
        ctx.bitlen = (ctx.bitlen).wrapping_add((((ctx.datalen).wrapping_mul(((8) as u32))) as u64));
        ctx.data[(63) as usize] = ((ctx.bitlen) as u8);
        ctx.data[(62) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((8) as u32)) as u8);
        ctx.data[(61) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((16) as u32)) as u8);
        ctx.data[(60) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((24) as u32)) as u8);
        ctx.data[(59) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((32) as u32)) as u8);
        ctx.data[(58) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((40) as u32)) as u8);
        ctx.data[(57) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((48) as u32)) as u8);
        ctx.data[(56) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((56) as u32)) as u8);
        sha1_transform_safe(ctx, &{ let _tmp = ctx.data; _tmp });
        i = ((0) as u32);
        while (i < ((4) as u32)) {
            hash[(i) as usize] = ((((((ctx.state[(0) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[((i).wrapping_add(((4) as u32))) as usize] = ((((((ctx.state[(1) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[((i).wrapping_add(((8) as u32))) as usize] = ((((((ctx.state[(2) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[((i).wrapping_add(((12) as u32))) as usize] = ((((((ctx.state[(3) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[((i).wrapping_add(((16) as u32))) as usize] = ((((((ctx.state[(4) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            i = (i).wrapping_add(1);
        }
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn sha1_transform(ctx: *mut SHA1_CTX, data: *const u8) {
    let ctx_ref = unsafe { &mut *ctx };
    let data_slice = unsafe { core::slice::from_raw_parts(data, 3usize) };
    safe_core::sha1_transform_safe(ctx_ref, data_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn sha1_init(ctx: *mut SHA1_CTX) {
    let ctx_ref = unsafe { &mut *ctx };
    safe_core::sha1_init_safe(ctx_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn sha1_update(ctx: *mut SHA1_CTX, data: *const u8, len: usize) {
    let ctx_ref = unsafe { &mut *ctx };
    let data_slice = unsafe { core::slice::from_raw_parts(data, 3usize) };
    safe_core::sha1_update_safe(ctx_ref, data_slice, len)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn sha1_final(ctx: *mut SHA1_CTX, hash: *mut u8) {
    let ctx_ref = unsafe { &mut *ctx };
    let hash_slice = unsafe { core::slice::from_raw_parts_mut(hash, 3usize) };
    safe_core::sha1_final_safe(ctx_ref, hash_slice)
}

