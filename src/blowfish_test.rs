//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `blowfish_test`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type WORD = u32;
pub type BYTE = u8;

#[allow(unused_imports)]
pub use crate::blowfish::BLOWFISH_KEY;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;
    #[allow(unused_imports)]
    use crate::blowfish::safe_core::blowfish_decrypt_safe;
    #[allow(unused_imports)]
    use crate::blowfish::safe_core::blowfish_encrypt_safe;
    #[allow(unused_imports)]
    use crate::blowfish::safe_core::blowfish_key_setup_safe;

    pub fn blowfish_test_safe() -> i32 {
        let mut key1: [u8; 8] = [((0x00) as u8), ((0x00) as u8), ((0x00) as u8), ((0x00) as u8), ((0x00) as u8), ((0x00) as u8), ((0x00) as u8), ((0x00) as u8)];
        let mut key2: [u8; 8] = [((0xff) as u8), ((0xff) as u8), ((0xff) as u8), ((0xff) as u8), ((0xff) as u8), ((0xff) as u8), ((0xff) as u8), ((0xff) as u8)];
        let mut key3: [u8; 24] = [((0xF0) as u8), ((0xE1) as u8), ((0xD2) as u8), ((0xC3) as u8), ((0xB4) as u8), ((0xA5) as u8), ((0x96) as u8), ((0x87) as u8), ((0x78) as u8), ((0x69) as u8), ((0x5A) as u8), ((0x4B) as u8), ((0x3C) as u8), ((0x2D) as u8), ((0x1E) as u8), ((0x0F) as u8), ((0x00) as u8), ((0x11) as u8), ((0x22) as u8), ((0x33) as u8), ((0x44) as u8), ((0x55) as u8), ((0x66) as u8), ((0x77) as u8)];
        let mut p1: [u8; 8] = [((0x00) as u8), ((0x00) as u8), ((0x00) as u8), ((0x00) as u8), ((0x00) as u8), ((0x00) as u8), ((0x00) as u8), ((0x00) as u8)];
        let mut p2: [u8; 8] = [((0xff) as u8), ((0xff) as u8), ((0xff) as u8), ((0xff) as u8), ((0xff) as u8), ((0xff) as u8), ((0xff) as u8), ((0xff) as u8)];
        let mut p3: [u8; 8] = [((0xFE) as u8), ((0xDC) as u8), ((0xBA) as u8), ((0x98) as u8), ((0x76) as u8), ((0x54) as u8), ((0x32) as u8), ((0x10) as u8)];
        let mut c1: [u8; 8] = [((0x4e) as u8), ((0xf9) as u8), ((0x97) as u8), ((0x45) as u8), ((0x61) as u8), ((0x98) as u8), ((0xdd) as u8), ((0x78) as u8)];
        let mut c2: [u8; 8] = [((0x51) as u8), ((0x86) as u8), ((0x6f) as u8), ((0xd5) as u8), ((0xb8) as u8), ((0x5e) as u8), ((0xcb) as u8), ((0x8a) as u8)];
        let mut c3: [u8; 8] = [((0x05) as u8), ((0x04) as u8), ((0x4b) as u8), ((0x62) as u8), ((0xfa) as u8), ((0x52) as u8), ((0xd0) as u8), ((0x80) as u8)];
        let mut enc_buf: [u8; 8] = [0; 8];
        let mut key: BLOWFISH_KEY = BLOWFISH_KEY::default();
        let mut pass: i32 = 1;
        blowfish_key_setup_safe(&key1, &mut key, ((8) as usize));
        blowfish_encrypt_safe(&p1, &mut enc_buf, &key);
        pass = i32::from(((pass) != 0 && (((if c1[..((8) as usize)] == enc_buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        blowfish_decrypt_safe(&c1, &mut enc_buf, &key);
        pass = i32::from(((pass) != 0 && (((if p1[..((8) as usize)] == enc_buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        blowfish_key_setup_safe(&key2, &mut key, ((8) as usize));
        blowfish_encrypt_safe(&p2, &mut enc_buf, &key);
        pass = i32::from(((pass) != 0 && (((if c2[..((8) as usize)] == enc_buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        blowfish_decrypt_safe(&c2, &mut enc_buf, &key);
        pass = i32::from(((pass) != 0 && (((if p2[..((8) as usize)] == enc_buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        blowfish_key_setup_safe(&key3, &mut key, ((24) as usize));
        blowfish_encrypt_safe(&p3, &mut enc_buf, &key);
        pass = i32::from(((pass) != 0 && (((if c3[..((8) as usize)] == enc_buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        blowfish_decrypt_safe(&c3, &mut enc_buf, &key);
        pass = i32::from(((pass) != 0 && (((if p3[..((8) as usize)] == enc_buf[..((8) as usize)] { 0 } else { 1 })) == 0)));
        return (pass);
    }

    pub fn main_safe() -> i32 {
        ();
        return (0);
    }

}

#[no_mangle]
pub extern "C" fn blowfish_test() -> i32 {
    safe_core::blowfish_test_safe()
}

#[no_mangle]
pub extern "C" fn blowfish_test_main() -> i32 {
    safe_core::main_safe()
}

