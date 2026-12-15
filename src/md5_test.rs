//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `md5_test`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type WORD = u32;
pub type BYTE = u8;

#[allow(unused_imports)]
pub use crate::md5::MD5_CTX;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;
    #[allow(unused_imports)]
    use crate::md5::safe_core::md5_final_safe;
    #[allow(unused_imports)]
    use crate::md5::safe_core::md5_init_safe;
    #[allow(unused_imports)]
    use crate::md5::safe_core::md5_update_safe;

    pub fn md5_test_safe() -> i32 {
        let mut text1: [u8; 1] = *b"\x00";
        let mut text2: [u8; 4] = *b"abc\x00";
        let mut text3_1: [u8; 32] = *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcde\x00";
        let mut text3_2: [u8; 32] = *b"fghijklmnopqrstuvwxyz0123456789\x00";
        let mut hash1: [u8; 16] = [((0xd4) as u8), ((0x1d) as u8), ((0x8c) as u8), ((0xd9) as u8), ((0x8f) as u8), ((0x00) as u8), ((0xb2) as u8), ((0x04) as u8), ((0xe9) as u8), ((0x80) as u8), ((0x09) as u8), ((0x98) as u8), ((0xec) as u8), ((0xf8) as u8), ((0x42) as u8), ((0x7e) as u8)];
        let mut hash2: [u8; 16] = [((0x90) as u8), ((0x01) as u8), ((0x50) as u8), ((0x98) as u8), ((0x3c) as u8), ((0xd2) as u8), ((0x4f) as u8), ((0xb0) as u8), ((0xd6) as u8), ((0x96) as u8), ((0x3f) as u8), ((0x7d) as u8), ((0x28) as u8), ((0xe1) as u8), ((0x7f) as u8), ((0x72) as u8)];
        let mut hash3: [u8; 16] = [((0xd1) as u8), ((0x74) as u8), ((0xab) as u8), ((0x98) as u8), ((0xd2) as u8), ((0x77) as u8), ((0xd9) as u8), ((0xf5) as u8), ((0xa5) as u8), ((0x61) as u8), ((0x1c) as u8), ((0x2c) as u8), ((0x9f) as u8), ((0x41) as u8), ((0x9d) as u8), ((0x9f) as u8)];
        let mut buf: [u8; 16] = [0; 16];
        let mut ctx: MD5_CTX = MD5_CTX::default();
        let mut pass: i32 = 1;
        md5_init_safe(&mut ctx);
        md5_update_safe(&mut ctx, &text1, ((((text1).iter().position(|&c| c == 0).unwrap_or((text1).len()) as i32)) as usize));
        md5_final_safe(&mut ctx, &mut buf);
        pass = i32::from(((pass) != 0 && (((if hash1[..((16) as usize)] == buf[..((16) as usize)] { 0 } else { 1 })) == 0)));
        md5_init_safe(&mut ctx);
        md5_update_safe(&mut ctx, &text2, ((((text2).iter().position(|&c| c == 0).unwrap_or((text2).len()) as i32)) as usize));
        md5_final_safe(&mut ctx, &mut buf);
        pass = i32::from(((pass) != 0 && (((if hash2[..((16) as usize)] == buf[..((16) as usize)] { 0 } else { 1 })) == 0)));
        md5_init_safe(&mut ctx);
        md5_update_safe(&mut ctx, &text3_1, ((((text3_1).iter().position(|&c| c == 0).unwrap_or((text3_1).len()) as i32)) as usize));
        md5_update_safe(&mut ctx, &text3_2, ((((text3_2).iter().position(|&c| c == 0).unwrap_or((text3_2).len()) as i32)) as usize));
        md5_final_safe(&mut ctx, &mut buf);
        pass = i32::from(((pass) != 0 && (((if hash3[..((16) as usize)] == buf[..((16) as usize)] { 0 } else { 1 })) == 0)));
        return (pass);
    }

    pub fn main_safe() -> i32 {
        ();
        return (0);
    }

}

#[no_mangle]
pub extern "C" fn md5_test() -> i32 {
    safe_core::md5_test_safe()
}

#[no_mangle]
pub extern "C" fn md5_test_main() -> i32 {
    safe_core::main_safe()
}

