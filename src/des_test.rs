//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `des_test`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type DES_MODE = u8;
pub type WORD = u32;
pub type BYTE = u8;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;
    #[allow(unused_imports)]
    use crate::des::safe_core::des_crypt_safe;
    #[allow(unused_imports)]
    use crate::des::safe_core::des_key_setup_safe;
    #[allow(unused_imports)]
    use crate::des::safe_core::three_des_crypt_safe;
    #[allow(unused_imports)]
    use crate::des::safe_core::three_des_key_setup_safe;

    pub const DES_ENCRYPT: u8 = 0;
    pub const DES_DECRYPT: u8 = 1;

    pub fn des_test_safe() -> i32 {
        let mut pt1: [u8; 8] = [((0x01) as u8), ((0x23) as u8), ((0x45) as u8), ((0x67) as u8), ((0x89) as u8), ((0xAB) as u8), ((0xCD) as u8), ((0xE7) as u8)];
        let mut pt2: [u8; 8] = [((0x01) as u8), ((0x23) as u8), ((0x45) as u8), ((0x67) as u8), ((0x89) as u8), ((0xAB) as u8), ((0xCD) as u8), ((0xEF) as u8)];
        let mut pt3: [u8; 8] = [((0x54) as u8), ((0x68) as u8), ((0x65) as u8), ((0x20) as u8), ((0x71) as u8), ((0x75) as u8), ((0x66) as u8), ((0x63) as u8)];
        let mut ct1: [u8; 8] = [((0xc9) as u8), ((0x57) as u8), ((0x44) as u8), ((0x25) as u8), ((0x6a) as u8), ((0x5e) as u8), ((0xd3) as u8), ((0x1d) as u8)];
        let mut ct2: [u8; 8] = [((0x85) as u8), ((0xe8) as u8), ((0x13) as u8), ((0x54) as u8), ((0x0f) as u8), ((0x0a) as u8), ((0xb4) as u8), ((0x05) as u8)];
        let mut ct3: [u8; 8] = [((0xc9) as u8), ((0x57) as u8), ((0x44) as u8), ((0x25) as u8), ((0x6a) as u8), ((0x5e) as u8), ((0xd3) as u8), ((0x1d) as u8)];
        let mut ct4: [u8; 8] = [((0xA8) as u8), ((0x26) as u8), ((0xFD) as u8), ((0x8C) as u8), ((0xE5) as u8), ((0x3B) as u8), ((0x85) as u8), ((0x5F) as u8)];
        let mut key1: [u8; 8] = [((0x01) as u8), ((0x23) as u8), ((0x45) as u8), ((0x67) as u8), ((0x89) as u8), ((0xAB) as u8), ((0xCD) as u8), ((0xEF) as u8)];
        let mut key2: [u8; 8] = [((0x13) as u8), ((0x34) as u8), ((0x57) as u8), ((0x79) as u8), ((0x9B) as u8), ((0xBC) as u8), ((0xDF) as u8), ((0xF1) as u8)];
        let mut three_key1: [u8; 24] = [((0x01) as u8), ((0x23) as u8), ((0x45) as u8), ((0x67) as u8), ((0x89) as u8), ((0xAB) as u8), ((0xCD) as u8), ((0xEF) as u8), ((0x01) as u8), ((0x23) as u8), ((0x45) as u8), ((0x67) as u8), ((0x89) as u8), ((0xAB) as u8), ((0xCD) as u8), ((0xEF) as u8), ((0x01) as u8), ((0x23) as u8), ((0x45) as u8), ((0x67) as u8), ((0x89) as u8), ((0xAB) as u8), ((0xCD) as u8), ((0xEF) as u8)];
        let mut three_key2: [u8; 24] = [((0x01) as u8), ((0x23) as u8), ((0x45) as u8), ((0x67) as u8), ((0x89) as u8), ((0xAB) as u8), ((0xCD) as u8), ((0xEF) as u8), ((0x23) as u8), ((0x45) as u8), ((0x67) as u8), ((0x89) as u8), ((0xAB) as u8), ((0xCD) as u8), ((0xEF) as u8), ((0x01) as u8), ((0x45) as u8), ((0x67) as u8), ((0x89) as u8), ((0xAB) as u8), ((0xCD) as u8), ((0xEF) as u8), ((0x01) as u8), ((0x23) as u8)];
        let mut schedule: [[u8; 6]; 16] = [[0; 6]; 16];
        let mut three_schedule: [[[u8; 6]; 16]; 3] = [[[0; 6]; 16]; 3];
        let mut buf: [u8; 8] = [0; 8];
        let mut pass: i32 = 1;
        des_key_setup_safe(&key1, &mut schedule, DES_ENCRYPT);
        des_crypt_safe(&pt1, &mut buf, &schedule);
        pass = i32::from(((pass) != 0 && (((if ct1[..((8) as usize)] == buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        des_key_setup_safe(&key1, &mut schedule, DES_DECRYPT);
        des_crypt_safe(&ct1, &mut buf, &schedule);
        pass = i32::from(((pass) != 0 && (((if pt1[..((8) as usize)] == buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        des_key_setup_safe(&key2, &mut schedule, DES_ENCRYPT);
        des_crypt_safe(&pt2, &mut buf, &schedule);
        pass = i32::from(((pass) != 0 && (((if ct2[..((8) as usize)] == buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        des_key_setup_safe(&key2, &mut schedule, DES_DECRYPT);
        des_crypt_safe(&ct2, &mut buf, &schedule);
        pass = i32::from(((pass) != 0 && (((if pt2[..((8) as usize)] == buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        three_des_key_setup_safe(&three_key1, &mut three_schedule, DES_ENCRYPT);
        three_des_crypt_safe(&pt1, &mut buf, &three_schedule);
        pass = i32::from(((pass) != 0 && (((if ct3[..((8) as usize)] == buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        three_des_key_setup_safe(&three_key1, &mut three_schedule, DES_DECRYPT);
        three_des_crypt_safe(&ct3, &mut buf, &three_schedule);
        pass = i32::from(((pass) != 0 && (((if pt1[..((8) as usize)] == buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        three_des_key_setup_safe(&three_key2, &mut three_schedule, DES_ENCRYPT);
        three_des_crypt_safe(&pt3, &mut buf, &three_schedule);
        pass = i32::from(((pass) != 0 && (((if ct4[..((8) as usize)] == buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        three_des_key_setup_safe(&three_key2, &mut three_schedule, DES_DECRYPT);
        three_des_crypt_safe(&ct4, &mut buf, &three_schedule);
        pass = i32::from(((pass) != 0 && (((if pt3[..((8) as usize)] == buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        return (pass);
    }

    pub fn main_safe() -> i32 {
        ();
        return (0);
    }

}

#[no_mangle]
pub extern "C" fn des_test() -> i32 {
    safe_core::des_test_safe()
}

#[no_mangle]
pub extern "C" fn des_test_main() -> i32 {
    safe_core::main_safe()
}

