//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `sha1_test`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type BYTE = u8;
pub type WORD = u32;

#[allow(unused_imports)]
pub use crate::sha1::SHA1_CTX;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;
    #[allow(unused_imports)]
    use crate::sha1::safe_core::sha1_final_safe;
    #[allow(unused_imports)]
    use crate::sha1::safe_core::sha1_init_safe;
    #[allow(unused_imports)]
    use crate::sha1::safe_core::sha1_update_safe;

    pub fn sha1_test_safe() -> i32 {
        let mut text1: [u8; 4] = *b"abc\x00";
        let mut text2: [u8; 57] = *b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq\x00";
        let mut text3: [u8; 11] = *b"aaaaaaaaaa\x00";
        let mut hash1: [u8; 20] = [((0xa9) as u8), ((0x99) as u8), ((0x3e) as u8), ((0x36) as u8), ((0x47) as u8), ((0x06) as u8), ((0x81) as u8), ((0x6a) as u8), ((0xba) as u8), ((0x3e) as u8), ((0x25) as u8), ((0x71) as u8), ((0x78) as u8), ((0x50) as u8), ((0xc2) as u8), ((0x6c) as u8), ((0x9c) as u8), ((0xd0) as u8), ((0xd8) as u8), ((0x9d) as u8)];
        let mut hash2: [u8; 20] = [((0x84) as u8), ((0x98) as u8), ((0x3e) as u8), ((0x44) as u8), ((0x1c) as u8), ((0x3b) as u8), ((0xd2) as u8), ((0x6e) as u8), ((0xba) as u8), ((0xae) as u8), ((0x4a) as u8), ((0xa1) as u8), ((0xf9) as u8), ((0x51) as u8), ((0x29) as u8), ((0xe5) as u8), ((0xe5) as u8), ((0x46) as u8), ((0x70) as u8), ((0xf1) as u8)];
        let mut hash3: [u8; 20] = [((0x34) as u8), ((0xaa) as u8), ((0x97) as u8), ((0x3c) as u8), ((0xd4) as u8), ((0xc4) as u8), ((0xda) as u8), ((0xa4) as u8), ((0xf6) as u8), ((0x1e) as u8), ((0xeb) as u8), ((0x2b) as u8), ((0xdb) as u8), ((0xad) as u8), ((0x27) as u8), ((0x31) as u8), ((0x65) as u8), ((0x34) as u8), ((0x01) as u8), ((0x6f) as u8)];
        let mut buf: [u8; 20] = [0; 20];
        let mut idx: i32 = 0;
        let mut ctx: SHA1_CTX = SHA1_CTX::default();
        let mut pass: i32 = 1;
        sha1_init_safe(&mut ctx);
        sha1_update_safe(&mut ctx, &text1, ((((text1).iter().position(|&c| c == 0).unwrap_or((text1).len()) as i32)) as usize));
        sha1_final_safe(&mut ctx, &mut buf);
        pass = i32::from(((pass) != 0 && (((if hash1[..((20) as usize)] == buf[..((20) as usize)] { 0 } else { 1 })) == 0)));
        sha1_init_safe(&mut ctx);
        sha1_update_safe(&mut ctx, &text2, ((((text2).iter().position(|&c| c == 0).unwrap_or((text2).len()) as i32)) as usize));
        sha1_final_safe(&mut ctx, &mut buf);
        pass = i32::from(((pass) != 0 && (((if hash2[..((20) as usize)] == buf[..((20) as usize)] { 0 } else { 1 })) == 0)));
        sha1_init_safe(&mut ctx);
        idx = 0;
        while (idx < 100000) {
            sha1_update_safe(&mut ctx, &text3, ((((text3).iter().position(|&c| c == 0).unwrap_or((text3).len()) as i32)) as usize));
            idx += 1;
        }
        sha1_final_safe(&mut ctx, &mut buf);
        pass = i32::from(((pass) != 0 && (((if hash3[..((20) as usize)] == buf[..((20) as usize)] { 0 } else { 1 })) == 0)));
        return (pass);
    }

    pub fn main_safe() -> i32 {
        ();
        return (0);
    }

}

#[no_mangle]
pub extern "C" fn sha1_test() -> i32 {
    safe_core::sha1_test_safe()
}

#[no_mangle]
pub extern "C" fn sha1_test_main() -> i32 {
    safe_core::main_safe()
}

