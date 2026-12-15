//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `sha256`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type WORD = u32;
pub type BYTE = u8;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct SHA256_CTX {
    pub data: [u8; 64],
    pub datalen: u32,
    pub bitlen: u64,
    pub state: [u32; 8],
}

impl Default for SHA256_CTX {
    fn default() -> Self {
        Self {
            data: [0; 64],
            datalen: 0,
            bitlen: 0,
            state: [0; 8],
        }
    }
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const k: [u32; 64] = [
	0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
	0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
	0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
	0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
	0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
	0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
	0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
	0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2
];

    pub fn sha256_transform_safe(ctx: &mut SHA256_CTX, data: &[u8]) {
        let mut a: u32 = 0;
        let mut b: u32 = 0;
        let mut c: u32 = 0;
        let mut d: u32 = 0;
        let mut e: u32 = 0;
        let mut f: u32 = 0;
        let mut g: u32 = 0;
        let mut h: u32 = 0;
        let mut i: u32 = 0;
        let mut j: u32 = 0;
        let mut t1: u32 = 0;
        let mut t2: u32 = 0;
        let mut m: [u32; 64] = [0; 64];
        i = ((0) as u32);
        j = ((0) as u32);
        while (i < ((16) as u32)) {
            m[(i) as usize] = ((((((((((data[(j) as usize])) as u32))) as u32).wrapping_shl((24) as u32)) | (((((((data[((j).wrapping_add(((1) as u32))) as usize])) as u32))) as u32).wrapping_shl((16) as u32))) | (((((((data[((j).wrapping_add(((2) as u32))) as usize])) as u32))) as u32).wrapping_shl((8) as u32))) | (((data[((j).wrapping_add(((3) as u32))) as usize])) as u32));
            i = (i).wrapping_add(1);
            j = (j).wrapping_add(((4) as u32));
        }
        while (i < ((64) as u32)) {
            m[(i) as usize] = ((((((((((((m[((i).wrapping_sub(((2) as u32))) as usize])) as u32).wrapping_shr(((17)) as u32)) | ((((m[((i).wrapping_sub(((2) as u32))) as usize])) as u32).wrapping_shl((((32 - (17)))) as u32)))) ^ ((((((m[((i).wrapping_sub(((2) as u32))) as usize])) as u32).wrapping_shr(((19)) as u32)) | ((((m[((i).wrapping_sub(((2) as u32))) as usize])) as u32).wrapping_shl((((32 - (19)))) as u32))))) ^ ((((m[((i).wrapping_sub(((2) as u32))) as usize])) as u32).wrapping_shr((10) as u32))))).wrapping_add(m[((i).wrapping_sub(((7) as u32))) as usize])).wrapping_add((((((((((m[((i).wrapping_sub(((15) as u32))) as usize])) as u32).wrapping_shr(((7)) as u32)) | ((((m[((i).wrapping_sub(((15) as u32))) as usize])) as u32).wrapping_shl((((32 - (7)))) as u32)))) ^ ((((((m[((i).wrapping_sub(((15) as u32))) as usize])) as u32).wrapping_shr(((18)) as u32)) | ((((m[((i).wrapping_sub(((15) as u32))) as usize])) as u32).wrapping_shl((((32 - (18)))) as u32))))) ^ ((((m[((i).wrapping_sub(((15) as u32))) as usize])) as u32).wrapping_shr((3) as u32)))))).wrapping_add(m[((i).wrapping_sub(((16) as u32))) as usize]);
            i = (i).wrapping_add(1);
        }
        a = ctx.state[(0) as usize];
        b = ctx.state[(1) as usize];
        c = ctx.state[(2) as usize];
        d = ctx.state[(3) as usize];
        e = ctx.state[(4) as usize];
        f = ctx.state[(5) as usize];
        g = ctx.state[(6) as usize];
        h = ctx.state[(7) as usize];
        i = ((0) as u32);
        while (i < ((64) as u32)) {
            t1 = ((((h).wrapping_add((((((((((e)) as u32).wrapping_shr(((6)) as u32)) | ((((e)) as u32).wrapping_shl((((32 - (6)))) as u32)))) ^ ((((((e)) as u32).wrapping_shr(((11)) as u32)) | ((((e)) as u32).wrapping_shl((((32 - (11)))) as u32))))) ^ ((((((e)) as u32).wrapping_shr(((25)) as u32)) | ((((e)) as u32).wrapping_shl((((32 - (25)))) as u32)))))))).wrapping_add((((((e) & (f))) ^ ((!(e) & (g))))))).wrapping_add(k[(i) as usize])).wrapping_add(m[(i) as usize]);
            t2 = ((((((((((a)) as u32).wrapping_shr(((2)) as u32)) | ((((a)) as u32).wrapping_shl((((32 - (2)))) as u32)))) ^ ((((((a)) as u32).wrapping_shr(((13)) as u32)) | ((((a)) as u32).wrapping_shl((((32 - (13)))) as u32))))) ^ ((((((a)) as u32).wrapping_shr(((22)) as u32)) | ((((a)) as u32).wrapping_shl((((32 - (22)))) as u32))))))).wrapping_add(((((((a) & (b))) ^ (((a) & (c)))) ^ (((b) & (c))))));
            h = g;
            g = f;
            f = e;
            e = (d).wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = (t1).wrapping_add(t2);
            i = (i).wrapping_add(1);
        }
        ctx.state[(0) as usize] = (ctx.state[(0) as usize]).wrapping_add(a);
        ctx.state[(1) as usize] = (ctx.state[(1) as usize]).wrapping_add(b);
        ctx.state[(2) as usize] = (ctx.state[(2) as usize]).wrapping_add(c);
        ctx.state[(3) as usize] = (ctx.state[(3) as usize]).wrapping_add(d);
        ctx.state[(4) as usize] = (ctx.state[(4) as usize]).wrapping_add(e);
        ctx.state[(5) as usize] = (ctx.state[(5) as usize]).wrapping_add(f);
        ctx.state[(6) as usize] = (ctx.state[(6) as usize]).wrapping_add(g);
        ctx.state[(7) as usize] = (ctx.state[(7) as usize]).wrapping_add(h);
    }

