//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `md2_test`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type BYTE = u8;

#[allow(unused_imports)]
pub use crate::md2::MD2_CTX;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;
    #[allow(unused_imports)]
    use crate::md2::safe_core::md2_final_safe;
    #[allow(unused_imports)]
    use crate::md2::safe_core::md2_init_safe;
    #[allow(unused_imports)]
    use crate::md2::safe_core::md2_update_safe;

    pub fn md2_test_safe() -> i32 {
        let mut text1: [u8; 4] = *b"abc\x00";
        let mut text2: [u8; 27] = *b"abcdefghijklmnopqrstuvwxyz\x00";
        let mut text3_1: [u8; 32] = *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcde\x00";
        let mut text3_2: [u8; 32] = *b"fghijklmnopqrstuvwxyz0123456789\x00";
        let mut hash1: [u8; 16] = [((0xda) as u8), ((0x85) as u8), ((0x3b) as u8), ((0x0d) as u8), ((0x3f) as u8), ((0x88) as u8), ((0xd9) as u8), ((0x9b) as u8), ((0x30) as u8), ((0x28) as u8), ((0x3a) as u8), ((0x69) as u8), ((0xe6) as u8), ((0xde) as u8), ((0xd6) as u8), ((0xbb) as u8)];
        let mut hash2: [u8; 16] = [((0x4e) as u8), ((0x8d) as u8), ((0xdf) as u8), ((0xf3) as u8), ((0x65) as u8), ((0x02) as u8), ((0x92) as u8), ((0xab) as u8), ((0x5a) as u8), ((0x41) as u8), ((0x08) as u8), ((0xc3) as u8), ((0xaa) as u8), ((0x47) as u8), ((0x94) as u8), ((0x0b) as u8)];
        let mut hash3: [u8; 16] = [((0xda) as u8), ((0x33) as u8), ((0xde) as u8), ((0xf2) as u8), ((0xa4) as u8), ((0x2d) as u8), ((0xf1) as u8), ((0x39) as u8), ((0x75) as u8), ((0x35) as u8), ((0x28) as u8), ((0x46) as u8), ((0xc3) as u8), ((0x03) as u8), ((0x38) as u8), ((0xcd) as u8)];
        let mut buf: [u8; 16] = [0; 16];
        let mut ctx: MD2_CTX = MD2_CTX::default();
        let mut pass: i32 = 1;
        md2_init_safe(&mut ctx);
        md2_update_safe(&mut ctx, &text1, ((((text1).iter().position(|&c| c == 0).unwrap_or((text1).len()) as i32)) as usize));
        md2_final_safe(&mut ctx, &mut buf);
        pass = i32::from(((pass) != 0 && (((if hash1[..((16) as usize)] == buf[..((16) as usize)] { 0 } else { 1 })) == 0)));
        md2_init_safe(&mut ctx);
        md2_update_safe(&mut ctx, &text2, ((((text2).iter().position(|&c| c == 0).unwrap_or((text2).len()) as i32)) as usize));
        md2_final_safe(&mut ctx, &mut buf);
        pass = i32::from(((pass) != 0 && (((if hash2[..((16) as usize)] == buf[..((16) as usize)] { 0 } else { 1 })) == 0)));
        md2_init_safe(&mut ctx);
        md2_update_safe(&mut ctx, &text3_1, ((((text3_1).iter().position(|&c| c == 0).unwrap_or((text3_1).len()) as i32)) as usize));
        md2_update_safe(&mut ctx, &text3_2, ((((text3_2).iter().position(|&c| c == 0).unwrap_or((text3_2).len()) as i32)) as usize));
        md2_final_safe(&mut ctx, &mut buf);
        pass = i32::from(((pass) != 0 && (((if hash3[..((16) as usize)] == buf[..((16) as usize)] { 0 } else { 1 })) == 0)));
        return (pass);
    }

    pub fn main_safe() -> i32 {
        ();
        return (0);
    }

}

#[no_mangle]
pub extern "C" fn md2_test() -> i32 {
    safe_core::md2_test_safe()
}

#[no_mangle]
pub extern "C" fn md2_test_main() -> i32 {
    safe_core::main_safe()
}

