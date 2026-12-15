//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `des`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type DES_MODE = u8;
pub type WORD = u32;
pub type BYTE = u8;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const DES_ENCRYPT: u8 = 0;
    pub const DES_DECRYPT: u8 = 1;

    pub const sbox1: [u8; 64] = [
	14,  4,  13,  1,   2, 15,  11,  8,   3, 10,   6, 12,   5,  9,   0,  7,
	 0, 15,   7,  4,  14,  2,  13,  1,  10,  6,  12, 11,   9,  5,   3,  8,
	 4,  1,  14,  8,  13,  6,   2, 11,  15, 12,   9,  7,   3, 10,   5,  0,
	15, 12,   8,  2,   4,  9,   1,  7,   5, 11,   3, 14,  10,  0,   6, 13
];

    pub const sbox2: [u8; 64] = [
	15,  1,   8, 14,   6, 11,   3,  4,   9,  7,   2, 13,  12,  0,   5, 10,
	 3, 13,   4,  7,  15,  2,   8, 14,  12,  0,   1, 10,   6,  9,  11,  5,
	 0, 14,   7, 11,  10,  4,  13,  1,   5,  8,  12,  6,   9,  3,   2, 15,
	13,  8,  10,  1,   3, 15,   4,  2,  11,  6,   7, 12,   0,  5,  14,  9
];

    pub const sbox3: [u8; 64] = [
	10,  0,   9, 14,   6,  3,  15,  5,   1, 13,  12,  7,  11,  4,   2,  8,
	13,  7,   0,  9,   3,  4,   6, 10,   2,  8,   5, 14,  12, 11,  15,  1,
	13,  6,   4,  9,   8, 15,   3,  0,  11,  1,   2, 12,   5, 10,  14,  7,
	 1, 10,  13,  0,   6,  9,   8,  7,   4, 15,  14,  3,  11,  5,   2, 12
];

    pub const sbox4: [u8; 64] = [
	 7, 13,  14,  3,   0,  6,   9, 10,   1,  2,   8,  5,  11, 12,   4, 15,
	13,  8,  11,  5,   6, 15,   0,  3,   4,  7,   2, 12,   1, 10,  14,  9,
	10,  6,   9,  0,  12, 11,   7, 13,  15,  1,   3, 14,   5,  2,   8,  4,
	 3, 15,   0,  6,  10,  1,  13,  8,   9,  4,   5, 11,  12,  7,   2, 14
];

    pub const sbox5: [u8; 64] = [
	 2, 12,   4,  1,   7, 10,  11,  6,   8,  5,   3, 15,  13,  0,  14,  9,
	14, 11,   2, 12,   4,  7,  13,  1,   5,  0,  15, 10,   3,  9,   8,  6,
	 4,  2,   1, 11,  10, 13,   7,  8,  15,  9,  12,  5,   6,  3,   0, 14,
	11,  8,  12,  7,   1, 14,   2, 13,   6, 15,   0,  9,  10,  4,   5,  3
];

    pub const sbox6: [u8; 64] = [
	12,  1,  10, 15,   9,  2,   6,  8,   0, 13,   3,  4,  14,  7,   5, 11,
	10, 15,   4,  2,   7, 12,   9,  5,   6,  1,  13, 14,   0, 11,   3,  8,
	 9, 14,  15,  5,   2,  8,  12,  3,   7,  0,   4, 10,   1, 13,  11,  6,
	 4,  3,   2, 12,   9,  5,  15, 10,  11, 14,   1,  7,   6,  0,   8, 13
];

    pub const sbox7: [u8; 64] = [
	 4, 11,   2, 14,  15,  0,   8, 13,   3, 12,   9,  7,   5, 10,   6,  1,
	13,  0,  11,  7,   4,  9,   1, 10,  14,  3,   5, 12,   2, 15,   8,  6,
	 1,  4,  11, 13,  12,  3,   7, 14,  10, 15,   6,  8,   0,  5,   9,  2,
	 6, 11,  13,  8,   1,  4,  10,  7,   9,  5,   0, 15,  14,  2,   3, 12
];

    pub const sbox8: [u8; 64] = [
	13,  2,   8,  4,   6, 15,  11,  1,  10,  9,   3, 14,   5,  0,  12,  7,
	 1, 15,  13,  8,  10,  3,   7,  4,  12,  5,   6, 11,   0, 14,   9,  2,
	 7, 11,   4,  1,   9, 12,  14,  2,   0,  6,  10, 13,  15,  3,   5,  8,
	 2,  1,  14,  7,   4, 10,   8, 13,  15, 12,   9,  0,   3,  5,   6, 11
];

    pub const key_rnd_shift: [u32; 16] = [1,1,2,2,2,2,2,2,1,2,2,2,2,2,2,1];

    pub const key_perm_c: [u32; 28] = [56,48,40,32,24,16,8,0,57,49,41,33,25,17,
	                             9,1,58,50,42,34,26,18,10,2,59,51,43,35];

    pub const key_perm_d: [u32; 28] = [62,54,46,38,30,22,14,6,61,53,45,37,29,21,
	                             13,5,60,52,44,36,28,20,12,4,27,19,11,3];

    pub const key_compression: [u32; 48] = [13,16,10,23,0,4,2,27,14,5,20,9,
	                                  22,18,11,3,25,7,15,6,26,19,12,1,
	                                  40,51,30,36,46,54,29,39,50,44,32,47,
	                                  43,48,38,55,33,52,45,41,49,35,28,31];

    pub fn IP_safe(state: &mut [u32], in_buf: &[u8]) {
        state[(0) as usize] = ((((((((((((((((((((((((((((((((((((((((((in_buf)[(((57) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((57) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((31)) as u32)) | (((((((((((in_buf)[(((49) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((49) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((30)) as u32))) | (((((((((((in_buf)[(((41) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((41) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((29)) as u32))) | (((((((((((in_buf)[(((33) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((33) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((28)) as u32))) | (((((((((((in_buf)[(((25) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((25) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((27)) as u32))) | (((((((((((in_buf)[(((17) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((17) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((26)) as u32))) | (((((((((((in_buf)[(((9) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((9) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((25)) as u32))) | (((((((((((in_buf)[(((1) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((1) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((24)) as u32))) | (((((((((((in_buf)[(((59) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((59) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((23)) as u32))) | (((((((((((in_buf)[(((51) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((51) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((22)) as u32))) | (((((((((((in_buf)[(((43) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((43) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((21)) as u32))) | (((((((((((in_buf)[(((35) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((35) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((20)) as u32))) | (((((((((((in_buf)[(((27) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((27) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((19)) as u32))) | (((((((((((in_buf)[(((19) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((19) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((18)) as u32))) | (((((((((((in_buf)[(((11) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((11) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((17)) as u32))) | (((((((((((in_buf)[(((3) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((3) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((16)) as u32))) | (((((((((((in_buf)[(((61) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((61) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((15)) as u32))) | (((((((((((in_buf)[(((53) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((53) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((14)) as u32))) | (((((((((((in_buf)[(((45) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((45) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((13)) as u32))) | (((((((((((in_buf)[(((37) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((37) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((12)) as u32))) | (((((((((((in_buf)[(((29) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((29) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((11)) as u32))) | (((((((((((in_buf)[(((21) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((21) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((10)) as u32))) | (((((((((((in_buf)[(((13) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((13) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((9)) as u32))) | (((((((((((in_buf)[(((5) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((5) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((8)) as u32))) | (((((((((((in_buf)[(((63) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((63) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((7)) as u32))) | (((((((((((in_buf)[(((55) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((55) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((6)) as u32))) | (((((((((((in_buf)[(((47) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((47) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((5)) as u32))) | (((((((((((in_buf)[(((39) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((39) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((4)) as u32))) | (((((((((((in_buf)[(((31) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((31) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((3)) as u32))) | (((((((((((in_buf)[(((23) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((23) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((2)) as u32))) | (((((((((((in_buf)[(((15) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((15) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((1)) as u32))) | (((((((((((in_buf)[(((7) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((7) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((0)) as u32)));
        state[(1) as usize] = ((((((((((((((((((((((((((((((((((((((((((in_buf)[(((56) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((56) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((31)) as u32)) | (((((((((((in_buf)[(((48) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((48) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((30)) as u32))) | (((((((((((in_buf)[(((40) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((40) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((29)) as u32))) | (((((((((((in_buf)[(((32) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((32) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((28)) as u32))) | (((((((((((in_buf)[(((24) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((24) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((27)) as u32))) | (((((((((((in_buf)[(((16) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((16) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((26)) as u32))) | (((((((((((in_buf)[(((8) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((8) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((25)) as u32))) | (((((((((((in_buf)[(((0) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((0) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((24)) as u32))) | (((((((((((in_buf)[(((58) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((58) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((23)) as u32))) | (((((((((((in_buf)[(((50) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((50) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((22)) as u32))) | (((((((((((in_buf)[(((42) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((42) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((21)) as u32))) | (((((((((((in_buf)[(((34) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((34) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((20)) as u32))) | (((((((((((in_buf)[(((26) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((26) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((19)) as u32))) | (((((((((((in_buf)[(((18) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((18) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((18)) as u32))) | (((((((((((in_buf)[(((10) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((10) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((17)) as u32))) | (((((((((((in_buf)[(((2) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((2) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((16)) as u32))) | (((((((((((in_buf)[(((60) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((60) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((15)) as u32))) | (((((((((((in_buf)[(((52) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((52) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((14)) as u32))) | (((((((((((in_buf)[(((44) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((44) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((13)) as u32))) | (((((((((((in_buf)[(((36) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((36) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((12)) as u32))) | (((((((((((in_buf)[(((28) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((28) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((11)) as u32))) | (((((((((((in_buf)[(((20) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((20) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((10)) as u32))) | (((((((((((in_buf)[(((12) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((12) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((9)) as u32))) | (((((((((((in_buf)[(((4) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((4) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((8)) as u32))) | (((((((((((in_buf)[(((62) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((62) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((7)) as u32))) | (((((((((((in_buf)[(((54) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((54) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((6)) as u32))) | (((((((((((in_buf)[(((46) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((46) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((5)) as u32))) | (((((((((((in_buf)[(((38) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((38) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((4)) as u32))) | (((((((((((in_buf)[(((30) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((30) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((3)) as u32))) | (((((((((((in_buf)[(((22) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((22) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((2)) as u32))) | (((((((((((in_buf)[(((14) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((14) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((1)) as u32))) | (((((((((((in_buf)[(((6) / 8)) as usize]) as u32)) as u32).wrapping_shr((((7 - (((6) % 8))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((0)) as u32)));
    }

    pub fn InvIP_safe(state: &mut [u32], in_buf: &mut [u8]) {
        in_buf[(0) as usize] = ((((((((((((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (7)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((7)) as u32)) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (7)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((6)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (15)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((5)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (15)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((4)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (23)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((3)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (23)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((2)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (31)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((1)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (31)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((0)) as u32)))) as u8);
        in_buf[(1) as usize] = ((((((((((((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (6)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((7)) as u32)) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (6)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((6)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (14)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((5)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (14)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((4)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (22)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((3)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (22)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((2)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (30)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((1)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (30)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((0)) as u32)))) as u8);
        in_buf[(2) as usize] = ((((((((((((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (5)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((7)) as u32)) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (5)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((6)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (13)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((5)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (13)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((4)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (21)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((3)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (21)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((2)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (29)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((1)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (29)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((0)) as u32)))) as u8);
        in_buf[(3) as usize] = ((((((((((((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (4)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((7)) as u32)) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (4)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((6)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (12)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((5)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (12)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((4)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (20)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((3)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (20)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((2)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (28)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((1)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (28)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((0)) as u32)))) as u8);
        in_buf[(4) as usize] = ((((((((((((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (3)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((7)) as u32)) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (3)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((6)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (11)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((5)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (11)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((4)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (19)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((3)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (19)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((2)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (27)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((1)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (27)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((0)) as u32)))) as u8);
        in_buf[(5) as usize] = ((((((((((((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (2)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((7)) as u32)) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (2)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((6)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (10)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((5)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (10)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((4)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (18)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((3)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (18)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((2)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (26)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((1)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (26)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((0)) as u32)))) as u8);
        in_buf[(6) as usize] = ((((((((((((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (1)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((7)) as u32)) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (1)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((6)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (9)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((5)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (9)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((4)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (17)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((3)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (17)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((2)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (25)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((1)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (25)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((0)) as u32)))) as u8);
        in_buf[(7) as usize] = ((((((((((((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (0)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((7)) as u32)) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (0)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((6)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (8)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((5)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (8)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((4)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (16)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((3)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (16)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((2)) as u32))) | (((((((((state[(1) as usize])) as u32).wrapping_shr((((31 - (24)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((1)) as u32))) | (((((((((state[(0) as usize])) as u32).wrapping_shr((((31 - (24)))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl(((0)) as u32)))) as u8);
    }

    pub fn f_safe(mut state: u32, key: &[u8]) -> u32 {
        let mut lrgstate: [u8; 6] = [0; 6];
        let mut t1: u32 = 0;
        let mut t2: u32 = 0;
        t1 = ((((((((((((((((((((state)) as u32).wrapping_shl(((31)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((0)) as u32)) | (((((state & 0xf0000000u32))) as u32).wrapping_shr((1) as u32))) | (((((((((state)) as u32).wrapping_shl(((4)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((5)) as u32))) | (((((((((state)) as u32).wrapping_shl(((3)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((6)) as u32))) | (((((state & ((0x0f000000) as u32)))) as u32).wrapping_shr((3) as u32))) | (((((((((state)) as u32).wrapping_shl(((8)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((11)) as u32))) | (((((((((state)) as u32).wrapping_shl(((7)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((12)) as u32))) | (((((state & ((0x00f00000) as u32)))) as u32).wrapping_shr((5) as u32))) | (((((((((state)) as u32).wrapping_shl(((12)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((17)) as u32))) | (((((((((state)) as u32).wrapping_shl(((11)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((18)) as u32))) | (((((state & ((0x000f0000) as u32)))) as u32).wrapping_shr((7) as u32))) | (((((((((state)) as u32).wrapping_shl(((16)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((23)) as u32)));
        t2 = ((((((((((((((((((((state)) as u32).wrapping_shl(((15)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((0)) as u32)) | (((((state & ((0x0000f000) as u32)))) as u32).wrapping_shl((15) as u32))) | (((((((((state)) as u32).wrapping_shl(((20)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((5)) as u32))) | (((((((((state)) as u32).wrapping_shl(((19)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((6)) as u32))) | (((((state & ((0x00000f00) as u32)))) as u32).wrapping_shl((13) as u32))) | (((((((((state)) as u32).wrapping_shl(((24)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((11)) as u32))) | (((((((((state)) as u32).wrapping_shl(((23)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((12)) as u32))) | (((((state & ((0x000000f0) as u32)))) as u32).wrapping_shl((11) as u32))) | (((((((((state)) as u32).wrapping_shl(((28)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((17)) as u32))) | (((((((((state)) as u32).wrapping_shl(((27)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((18)) as u32))) | (((((state & ((0x0000000f) as u32)))) as u32).wrapping_shl((9) as u32))) | (((((((((state)) as u32).wrapping_shl(((0)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((23)) as u32)));
        lrgstate[(0) as usize] = ((((((t1) as u32).wrapping_shr((24) as u32)) & ((0x000000ff) as u32))) as u8);
        lrgstate[(1) as usize] = ((((((t1) as u32).wrapping_shr((16) as u32)) & ((0x000000ff) as u32))) as u8);
        lrgstate[(2) as usize] = ((((((t1) as u32).wrapping_shr((8) as u32)) & ((0x000000ff) as u32))) as u8);
        lrgstate[(3) as usize] = ((((((t2) as u32).wrapping_shr((24) as u32)) & ((0x000000ff) as u32))) as u8);
        lrgstate[(4) as usize] = ((((((t2) as u32).wrapping_shr((16) as u32)) & ((0x000000ff) as u32))) as u8);
        lrgstate[(5) as usize] = ((((((t2) as u32).wrapping_shr((8) as u32)) & ((0x000000ff) as u32))) as u8);
        lrgstate[(0) as usize] ^= key[(0) as usize];
        lrgstate[(1) as usize] ^= key[(1) as usize];
        lrgstate[(2) as usize] ^= key[(2) as usize];
        lrgstate[(3) as usize] ^= key[(3) as usize];
        lrgstate[(4) as usize] ^= key[(4) as usize];
        lrgstate[(5) as usize] ^= key[(5) as usize];
        state = ((((((((((((((sbox1[(((((((((((lrgstate[(0) as usize]) as u32)) as u32).wrapping_shr((2) as u32)) & ((0x20) as u32))) | ((((((((((lrgstate[(0) as usize]) as u32)) as u32).wrapping_shr((2) as u32)) & ((0x1f) as u32)))) as u32).wrapping_shr((1) as u32))) | ((((((((((lrgstate[(0) as usize]) as u32)) as u32).wrapping_shr((2) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl((4) as u32))))) as usize])) as u32))) as u32).wrapping_shl((28) as u32)) | (((((((sbox2[((((((((((((((((lrgstate[(0) as usize]) as i32) & 0x03)) << (4)))) as u32) | (((((lrgstate[(1) as usize]) as u32)) as u32).wrapping_shr((4) as u32)))) & ((0x20) as u32))) | (((((((((((((((lrgstate[(0) as usize]) as i32) & 0x03)) << (4)))) as u32) | (((((lrgstate[(1) as usize]) as u32)) as u32).wrapping_shr((4) as u32)))) & ((0x1f) as u32)))) as u32).wrapping_shr((1) as u32))) | (((((((((((((((lrgstate[(0) as usize]) as i32) & 0x03)) << (4)))) as u32) | (((((lrgstate[(1) as usize]) as u32)) as u32).wrapping_shr((4) as u32)))) & ((0x01) as u32)))) as u32).wrapping_shl((4) as u32))))) as usize])) as u32))) as u32).wrapping_shl((24) as u32))) | (((((((sbox3[((((((((((((((((lrgstate[(1) as usize]) as i32) & 0x0f)) << (2)))) as u32) | (((((lrgstate[(2) as usize]) as u32)) as u32).wrapping_shr((6) as u32)))) & ((0x20) as u32))) | (((((((((((((((lrgstate[(1) as usize]) as i32) & 0x0f)) << (2)))) as u32) | (((((lrgstate[(2) as usize]) as u32)) as u32).wrapping_shr((6) as u32)))) & ((0x1f) as u32)))) as u32).wrapping_shr((1) as u32))) | (((((((((((((((lrgstate[(1) as usize]) as i32) & 0x0f)) << (2)))) as u32) | (((((lrgstate[(2) as usize]) as u32)) as u32).wrapping_shr((6) as u32)))) & ((0x01) as u32)))) as u32).wrapping_shl((4) as u32))))) as usize])) as u32))) as u32).wrapping_shl((20) as u32))) | (((((((sbox4[((((((((((lrgstate[(2) as usize]) as i32) & 0x3f)) & 0x20)) | ((((((((lrgstate[(2) as usize]) as i32) & 0x3f)) & 0x1f)) >> (1)))) | ((((((((lrgstate[(2) as usize]) as i32) & 0x3f)) & 0x01)) << (4)))))) as usize])) as u32))) as u32).wrapping_shl((16) as u32))) | (((((((sbox5[(((((((((((lrgstate[(3) as usize]) as u32)) as u32).wrapping_shr((2) as u32)) & ((0x20) as u32))) | ((((((((((lrgstate[(3) as usize]) as u32)) as u32).wrapping_shr((2) as u32)) & ((0x1f) as u32)))) as u32).wrapping_shr((1) as u32))) | ((((((((((lrgstate[(3) as usize]) as u32)) as u32).wrapping_shr((2) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl((4) as u32))))) as usize])) as u32))) as u32).wrapping_shl((12) as u32))) | (((((((sbox6[((((((((((((((((lrgstate[(3) as usize]) as i32) & 0x03)) << (4)))) as u32) | (((((lrgstate[(4) as usize]) as u32)) as u32).wrapping_shr((4) as u32)))) & ((0x20) as u32))) | (((((((((((((((lrgstate[(3) as usize]) as i32) & 0x03)) << (4)))) as u32) | (((((lrgstate[(4) as usize]) as u32)) as u32).wrapping_shr((4) as u32)))) & ((0x1f) as u32)))) as u32).wrapping_shr((1) as u32))) | (((((((((((((((lrgstate[(3) as usize]) as i32) & 0x03)) << (4)))) as u32) | (((((lrgstate[(4) as usize]) as u32)) as u32).wrapping_shr((4) as u32)))) & ((0x01) as u32)))) as u32).wrapping_shl((4) as u32))))) as usize])) as u32))) as u32).wrapping_shl((8) as u32))) | (((((sbox7[((((((((((((((((lrgstate[(4) as usize]) as i32) & 0x0f)) << (2)))) as u32) | (((((lrgstate[(5) as usize]) as u32)) as u32).wrapping_shr((6) as u32)))) & ((0x20) as u32))) | (((((((((((((((lrgstate[(4) as usize]) as i32) & 0x0f)) << (2)))) as u32) | (((((lrgstate[(5) as usize]) as u32)) as u32).wrapping_shr((6) as u32)))) & ((0x1f) as u32)))) as u32).wrapping_shr((1) as u32))) | (((((((((((((((lrgstate[(4) as usize]) as i32) & 0x0f)) << (2)))) as u32) | (((((lrgstate[(5) as usize]) as u32)) as u32).wrapping_shr((6) as u32)))) & ((0x01) as u32)))) as u32).wrapping_shl((4) as u32))))) as usize]) as u32)) as u32).wrapping_shl((4) as u32))) | ((sbox8[((((((((((lrgstate[(5) as usize]) as i32) & 0x3f)) & 0x20)) | ((((((((lrgstate[(5) as usize]) as i32) & 0x3f)) & 0x1f)) >> (1)))) | ((((((((lrgstate[(5) as usize]) as i32) & 0x3f)) & 0x01)) << (4)))))) as usize]) as u32));
        state = ((((((((((((((((((((((((((((((((((((((((state)) as u32).wrapping_shl(((15)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((0)) as u32)) | (((((((((state)) as u32).wrapping_shl(((6)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((1)) as u32))) | (((((((((state)) as u32).wrapping_shl(((19)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((2)) as u32))) | (((((((((state)) as u32).wrapping_shl(((20)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((3)) as u32))) | (((((((((state)) as u32).wrapping_shl(((28)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((4)) as u32))) | (((((((((state)) as u32).wrapping_shl(((11)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((5)) as u32))) | (((((((((state)) as u32).wrapping_shl(((27)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((6)) as u32))) | (((((((((state)) as u32).wrapping_shl(((16)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((7)) as u32))) | (((((((((state)) as u32).wrapping_shl(((0)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((8)) as u32))) | (((((((((state)) as u32).wrapping_shl(((14)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((9)) as u32))) | (((((((((state)) as u32).wrapping_shl(((22)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((10)) as u32))) | (((((((((state)) as u32).wrapping_shl(((25)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((11)) as u32))) | (((((((((state)) as u32).wrapping_shl(((4)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((12)) as u32))) | (((((((((state)) as u32).wrapping_shl(((17)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((13)) as u32))) | (((((((((state)) as u32).wrapping_shl(((30)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((14)) as u32))) | (((((((((state)) as u32).wrapping_shl(((9)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((15)) as u32))) | (((((((((state)) as u32).wrapping_shl(((1)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((16)) as u32))) | (((((((((state)) as u32).wrapping_shl(((7)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((17)) as u32))) | (((((((((state)) as u32).wrapping_shl(((23)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((18)) as u32))) | (((((((((state)) as u32).wrapping_shl(((13)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((19)) as u32))) | (((((((((state)) as u32).wrapping_shl(((31)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((20)) as u32))) | (((((((((state)) as u32).wrapping_shl(((26)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((21)) as u32))) | (((((((((state)) as u32).wrapping_shl(((2)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((22)) as u32))) | (((((((((state)) as u32).wrapping_shl(((8)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((23)) as u32))) | (((((((((state)) as u32).wrapping_shl(((18)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((24)) as u32))) | (((((((((state)) as u32).wrapping_shl(((12)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((25)) as u32))) | (((((((((state)) as u32).wrapping_shl(((29)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((26)) as u32))) | (((((((((state)) as u32).wrapping_shl(((5)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((27)) as u32))) | (((((((((state)) as u32).wrapping_shl(((21)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((28)) as u32))) | (((((((((state)) as u32).wrapping_shl(((10)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((29)) as u32))) | (((((((((state)) as u32).wrapping_shl(((3)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((30)) as u32))) | (((((((((state)) as u32).wrapping_shl(((24)) as u32)) & 0x80000000u32))) as u32).wrapping_shr(((31)) as u32)));
        return (state);
    }

    pub fn des_key_setup_safe(key: &[u8], schedule: &mut [[u8; 6]], mut mode: u8) {
        let mut i: u32 = 0;
        let mut j: u32 = 0;
        let mut to_gen: u32 = 0;
        let mut C: u32 = 0;
        let mut D: u32 = 0;
        i = ((0) as u32);
        j = ((31) as u32);
        C = ((0) as u32);
        while (i < ((28) as u32)) {
            C |= (((((((((((key)[(((key_perm_c[(i) as usize]) / ((8) as u32))) as usize]) as u32)) as u32).wrapping_shr((((((7) as u32)).wrapping_sub((((key_perm_c[(i) as usize]) % ((8) as u32)))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((j)) as u32));
            i = (i).wrapping_add(1);
            j = (j).wrapping_sub(1);
        }
        i = ((0) as u32);
        j = ((31) as u32);
        D = ((0) as u32);
        while (i < ((28) as u32)) {
            D |= (((((((((((key)[(((key_perm_d[(i) as usize]) / ((8) as u32))) as usize]) as u32)) as u32).wrapping_shr((((((7) as u32)).wrapping_sub((((key_perm_d[(i) as usize]) % ((8) as u32)))))) as u32)) & ((0x01) as u32)))) as u32).wrapping_shl(((j)) as u32));
            i = (i).wrapping_add(1);
            j = (j).wrapping_sub(1);
        }
        i = ((0) as u32);
        while (i < ((16) as u32)) {
            C = ((((((C) as u32).wrapping_shl((key_rnd_shift[(i) as usize]) as u32)) | (((C) as u32).wrapping_shr((((((28) as u32)).wrapping_sub(key_rnd_shift[(i) as usize]))) as u32)))) & 0xfffffff0u32);
            D = ((((((D) as u32).wrapping_shl((key_rnd_shift[(i) as usize]) as u32)) | (((D) as u32).wrapping_shr((((((28) as u32)).wrapping_sub(key_rnd_shift[(i) as usize]))) as u32)))) & 0xfffffff0u32);
            if (((mode) as i32) == ((DES_DECRYPT) as i32)) {
                to_gen = (((15) as u32)).wrapping_sub(i);
            } else {
                to_gen = i;
            }
            j = ((0) as u32);
            while (j < ((6) as u32)) {
                schedule[(to_gen) as usize][(j) as usize] = ((0) as u8);
                j = (j).wrapping_add(1);
            }
            j = ((0) as u32);
            while (j < ((24) as u32)) {
                schedule[(to_gen) as usize][((j / ((8) as u32))) as usize] |= (((((((((((C)) as u32).wrapping_shr((((((31) as u32)).wrapping_sub((key_compression[(j) as usize])))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl((((((7) as u32)).wrapping_sub(((j % ((8) as u32)))))) as u32))) as u8);
                j = (j).wrapping_add(1);
            }
            while (j < ((48) as u32)) {
                schedule[(to_gen) as usize][((j / ((8) as u32))) as usize] |= (((((((((((D)) as u32).wrapping_shr((((((31) as u32)).wrapping_sub(((key_compression[(j) as usize]).wrapping_sub(((28) as u32)))))) as u32)) & ((0x00000001) as u32)))) as u32).wrapping_shl((((((7) as u32)).wrapping_sub(((j % ((8) as u32)))))) as u32))) as u8);
                j = (j).wrapping_add(1);
            }
            i = (i).wrapping_add(1);
        }
    }

    pub fn des_crypt_safe(in_buf: &[u8], out: &mut [u8], key: &[[u8; 6]]) {
        let mut state: [u32; 2] = [0; 2];
        let mut idx: u32 = 0;
        let mut t: u32 = 0;
        IP_safe(&mut state, in_buf);
        idx = ((0) as u32);
        while (idx < ((15) as u32)) {
            t = state[(1) as usize];
            state[(1) as usize] = (f_safe(state[(1) as usize], &key[(idx) as usize]) ^ state[(0) as usize]);
            state[(0) as usize] = t;
            idx = (idx).wrapping_add(1);
        }
        state[(0) as usize] = (f_safe(state[(1) as usize], &key[(15) as usize]) ^ state[(0) as usize]);
        InvIP_safe(&mut state, out);
    }

    pub fn three_des_key_setup_safe(key: &[u8], schedule: &mut [[[u8; 6]; 16]], mut mode: u8) {
        if (((mode) as i32) == ((DES_ENCRYPT) as i32)) {
            des_key_setup_safe(&key[(0) as usize..], &mut schedule[(0) as usize], mode);
            des_key_setup_safe(&key[(8) as usize..], &mut schedule[(1) as usize], u8::from(((mode) == 0)));
            des_key_setup_safe(&key[(16) as usize..], &mut schedule[(2) as usize], mode);
        } else {
            des_key_setup_safe(&key[(16) as usize..], &mut schedule[(0) as usize], mode);
            des_key_setup_safe(&key[(8) as usize..], &mut schedule[(1) as usize], u8::from(((mode) == 0)));
            des_key_setup_safe(&key[(0) as usize..], &mut schedule[(2) as usize], mode);
        }
    }

    pub fn three_des_crypt_safe(in_buf: &[u8], out: &mut [u8], key: &[[[u8; 6]; 16]]) {
        des_crypt_safe(in_buf, out, &key[(0) as usize]);
        des_crypt_safe(&({ let __src = &(out); let mut __buf = [0; 4096]; let __n = __src.len().min(4096); __buf[..__n].copy_from_slice(&__src[..__n]); __buf }), out, &key[(1) as usize]);
        des_crypt_safe(&({ let __src = &(out); let mut __buf = [0; 4096]; let __n = __src.len().min(4096); __buf[..__n].copy_from_slice(&__src[..__n]); __buf }), out, &key[(2) as usize]);
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn IP(state: *mut u32, in_buf: *const u8) {
    let state_slice = unsafe { core::slice::from_raw_parts_mut(state, 3usize) };
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    safe_core::IP_safe(state_slice, in_buf_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn InvIP(state: *mut u32, in_buf: *mut u8) {
    let state_slice = unsafe { core::slice::from_raw_parts_mut(state, 3usize) };
    let in_buf_slice = unsafe { core::slice::from_raw_parts_mut(in_buf, 3usize) };
    safe_core::InvIP_safe(state_slice, in_buf_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn f(state: u32, key: *const u8) -> u32 {
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    safe_core::f_safe(state, key_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn des_key_setup(key: *const u8, schedule: *mut [u8; 6], mode: u8) {
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let schedule_slice = unsafe { core::slice::from_raw_parts_mut(schedule, 3usize) };
    safe_core::des_key_setup_safe(key_slice, schedule_slice, mode)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn des_crypt(in_buf: *const u8, out: *mut u8, key: *const [u8; 6]) {
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    safe_core::des_crypt_safe(in_buf_slice, out_slice, key_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn three_des_key_setup(key: *const u8, schedule: *mut [[u8; 6]; 16], mode: u8) {
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let schedule_slice = unsafe { core::slice::from_raw_parts_mut(schedule, 3usize) };
    safe_core::three_des_key_setup_safe(key_slice, schedule_slice, mode)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn three_des_crypt(in_buf: *const u8, out: *mut u8, key: *const [[u8; 6]; 16]) {
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    safe_core::three_des_crypt_safe(in_buf_slice, out_slice, key_slice)
}

