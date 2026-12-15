//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `md5`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type WORD = u32;
pub type BYTE = u8;

#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct MD5_CTX {
    pub data: [u8; 64],
    pub datalen: u32,
    pub bitlen: u64,
    pub state: [u32; 4],
}

impl Default for MD5_CTX {
    fn default() -> Self {
        Self {
            data: [0; 64],
            datalen: 0,
            bitlen: 0,
            state: [0; 4],
        }
    }
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn md5_transform_safe(ctx: &mut MD5_CTX, data: &[u8]) {
        let mut a: u32 = 0;
        let mut b: u32 = 0;
        let mut c: u32 = 0;
        let mut d: u32 = 0;
        let mut m: [u32; 16] = [0; 16];
        let mut i: u32 = 0;
        let mut j: u32 = 0;
        i = ((0) as u32);
        j = ((0) as u32);
        while (i < ((16) as u32)) {
            m[(i) as usize] = ((((((data[(j) as usize])) as u32)).wrapping_add((((((((data[((j).wrapping_add(((1) as u32))) as usize])) as u32))) as u32).wrapping_shl((8) as u32)))).wrapping_add((((((((data[((j).wrapping_add(((2) as u32))) as usize])) as u32))) as u32).wrapping_shl((16) as u32)))).wrapping_add((((((((data[((j).wrapping_add(((3) as u32))) as usize])) as u32))) as u32).wrapping_shl((24) as u32)));
            i = (i).wrapping_add(1);
            j = (j).wrapping_add(((4) as u32));
        }
        a = ctx.state[(0) as usize];
        b = ctx.state[(1) as usize];
        c = ctx.state[(2) as usize];
        d = ctx.state[(3) as usize];
        a = (a).wrapping_add((((((((b) & (c))) | ((!(b) & (d)))))).wrapping_add((m[(0) as usize]))).wrapping_add((0xd76aa478u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((7)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (7)))) as u32)))));
        d = (d).wrapping_add((((((((a) & (b))) | ((!(a) & (c)))))).wrapping_add((m[(1) as usize]))).wrapping_add((0xe8c7b756u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((12)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (12)))) as u32)))));
        c = (c).wrapping_add((((((((d) & (a))) | ((!(d) & (b)))))).wrapping_add((m[(2) as usize]))).wrapping_add((((0x242070db)) as u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((17)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (17)))) as u32)))));
        b = (b).wrapping_add((((((((c) & (d))) | ((!(c) & (a)))))).wrapping_add((m[(3) as usize]))).wrapping_add((0xc1bdceeeu32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((22)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (22)))) as u32)))));
        a = (a).wrapping_add((((((((b) & (c))) | ((!(b) & (d)))))).wrapping_add((m[(4) as usize]))).wrapping_add((0xf57c0fafu32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((7)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (7)))) as u32)))));
        d = (d).wrapping_add((((((((a) & (b))) | ((!(a) & (c)))))).wrapping_add((m[(5) as usize]))).wrapping_add((((0x4787c62a)) as u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((12)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (12)))) as u32)))));
        c = (c).wrapping_add((((((((d) & (a))) | ((!(d) & (b)))))).wrapping_add((m[(6) as usize]))).wrapping_add((0xa8304613u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((17)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (17)))) as u32)))));
        b = (b).wrapping_add((((((((c) & (d))) | ((!(c) & (a)))))).wrapping_add((m[(7) as usize]))).wrapping_add((0xfd469501u32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((22)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (22)))) as u32)))));
        a = (a).wrapping_add((((((((b) & (c))) | ((!(b) & (d)))))).wrapping_add((m[(8) as usize]))).wrapping_add((((0x698098d8)) as u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((7)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (7)))) as u32)))));
        d = (d).wrapping_add((((((((a) & (b))) | ((!(a) & (c)))))).wrapping_add((m[(9) as usize]))).wrapping_add((0x8b44f7afu32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((12)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (12)))) as u32)))));
        c = (c).wrapping_add((((((((d) & (a))) | ((!(d) & (b)))))).wrapping_add((m[(10) as usize]))).wrapping_add((0xffff5bb1u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((17)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (17)))) as u32)))));
        b = (b).wrapping_add((((((((c) & (d))) | ((!(c) & (a)))))).wrapping_add((m[(11) as usize]))).wrapping_add((0x895cd7beu32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((22)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (22)))) as u32)))));
        a = (a).wrapping_add((((((((b) & (c))) | ((!(b) & (d)))))).wrapping_add((m[(12) as usize]))).wrapping_add((((0x6b901122)) as u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((7)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (7)))) as u32)))));
        d = (d).wrapping_add((((((((a) & (b))) | ((!(a) & (c)))))).wrapping_add((m[(13) as usize]))).wrapping_add((0xfd987193u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((12)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (12)))) as u32)))));
        c = (c).wrapping_add((((((((d) & (a))) | ((!(d) & (b)))))).wrapping_add((m[(14) as usize]))).wrapping_add((0xa679438eu32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((17)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (17)))) as u32)))));
        b = (b).wrapping_add((((((((c) & (d))) | ((!(c) & (a)))))).wrapping_add((m[(15) as usize]))).wrapping_add((((0x49b40821)) as u32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((22)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (22)))) as u32)))));
        a = (a).wrapping_add((((((((b) & (d))) | (((c) & !(d)))))).wrapping_add((m[(1) as usize]))).wrapping_add((0xf61e2562u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((5)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (5)))) as u32)))));
        d = (d).wrapping_add((((((((a) & (c))) | (((b) & !(c)))))).wrapping_add((m[(6) as usize]))).wrapping_add((0xc040b340u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((9)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (9)))) as u32)))));
        c = (c).wrapping_add((((((((d) & (b))) | (((a) & !(b)))))).wrapping_add((m[(11) as usize]))).wrapping_add((((0x265e5a51)) as u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((14)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (14)))) as u32)))));
        b = (b).wrapping_add((((((((c) & (a))) | (((d) & !(a)))))).wrapping_add((m[(0) as usize]))).wrapping_add((0xe9b6c7aau32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((20)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (20)))) as u32)))));
        a = (a).wrapping_add((((((((b) & (d))) | (((c) & !(d)))))).wrapping_add((m[(5) as usize]))).wrapping_add((0xd62f105du32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((5)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (5)))) as u32)))));
        d = (d).wrapping_add((((((((a) & (c))) | (((b) & !(c)))))).wrapping_add((m[(10) as usize]))).wrapping_add((((0x02441453)) as u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((9)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (9)))) as u32)))));
        c = (c).wrapping_add((((((((d) & (b))) | (((a) & !(b)))))).wrapping_add((m[(15) as usize]))).wrapping_add((0xd8a1e681u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((14)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (14)))) as u32)))));
        b = (b).wrapping_add((((((((c) & (a))) | (((d) & !(a)))))).wrapping_add((m[(4) as usize]))).wrapping_add((0xe7d3fbc8u32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((20)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (20)))) as u32)))));
        a = (a).wrapping_add((((((((b) & (d))) | (((c) & !(d)))))).wrapping_add((m[(9) as usize]))).wrapping_add((((0x21e1cde6)) as u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((5)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (5)))) as u32)))));
        d = (d).wrapping_add((((((((a) & (c))) | (((b) & !(c)))))).wrapping_add((m[(14) as usize]))).wrapping_add((0xc33707d6u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((9)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (9)))) as u32)))));
        c = (c).wrapping_add((((((((d) & (b))) | (((a) & !(b)))))).wrapping_add((m[(3) as usize]))).wrapping_add((0xf4d50d87u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((14)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (14)))) as u32)))));
        b = (b).wrapping_add((((((((c) & (a))) | (((d) & !(a)))))).wrapping_add((m[(8) as usize]))).wrapping_add((((0x455a14ed)) as u32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((20)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (20)))) as u32)))));
        a = (a).wrapping_add((((((((b) & (d))) | (((c) & !(d)))))).wrapping_add((m[(13) as usize]))).wrapping_add((0xa9e3e905u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((5)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (5)))) as u32)))));
        d = (d).wrapping_add((((((((a) & (c))) | (((b) & !(c)))))).wrapping_add((m[(2) as usize]))).wrapping_add((0xfcefa3f8u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((9)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (9)))) as u32)))));
        c = (c).wrapping_add((((((((d) & (b))) | (((a) & !(b)))))).wrapping_add((m[(7) as usize]))).wrapping_add((((0x676f02d9)) as u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((14)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (14)))) as u32)))));
        b = (b).wrapping_add((((((((c) & (a))) | (((d) & !(a)))))).wrapping_add((m[(12) as usize]))).wrapping_add((0x8d2a4c8au32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((20)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (20)))) as u32)))));
        a = (a).wrapping_add(((((((b) ^ (c)) ^ (d)))).wrapping_add((m[(5) as usize]))).wrapping_add((0xfffa3942u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((4)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (4)))) as u32)))));
        d = (d).wrapping_add(((((((a) ^ (b)) ^ (c)))).wrapping_add((m[(8) as usize]))).wrapping_add((0x8771f681u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((11)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (11)))) as u32)))));
        c = (c).wrapping_add(((((((d) ^ (a)) ^ (b)))).wrapping_add((m[(11) as usize]))).wrapping_add((((0x6d9d6122)) as u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((16)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (16)))) as u32)))));
        b = (b).wrapping_add(((((((c) ^ (d)) ^ (a)))).wrapping_add((m[(14) as usize]))).wrapping_add((0xfde5380cu32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((23)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (23)))) as u32)))));
        a = (a).wrapping_add(((((((b) ^ (c)) ^ (d)))).wrapping_add((m[(1) as usize]))).wrapping_add((0xa4beea44u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((4)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (4)))) as u32)))));
        d = (d).wrapping_add(((((((a) ^ (b)) ^ (c)))).wrapping_add((m[(4) as usize]))).wrapping_add((((0x4bdecfa9)) as u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((11)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (11)))) as u32)))));
        c = (c).wrapping_add(((((((d) ^ (a)) ^ (b)))).wrapping_add((m[(7) as usize]))).wrapping_add((0xf6bb4b60u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((16)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (16)))) as u32)))));
        b = (b).wrapping_add(((((((c) ^ (d)) ^ (a)))).wrapping_add((m[(10) as usize]))).wrapping_add((0xbebfbc70u32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((23)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (23)))) as u32)))));
        a = (a).wrapping_add(((((((b) ^ (c)) ^ (d)))).wrapping_add((m[(13) as usize]))).wrapping_add((((0x289b7ec6)) as u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((4)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (4)))) as u32)))));
        d = (d).wrapping_add(((((((a) ^ (b)) ^ (c)))).wrapping_add((m[(0) as usize]))).wrapping_add((0xeaa127fau32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((11)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (11)))) as u32)))));
        c = (c).wrapping_add(((((((d) ^ (a)) ^ (b)))).wrapping_add((m[(3) as usize]))).wrapping_add((0xd4ef3085u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((16)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (16)))) as u32)))));
        b = (b).wrapping_add(((((((c) ^ (d)) ^ (a)))).wrapping_add((m[(6) as usize]))).wrapping_add((((0x04881d05)) as u32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((23)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (23)))) as u32)))));
        a = (a).wrapping_add(((((((b) ^ (c)) ^ (d)))).wrapping_add((m[(9) as usize]))).wrapping_add((0xd9d4d039u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((4)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (4)))) as u32)))));
        d = (d).wrapping_add(((((((a) ^ (b)) ^ (c)))).wrapping_add((m[(12) as usize]))).wrapping_add((0xe6db99e5u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((11)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (11)))) as u32)))));
        c = (c).wrapping_add(((((((d) ^ (a)) ^ (b)))).wrapping_add((m[(15) as usize]))).wrapping_add((((0x1fa27cf8)) as u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((16)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (16)))) as u32)))));
        b = (b).wrapping_add(((((((c) ^ (d)) ^ (a)))).wrapping_add((m[(2) as usize]))).wrapping_add((0xc4ac5665u32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((23)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (23)))) as u32)))));
        a = (a).wrapping_add((((((c) ^ (((b) | !(d)))))).wrapping_add((m[(0) as usize]))).wrapping_add((0xf4292244u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((6)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (6)))) as u32)))));
        d = (d).wrapping_add((((((b) ^ (((a) | !(c)))))).wrapping_add((m[(7) as usize]))).wrapping_add((((0x432aff97)) as u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((10)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (10)))) as u32)))));
        c = (c).wrapping_add((((((a) ^ (((d) | !(b)))))).wrapping_add((m[(14) as usize]))).wrapping_add((0xab9423a7u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((15)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (15)))) as u32)))));
        b = (b).wrapping_add((((((d) ^ (((c) | !(a)))))).wrapping_add((m[(5) as usize]))).wrapping_add((0xfc93a039u32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((21)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (21)))) as u32)))));
        a = (a).wrapping_add((((((c) ^ (((b) | !(d)))))).wrapping_add((m[(12) as usize]))).wrapping_add((((0x655b59c3)) as u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((6)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (6)))) as u32)))));
        d = (d).wrapping_add((((((b) ^ (((a) | !(c)))))).wrapping_add((m[(3) as usize]))).wrapping_add((0x8f0ccc92u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((10)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (10)))) as u32)))));
        c = (c).wrapping_add((((((a) ^ (((d) | !(b)))))).wrapping_add((m[(10) as usize]))).wrapping_add((0xffeff47du32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((15)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (15)))) as u32)))));
        b = (b).wrapping_add((((((d) ^ (((c) | !(a)))))).wrapping_add((m[(1) as usize]))).wrapping_add((0x85845dd1u32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((21)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (21)))) as u32)))));
        a = (a).wrapping_add((((((c) ^ (((b) | !(d)))))).wrapping_add((m[(8) as usize]))).wrapping_add((((0x6fa87e4f)) as u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((6)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (6)))) as u32)))));
        d = (d).wrapping_add((((((b) ^ (((a) | !(c)))))).wrapping_add((m[(15) as usize]))).wrapping_add((0xfe2ce6e0u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((10)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (10)))) as u32)))));
        c = (c).wrapping_add((((((a) ^ (((d) | !(b)))))).wrapping_add((m[(6) as usize]))).wrapping_add((0xa3014314u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((15)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (15)))) as u32)))));
        b = (b).wrapping_add((((((d) ^ (((c) | !(a)))))).wrapping_add((m[(13) as usize]))).wrapping_add((((0x4e0811a1)) as u32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((21)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (21)))) as u32)))));
        a = (a).wrapping_add((((((c) ^ (((b) | !(d)))))).wrapping_add((m[(4) as usize]))).wrapping_add((0xf7537e82u32)));
        a = ((b)).wrapping_add(((((((a)) as u32).wrapping_shl(((6)) as u32)) | ((((a)) as u32).wrapping_shr((((32 - (6)))) as u32)))));
        d = (d).wrapping_add((((((b) ^ (((a) | !(c)))))).wrapping_add((m[(11) as usize]))).wrapping_add((0xbd3af235u32)));
        d = ((a)).wrapping_add(((((((d)) as u32).wrapping_shl(((10)) as u32)) | ((((d)) as u32).wrapping_shr((((32 - (10)))) as u32)))));
        c = (c).wrapping_add((((((a) ^ (((d) | !(b)))))).wrapping_add((m[(2) as usize]))).wrapping_add((((0x2ad7d2bb)) as u32)));
        c = ((d)).wrapping_add(((((((c)) as u32).wrapping_shl(((15)) as u32)) | ((((c)) as u32).wrapping_shr((((32 - (15)))) as u32)))));
        b = (b).wrapping_add((((((d) ^ (((c) | !(a)))))).wrapping_add((m[(9) as usize]))).wrapping_add((0xeb86d391u32)));
        b = ((c)).wrapping_add(((((((b)) as u32).wrapping_shl(((21)) as u32)) | ((((b)) as u32).wrapping_shr((((32 - (21)))) as u32)))));
        ctx.state[(0) as usize] = (ctx.state[(0) as usize]).wrapping_add(a);
        ctx.state[(1) as usize] = (ctx.state[(1) as usize]).wrapping_add(b);
        ctx.state[(2) as usize] = (ctx.state[(2) as usize]).wrapping_add(c);
        ctx.state[(3) as usize] = (ctx.state[(3) as usize]).wrapping_add(d);
    }

    pub fn md5_init_safe(ctx: &mut MD5_CTX) {
        ctx.datalen = ((0) as u32);
        ctx.bitlen = ((0) as u64);
        ctx.state[(0) as usize] = ((0x67452301) as u32);
        ctx.state[(1) as usize] = 0xEFCDAB89u32;
        ctx.state[(2) as usize] = 0x98BADCFEu32;
        ctx.state[(3) as usize] = ((0x10325476) as u32);
    }

    pub fn md5_update_safe(ctx: &mut MD5_CTX, data: &[u8], mut len: usize) {
        let mut i: usize = ((0) as usize);
        i = ((0) as usize);
        while (i < len) {
            ctx.data[(ctx.datalen) as usize] = data[i];
            ctx.datalen = (ctx.datalen).wrapping_add(1);
            if (ctx.datalen == ((64) as u32)) {
                md5_transform_safe(ctx, &{ let _tmp = ctx.data; _tmp });
                ctx.bitlen = (ctx.bitlen).wrapping_add(((512) as u64));
                ctx.datalen = ((0) as u32);
            }
            i = (i).wrapping_add(1);
        }
    }

    pub fn md5_final_safe(ctx: &mut MD5_CTX, hash: &mut [u8]) {
        let mut i: usize = ((0) as usize);
        i = ((ctx.datalen) as usize);
        if (ctx.datalen < ((56) as u32)) {
            ctx.data[(i) as usize] = ((0x80) as u8);
            i += 1;
            while (i < ((56) as usize)) {
                ctx.data[(i) as usize] = ((0x00) as u8);
                i += 1;
            }
        } else if (ctx.datalen >= ((56) as u32)) {
            ctx.data[(i) as usize] = ((0x80) as u8);
            i += 1;
            while (i < ((64) as usize)) {
                ctx.data[(i) as usize] = ((0x00) as u8);
                i += 1;
            }
            md5_transform_safe(ctx, &{ let _tmp = ctx.data; _tmp });
            ctx.data[..((56) as usize)].fill(Default::default());
        }
        ctx.bitlen = (ctx.bitlen).wrapping_add((((ctx.datalen).wrapping_mul(((8) as u32))) as u64));
        ctx.data[(56) as usize] = ((ctx.bitlen) as u8);
        ctx.data[(57) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((8) as u32)) as u8);
        ctx.data[(58) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((16) as u32)) as u8);
        ctx.data[(59) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((24) as u32)) as u8);
        ctx.data[(60) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((32) as u32)) as u8);
        ctx.data[(61) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((40) as u32)) as u8);
        ctx.data[(62) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((48) as u32)) as u8);
        ctx.data[(63) as usize] = ((((ctx.bitlen) as u64).wrapping_shr((56) as u32)) as u8);
        md5_transform_safe(ctx, &{ let _tmp = ctx.data; _tmp });
        i = ((0) as usize);
        while (i < ((4) as usize)) {
            hash[i] = ((((((ctx.state[(0) as usize]) as u32).wrapping_shr((((i).wrapping_mul(((8) as usize)))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[(i).wrapping_add(((4) as usize))] = ((((((ctx.state[(1) as usize]) as u32).wrapping_shr((((i).wrapping_mul(((8) as usize)))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[(i).wrapping_add(((8) as usize))] = ((((((ctx.state[(2) as usize]) as u32).wrapping_shr((((i).wrapping_mul(((8) as usize)))) as u32)) & ((0x000000ff) as u32))) as u8);
            hash[(i).wrapping_add(((12) as usize))] = ((((((ctx.state[(3) as usize]) as u32).wrapping_shr((((i).wrapping_mul(((8) as usize)))) as u32)) & ((0x000000ff) as u32))) as u8);
            i = (i).wrapping_add(1);
        }
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn md5_transform(ctx: *mut MD5_CTX, data: *const u8) {
    let ctx_ref = unsafe { &mut *ctx };
    let data_slice = unsafe { core::slice::from_raw_parts(data, 3usize) };
    safe_core::md5_transform_safe(ctx_ref, data_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn md5_init(ctx: *mut MD5_CTX) {
    let ctx_ref = unsafe { &mut *ctx };
    safe_core::md5_init_safe(ctx_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn md5_update(ctx: *mut MD5_CTX, data: *const u8, len: usize) {
    let ctx_ref = unsafe { &mut *ctx };
    let data_slice = unsafe { core::slice::from_raw_parts(data, 3usize) };
    safe_core::md5_update_safe(ctx_ref, data_slice, len)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn md5_final(ctx: *mut MD5_CTX, hash: *mut u8) {
    let ctx_ref = unsafe { &mut *ctx };
    let hash_slice = unsafe { core::slice::from_raw_parts_mut(hash, 3usize) };
    safe_core::md5_final_safe(ctx_ref, hash_slice)
}