    pub fn sha256_init_safe(ctx: &mut SHA256_CTX) {
        ctx.datalen = ((0) as u32);
        ctx.bitlen = ((0) as u64);
        ctx.state[(0) as usize] = ((0x6a09e667) as u32);
        ctx.state[(1) as usize] = 0xbb67ae85u32;
        ctx.state[(2) as usize] = ((0x3c6ef372) as u32);
        ctx.state[(3) as usize] = 0xa54ff53au32;
        ctx.state[(4) as usize] = ((0x510e527f) as u32);
        ctx.state[(5) as usize] = 0x9b05688cu32;
        ctx.state[(6) as usize] = ((0x1f83d9ab) as u32);
        ctx.state[(7) as usize] = ((0x5be0cd19) as u32);
    }

    pub fn sha256_update_safe(ctx: &mut SHA256_CTX, data: &[u8], mut len: usize) {
        let mut i: u32 = 0;
        i = ((0) as u32);
        while (((i) as usize) < len) {
            ctx.data[(ctx.datalen) as usize] = data[(i) as usize];
            ctx.datalen = (ctx.datalen).wrapping_add(1);
            if (ctx.datalen == ((64) as u32)) {
                sha256_transform_safe(ctx, &{ let _tmp = ctx.data; _tmp });
                ctx.bitlen = (ctx.bitlen).wrapping_add(((512) as u64));
                ctx.datalen = ((0) as u32);
            }
            i = (i).wrapping_add(1);
        }
    }

    pub fn sha256_final_safe(ctx: &mut SHA256_CTX, hash: &mut [u8]) {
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
            sha256_transform_safe(ctx, &{ let _tmp = ctx.data; _tmp });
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
        sha256_transform_safe(ctx, &{ let _tmp = ctx.data; _tmp });
        i = ((0) as u32);
        while (i < ((4) as u32)) {
            hash[(i) as usize] = ((((((ctx.state[(0) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[((i).wrapping_add(((4) as u32))) as usize] = ((((((ctx.state[(1) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[((i).wrapping_add(((8) as u32))) as usize] = ((((((ctx.state[(2) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[((i).wrapping_add(((12) as u32))) as usize] = ((((((ctx.state[(3) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[((i).wrapping_add(((16) as u32))) as usize] = ((((((ctx.state[(4) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[((i).wrapping_add(((20) as u32))) as usize] = ((((((ctx.state[(5) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[((i).wrapping_add(((24) as u32))) as usize] = ((((((ctx.state[(6) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[((i).wrapping_add(((28) as u32))) as usize] = ((((((ctx.state[(7) as usize]) as u32).wrapping_shr((((((24) as u32)).wrapping_sub((i).wrapping_mul(((8) as u32))))) as u32)) & ((0x000000ff) as u32))) as u8);
            i = (i).wrapping_add(1);
        }
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn sha256_transform(ctx: *mut SHA256_CTX, data: *const u8) {
    let ctx_ref = unsafe { &mut *ctx };
    let data_slice = unsafe { core::slice::from_raw_parts(data, 3usize) };
    safe_core::sha256_transform_safe(ctx_ref, data_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn sha256_init(ctx: *mut SHA256_CTX) {
    let ctx_ref = unsafe { &mut *ctx };
    safe_core::sha256_init_safe(ctx_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn sha256_update(ctx: *mut SHA256_CTX, data: *const u8, len: usize) {
    let ctx_ref = unsafe { &mut *ctx };
    let data_slice = unsafe { core::slice::from_raw_parts(data, 3usize) };
    safe_core::sha256_update_safe(ctx_ref, data_slice, len)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn sha256_final(ctx: *mut SHA256_CTX, hash: *mut u8) {
    let ctx_ref = unsafe { &mut *ctx };
    let hash_slice = unsafe { core::slice::from_raw_parts_mut(hash, 3usize) };
    safe_core::sha256_final_safe(ctx_ref, hash_slice)
}

