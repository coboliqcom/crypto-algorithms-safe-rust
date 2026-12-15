//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `sha256_test`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type WORD = u32;
pub type BYTE = u8;

#[allow(unused_imports)]
pub use crate::sha256::SHA256_CTX;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;
    #[allow(unused_imports)]
    use crate::sha256::safe_core::sha256_final_safe;
    #[allow(unused_imports)]
    use crate::sha256::safe_core::sha256_init_safe;
    #[allow(unused_imports)]
    use crate::sha256::safe_core::sha256_update_safe;

    pub fn sha256_test_safe() -> i32 {
        let mut text1: [u8; 4] = *b"abc\x00";
        let mut text2: [u8; 57] = *b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq\x00";
        let mut text3: [u8; 11] = *b"aaaaaaaaaa\x00";
        let mut hash1: [u8; 32] = [((0xba) as u8), ((0x78) as u8), ((0x16) as u8), ((0xbf) as u8), ((0x8f) as u8), ((0x01) as u8), ((0xcf) as u8), ((0xea) as u8), ((0x41) as u8), ((0x41) as u8), ((0x40) as u8), ((0xde) as u8), ((0x5d) as u8), ((0xae) as u8), ((0x22) as u8), ((0x23) as u8), ((0xb0) as u8), ((0x03) as u8), ((0x61) as u8), ((0xa3) as u8), ((0x96) as u8), ((0x17) as u8), ((0x7a) as u8), ((0x9c) as u8), ((0xb4) as u8), ((0x10) as u8), ((0xff) as u8), ((0x61) as u8), ((0xf2) as u8), ((0x00) as u8), ((0x15) as u8), ((0xad) as u8)];
        let mut hash2: [u8; 32] = [((0x24) as u8), ((0x8d) as u8), ((0x6a) as u8), ((0x61) as u8), ((0xd2) as u8), ((0x06) as u8), ((0x38) as u8), ((0xb8) as u8), ((0xe5) as u8), ((0xc0) as u8), ((0x26) as u8), ((0x93) as u8), ((0x0c) as u8), ((0x3e) as u8), ((0x60) as u8), ((0x39) as u8), ((0xa3) as u8), ((0x3c) as u8), ((0xe4) as u8), ((0x59) as u8), ((0x64) as u8), ((0xff) as u8), ((0x21) as u8), ((0x67) as u8), ((0xf6) as u8), ((0xec) as u8), ((0xed) as u8), ((0xd4) as u8), ((0x19) as u8), ((0xdb) as u8), ((0x06) as u8), ((0xc1) as u8)];
        let mut hash3: [u8; 32] = [((0xcd) as u8), ((0xc7) as u8), ((0x6e) as u8), ((0x5c) as u8), ((0x99) as u8), ((0x14) as u8), ((0xfb) as u8), ((0x92) as u8), ((0x81) as u8), ((0xa1) as u8), ((0xc7) as u8), ((0xe2) as u8), ((0x84) as u8), ((0xd7) as u8), ((0x3e) as u8), ((0x67) as u8), ((0xf1) as u8), ((0x80) as u8), ((0x9a) as u8), ((0x48) as u8), ((0xa4) as u8), ((0x97) as u8), ((0x20) as u8), ((0x0e) as u8), ((0x04) as u8), ((0x6d) as u8), ((0x39) as u8), ((0xcc) as u8), ((0xc7) as u8), ((0x11) as u8), ((0x2c) as u8), ((0xd0) as u8)];
        let mut buf: [u8; 32] = [0; 32];
        let mut ctx: SHA256_CTX = SHA256_CTX::default();
        let mut idx: i32 = 0;
        let mut pass: i32 = 1;
        sha256_init_safe(&mut ctx);
        sha256_update_safe(&mut ctx, &text1, ((((text1).iter().position(|&c| c == 0).unwrap_or((text1).len()) as i32)) as usize));
        sha256_final_safe(&mut ctx, &mut buf);
        pass = i32::from(((pass) != 0 && (((if hash1[..((32) as usize)] == buf[..((32) as usize)] { 0 } else { 1 })) == 0)));
        sha256_init_safe(&mut ctx);
        sha256_update_safe(&mut ctx, &text2, ((((text2).iter().position(|&c| c == 0).unwrap_or((text2).len()) as i32)) as usize));
        sha256_final_safe(&mut ctx, &mut buf);
        pass = i32::from(((pass) != 0 && (((if hash2[..((32) as usize)] == buf[..((32) as usize)] { 0 } else { 1 })) == 0)));
        sha256_init_safe(&mut ctx);
        idx = 0;
        while (idx < 100000) {
            sha256_update_safe(&mut ctx, &text3, ((((text3).iter().position(|&c| c == 0).unwrap_or((text3).len()) as i32)) as usize));
            idx += 1;
        }
        sha256_final_safe(&mut ctx, &mut buf);
        pass = i32::from(((pass) != 0 && (((if hash3[..((32) as usize)] == buf[..((32) as usize)] { 0 } else { 1 })) == 0)));
        return (pass);
    }

    pub fn main_safe() -> i32 {
        ();
        return (0);
    }

}

#[no_mangle]
pub extern "C" fn sha256_test() -> i32 {
    safe_core::sha256_test_safe()
}

#[no_mangle]
pub extern "C" fn sha256_test_main() -> i32 {
    safe_core::main_safe()
}

