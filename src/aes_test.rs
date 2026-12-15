//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `aes_test`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type WORD = u32;
pub type BYTE = u8;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;
    #[allow(unused_imports)]
    use crate::aes::safe_core::aes_decrypt_cbc_safe;
    #[allow(unused_imports)]
    use crate::aes::safe_core::aes_decrypt_ccm_safe;
    #[allow(unused_imports)]
    use crate::aes::safe_core::aes_decrypt_ctr_safe;
    #[allow(unused_imports)]
    use crate::aes::safe_core::aes_decrypt_safe;
    #[allow(unused_imports)]
    use crate::aes::safe_core::aes_encrypt_cbc_safe;
    #[allow(unused_imports)]
    use crate::aes::safe_core::aes_encrypt_ccm_safe;
    #[allow(unused_imports)]
    use crate::aes::safe_core::aes_encrypt_ctr_safe;
    #[allow(unused_imports)]
    use crate::aes::safe_core::aes_encrypt_safe;
    #[allow(unused_imports)]
    use crate::aes::safe_core::aes_key_setup_safe;

    pub fn print_hex_safe(str: &mut [u8], len: i32) {
        let mut idx: i32 = 0;
        idx = 0;
        while (idx < len) {
            ();
            idx += 1;
        }
    }

    pub fn aes_ecb_test_safe() -> i32 {
        let mut key_schedule: [u32; 60] = [0; 60];
        let mut idx: u32 = 0;
        let mut enc_buf: [u8; 128] = [0; 128];
        let mut plaintext: [[u8; 16]; 2] = [[((0x6b) as u8), ((0xc1) as u8), ((0xbe) as u8), ((0xe2) as u8), ((0x2e) as u8), ((0x40) as u8), ((0x9f) as u8), ((0x96) as u8), ((0xe9) as u8), ((0x3d) as u8), ((0x7e) as u8), ((0x11) as u8), ((0x73) as u8), ((0x93) as u8), ((0x17) as u8), ((0x2a) as u8)], [((0xae) as u8), ((0x2d) as u8), ((0x8a) as u8), ((0x57) as u8), ((0x1e) as u8), ((0x03) as u8), ((0xac) as u8), ((0x9c) as u8), ((0x9e) as u8), ((0xb7) as u8), ((0x6f) as u8), ((0xac) as u8), ((0x45) as u8), ((0xaf) as u8), ((0x8e) as u8), ((0x51) as u8)]];
        let mut ciphertext: [[u8; 16]; 2] = [[((0xf3) as u8), ((0xee) as u8), ((0xd1) as u8), ((0xbd) as u8), ((0xb5) as u8), ((0xd2) as u8), ((0xa0) as u8), ((0x3c) as u8), ((0x06) as u8), ((0x4b) as u8), ((0x5a) as u8), ((0x7e) as u8), ((0x3d) as u8), ((0xb1) as u8), ((0x81) as u8), ((0xf8) as u8)], [((0x59) as u8), ((0x1c) as u8), ((0xcb) as u8), ((0x10) as u8), ((0xd4) as u8), ((0x10) as u8), ((0xed) as u8), ((0x26) as u8), ((0xdc) as u8), ((0x5b) as u8), ((0xa7) as u8), ((0x4a) as u8), ((0x31) as u8), ((0x36) as u8), ((0x28) as u8), ((0x70) as u8)]];
        let mut key: [[u8; 32]; 1] = [[((0x60) as u8), ((0x3d) as u8), ((0xeb) as u8), ((0x10) as u8), ((0x15) as u8), ((0xca) as u8), ((0x71) as u8), ((0xbe) as u8), ((0x2b) as u8), ((0x73) as u8), ((0xae) as u8), ((0xf0) as u8), ((0x85) as u8), ((0x7d) as u8), ((0x77) as u8), ((0x81) as u8), ((0x1f) as u8), ((0x35) as u8), ((0x2c) as u8), ((0x07) as u8), ((0x3b) as u8), ((0x61) as u8), ((0x08) as u8), ((0xd7) as u8), ((0x2d) as u8), ((0x98) as u8), ((0x10) as u8), ((0xa3) as u8), ((0x09) as u8), ((0x14) as u8), ((0xdf) as u8), ((0xf4) as u8)]];
        let mut pass: i32 = 1;
        aes_key_setup_safe(&key[(0) as usize], &mut key_schedule, 256);
        idx = ((0) as u32);
        while (idx < ((2) as u32)) {
            aes_encrypt_safe(&plaintext[(idx) as usize], &mut enc_buf, &key_schedule, 256);
            pass = i32::from(((pass) != 0 && (((if enc_buf[..((16) as usize)] == ciphertext[(idx) as usize][..((16) as usize)] { 0 } else { 1 })) == 0)));
            aes_decrypt_safe(&ciphertext[(idx) as usize], &mut enc_buf, &key_schedule, 256);
            pass = i32::from(((pass) != 0 && (((if enc_buf[..((16) as usize)] == plaintext[(idx) as usize][..((16) as usize)] { 0 } else { 1 })) == 0)));
            idx = (idx).wrapping_add(1);
        }
        return (pass);
    }

    pub fn aes_cbc_test_safe() -> i32 {
        let mut key_schedule: [u32; 60] = [0; 60];
        let mut enc_buf: [u8; 128] = [0; 128];
        let mut plaintext: [[u8; 32]; 1] = [[((0x6b) as u8), ((0xc1) as u8), ((0xbe) as u8), ((0xe2) as u8), ((0x2e) as u8), ((0x40) as u8), ((0x9f) as u8), ((0x96) as u8), ((0xe9) as u8), ((0x3d) as u8), ((0x7e) as u8), ((0x11) as u8), ((0x73) as u8), ((0x93) as u8), ((0x17) as u8), ((0x2a) as u8), ((0xae) as u8), ((0x2d) as u8), ((0x8a) as u8), ((0x57) as u8), ((0x1e) as u8), ((0x03) as u8), ((0xac) as u8), ((0x9c) as u8), ((0x9e) as u8), ((0xb7) as u8), ((0x6f) as u8), ((0xac) as u8), ((0x45) as u8), ((0xaf) as u8), ((0x8e) as u8), ((0x51) as u8)]];
        let mut ciphertext: [[u8; 32]; 1] = [[((0xf5) as u8), ((0x8c) as u8), ((0x4c) as u8), ((0x04) as u8), ((0xd6) as u8), ((0xe5) as u8), ((0xf1) as u8), ((0xba) as u8), ((0x77) as u8), ((0x9e) as u8), ((0xab) as u8), ((0xfb) as u8), ((0x5f) as u8), ((0x7b) as u8), ((0xfb) as u8), ((0xd6) as u8), ((0x9c) as u8), ((0xfc) as u8), ((0x4e) as u8), ((0x96) as u8), ((0x7e) as u8), ((0xdb) as u8), ((0x80) as u8), ((0x8d) as u8), ((0x67) as u8), ((0x9f) as u8), ((0x77) as u8), ((0x7b) as u8), ((0xc6) as u8), ((0x70) as u8), ((0x2c) as u8), ((0x7d) as u8)]];
        let mut iv: [[u8; 16]; 1] = [[((0x00) as u8), ((0x01) as u8), ((0x02) as u8), ((0x03) as u8), ((0x04) as u8), ((0x05) as u8), ((0x06) as u8), ((0x07) as u8), ((0x08) as u8), ((0x09) as u8), ((0x0a) as u8), ((0x0b) as u8), ((0x0c) as u8), ((0x0d) as u8), ((0x0e) as u8), ((0x0f) as u8)]];
        let mut key: [[u8; 32]; 1] = [[((0x60) as u8), ((0x3d) as u8), ((0xeb) as u8), ((0x10) as u8), ((0x15) as u8), ((0xca) as u8), ((0x71) as u8), ((0xbe) as u8), ((0x2b) as u8), ((0x73) as u8), ((0xae) as u8), ((0xf0) as u8), ((0x85) as u8), ((0x7d) as u8), ((0x77) as u8), ((0x81) as u8), ((0x1f) as u8), ((0x35) as u8), ((0x2c) as u8), ((0x07) as u8), ((0x3b) as u8), ((0x61) as u8), ((0x08) as u8), ((0xd7) as u8), ((0x2d) as u8), ((0x98) as u8), ((0x10) as u8), ((0xa3) as u8), ((0x09) as u8), ((0x14) as u8), ((0xdf) as u8), ((0xf4) as u8)]];
        let mut pass: i32 = 1;
        aes_key_setup_safe(&key[(0) as usize], &mut key_schedule, 256);
        aes_encrypt_cbc_safe(&plaintext[(0) as usize], ((32) as usize), &mut enc_buf, &key_schedule, 256, &iv[(0) as usize]);
        pass = i32::from(((pass) != 0 && (((if enc_buf[..((32) as usize)] == ciphertext[(0) as usize][..((32) as usize)] { 0 } else { 1 })) == 0)));
        aes_decrypt_cbc_safe(&ciphertext[(0) as usize], ((32) as usize), &mut enc_buf, &key_schedule, 256, &iv[(0) as usize]);
        pass = i32::from(((pass) != 0 && (((if enc_buf[..((32) as usize)] == plaintext[(0) as usize][..((32) as usize)] { 0 } else { 1 })) == 0)));
        return (pass);
    }

    pub fn aes_ctr_test_safe() -> i32 {
        let mut key_schedule: [u32; 60] = [0; 60];
        let mut enc_buf: [u8; 128] = [0; 128];
        let mut plaintext: [[u8; 32]; 1] = [[((0x6b) as u8), ((0xc1) as u8), ((0xbe) as u8), ((0xe2) as u8), ((0x2e) as u8), ((0x40) as u8), ((0x9f) as u8), ((0x96) as u8), ((0xe9) as u8), ((0x3d) as u8), ((0x7e) as u8), ((0x11) as u8), ((0x73) as u8), ((0x93) as u8), ((0x17) as u8), ((0x2a) as u8), ((0xae) as u8), ((0x2d) as u8), ((0x8a) as u8), ((0x57) as u8), ((0x1e) as u8), ((0x03) as u8), ((0xac) as u8), ((0x9c) as u8), ((0x9e) as u8), ((0xb7) as u8), ((0x6f) as u8), ((0xac) as u8), ((0x45) as u8), ((0xaf) as u8), ((0x8e) as u8), ((0x51) as u8)]];
        let mut ciphertext: [[u8; 32]; 1] = [[((0x60) as u8), ((0x1e) as u8), ((0xc3) as u8), ((0x13) as u8), ((0x77) as u8), ((0x57) as u8), ((0x89) as u8), ((0xa5) as u8), ((0xb7) as u8), ((0xa7) as u8), ((0xf5) as u8), ((0x04) as u8), ((0xbb) as u8), ((0xf3) as u8), ((0xd2) as u8), ((0x28) as u8), ((0xf4) as u8), ((0x43) as u8), ((0xe3) as u8), ((0xca) as u8), ((0x4d) as u8), ((0x62) as u8), ((0xb5) as u8), ((0x9a) as u8), ((0xca) as u8), ((0x84) as u8), ((0xe9) as u8), ((0x90) as u8), ((0xca) as u8), ((0xca) as u8), ((0xf5) as u8), ((0xc5) as u8)]];
        let mut iv: [[u8; 16]; 1] = [[((0xf0) as u8), ((0xf1) as u8), ((0xf2) as u8), ((0xf3) as u8), ((0xf4) as u8), ((0xf5) as u8), ((0xf6) as u8), ((0xf7) as u8), ((0xf8) as u8), ((0xf9) as u8), ((0xfa) as u8), ((0xfb) as u8), ((0xfc) as u8), ((0xfd) as u8), ((0xfe) as u8), ((0xff) as u8)]];
        let mut key: [[u8; 32]; 1] = [[((0x60) as u8), ((0x3d) as u8), ((0xeb) as u8), ((0x10) as u8), ((0x15) as u8), ((0xca) as u8), ((0x71) as u8), ((0xbe) as u8), ((0x2b) as u8), ((0x73) as u8), ((0xae) as u8), ((0xf0) as u8), ((0x85) as u8), ((0x7d) as u8), ((0x77) as u8), ((0x81) as u8), ((0x1f) as u8), ((0x35) as u8), ((0x2c) as u8), ((0x07) as u8), ((0x3b) as u8), ((0x61) as u8), ((0x08) as u8), ((0xd7) as u8), ((0x2d) as u8), ((0x98) as u8), ((0x10) as u8), ((0xa3) as u8), ((0x09) as u8), ((0x14) as u8), ((0xdf) as u8), ((0xf4) as u8)]];
        let mut pass: i32 = 1;
        aes_key_setup_safe(&key[(0) as usize], &mut key_schedule, 256);
        aes_encrypt_ctr_safe(&plaintext[(0) as usize], ((32) as usize), &mut enc_buf, &key_schedule, 256, &iv[(0) as usize]);
        pass = i32::from(((pass) != 0 && (((if enc_buf[..((32) as usize)] == ciphertext[(0) as usize][..((32) as usize)] { 0 } else { 1 })) == 0)));
        aes_decrypt_ctr_safe(&ciphertext[(0) as usize], ((32) as usize), &mut enc_buf, &key_schedule, 256, &iv[(0) as usize]);
        pass = i32::from(((pass) != 0 && (((if enc_buf[..((32) as usize)] == plaintext[(0) as usize][..((32) as usize)] { 0 } else { 1 })) == 0)));
        return (pass);
    }

    pub fn aes_ccm_test_safe() -> i32 {
        let mut mac_auth: i32 = 0;
        let mut enc_buf_len: u32 = 0;
        let mut enc_buf: [u8; 128] = [0; 128];
        let mut plaintext: [[u8; 32]; 3] = [[((0x20) as u8), ((0x21) as u8), ((0x22) as u8), ((0x23) as u8), 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [((0x20) as u8), ((0x21) as u8), ((0x22) as u8), ((0x23) as u8), ((0x24) as u8), ((0x25) as u8), ((0x26) as u8), ((0x27) as u8), ((0x28) as u8), ((0x29) as u8), ((0x2a) as u8), ((0x2b) as u8), ((0x2c) as u8), ((0x2d) as u8), ((0x2e) as u8), ((0x2f) as u8), 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [((0x20) as u8), ((0x21) as u8), ((0x22) as u8), ((0x23) as u8), ((0x24) as u8), ((0x25) as u8), ((0x26) as u8), ((0x27) as u8), ((0x28) as u8), ((0x29) as u8), ((0x2a) as u8), ((0x2b) as u8), ((0x2c) as u8), ((0x2d) as u8), ((0x2e) as u8), ((0x2f) as u8), ((0x30) as u8), ((0x31) as u8), ((0x32) as u8), ((0x33) as u8), ((0x34) as u8), ((0x35) as u8), ((0x36) as u8), ((0x37) as u8), 0, 0, 0, 0, 0, 0, 0, 0]];
        let mut assoc: [[u8; 32]; 3] = [[((0x00) as u8), ((0x01) as u8), ((0x02) as u8), ((0x03) as u8), ((0x04) as u8), ((0x05) as u8), ((0x06) as u8), ((0x07) as u8), 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [((0x00) as u8), ((0x01) as u8), ((0x02) as u8), ((0x03) as u8), ((0x04) as u8), ((0x05) as u8), ((0x06) as u8), ((0x07) as u8), ((0x08) as u8), ((0x09) as u8), ((0x0a) as u8), ((0x0b) as u8), ((0x0c) as u8), ((0x0d) as u8), ((0x0e) as u8), ((0x0f) as u8), 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [((0x00) as u8), ((0x01) as u8), ((0x02) as u8), ((0x03) as u8), ((0x04) as u8), ((0x05) as u8), ((0x06) as u8), ((0x07) as u8), ((0x08) as u8), ((0x09) as u8), ((0x0a) as u8), ((0x0b) as u8), ((0x0c) as u8), ((0x0d) as u8), ((0x0e) as u8), ((0x0f) as u8), ((0x10) as u8), ((0x11) as u8), ((0x12) as u8), ((0x13) as u8), 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]];
        let mut ciphertext: [[u8; 48]; 3] = [[((0x71) as u8), ((0x62) as u8), ((0x01) as u8), ((0x5b) as u8), ((0x4d) as u8), ((0xac) as u8), ((0x25) as u8), ((0x5d) as u8), 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [((0xd2) as u8), ((0xa1) as u8), ((0xf0) as u8), ((0xe0) as u8), ((0x51) as u8), ((0xea) as u8), ((0x5f) as u8), ((0x62) as u8), ((0x08) as u8), ((0x1a) as u8), ((0x77) as u8), ((0x92) as u8), ((0x07) as u8), ((0x3d) as u8), ((0x59) as u8), ((0x3d) as u8), ((0x1f) as u8), ((0xc6) as u8), ((0x4f) as u8), ((0xbf) as u8), ((0xac) as u8), ((0xcd) as u8), 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [((0xe3) as u8), ((0xb2) as u8), ((0x01) as u8), ((0xa9) as u8), ((0xf5) as u8), ((0xb7) as u8), ((0x1a) as u8), ((0x7a) as u8), ((0x9b) as u8), ((0x1c) as u8), ((0xea) as u8), ((0xec) as u8), ((0xcd) as u8), ((0x97) as u8), ((0xe7) as u8), ((0x0b) as u8), ((0x61) as u8), ((0x76) as u8), ((0xaa) as u8), ((0xd9) as u8), ((0xa4) as u8), ((0x42) as u8), ((0x8a) as u8), ((0xa5) as u8), ((0x48) as u8), ((0x43) as u8), ((0x92) as u8), ((0xfb) as u8), ((0xc1) as u8), ((0xb0) as u8), ((0x99) as u8), ((0x51) as u8), 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]];
        let mut iv: [[u8; 16]; 3] = [[((0x10) as u8), ((0x11) as u8), ((0x12) as u8), ((0x13) as u8), ((0x14) as u8), ((0x15) as u8), ((0x16) as u8), 0, 0, 0, 0, 0, 0, 0, 0, 0], [((0x10) as u8), ((0x11) as u8), ((0x12) as u8), ((0x13) as u8), ((0x14) as u8), ((0x15) as u8), ((0x16) as u8), ((0x17) as u8), 0, 0, 0, 0, 0, 0, 0, 0], [((0x10) as u8), ((0x11) as u8), ((0x12) as u8), ((0x13) as u8), ((0x14) as u8), ((0x15) as u8), ((0x16) as u8), ((0x17) as u8), ((0x18) as u8), ((0x19) as u8), ((0x1a) as u8), ((0x1b) as u8), 0, 0, 0, 0]];
        let mut key: [[u8; 32]; 1] = [[((0x40) as u8), ((0x41) as u8), ((0x42) as u8), ((0x43) as u8), ((0x44) as u8), ((0x45) as u8), ((0x46) as u8), ((0x47) as u8), ((0x48) as u8), ((0x49) as u8), ((0x4a) as u8), ((0x4b) as u8), ((0x4c) as u8), ((0x4d) as u8), ((0x4e) as u8), ((0x4f) as u8), 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]];
        let mut pass: i32 = 1;
        aes_encrypt_ccm_safe(&plaintext[(0) as usize], ((4) as u32), &assoc[(0) as usize], ((8) as u16), &iv[(0) as usize], ((7) as u16), &mut enc_buf, &mut enc_buf_len, ((4) as u32), &key[(0) as usize], 128);
        pass = i32::from(((pass) != 0 && (((if enc_buf[..((enc_buf_len) as usize)] == ciphertext[(0) as usize][..((enc_buf_len) as usize)] { 0 } else { 1 })) == 0)));
        aes_decrypt_ccm_safe(&ciphertext[(0) as usize], ((8) as u32), &assoc[(0) as usize], ((8) as u16), &iv[(0) as usize], ((7) as u16), &mut enc_buf, &mut enc_buf_len, ((4) as u32), &mut mac_auth, &key[(0) as usize], 128);
        pass = i32::from((((pass) != 0 && (((if enc_buf[..((enc_buf_len) as usize)] == plaintext[(0) as usize][..((enc_buf_len) as usize)] { 0 } else { 1 })) == 0)) && (mac_auth) != 0));
        aes_encrypt_ccm_safe(&plaintext[(1) as usize], ((16) as u32), &assoc[(1) as usize], ((16) as u16), &iv[(1) as usize], ((8) as u16), &mut enc_buf, &mut enc_buf_len, ((6) as u32), &key[(0) as usize], 128);
        pass = i32::from(((pass) != 0 && (((if enc_buf[..((enc_buf_len) as usize)] == ciphertext[(1) as usize][..((enc_buf_len) as usize)] { 0 } else { 1 })) == 0)));
        aes_decrypt_ccm_safe(&ciphertext[(1) as usize], ((22) as u32), &assoc[(1) as usize], ((16) as u16), &iv[(1) as usize], ((8) as u16), &mut enc_buf, &mut enc_buf_len, ((6) as u32), &mut mac_auth, &key[(0) as usize], 128);
        pass = i32::from((((pass) != 0 && (((if enc_buf[..((enc_buf_len) as usize)] == plaintext[(1) as usize][..((enc_buf_len) as usize)] { 0 } else { 1 })) == 0)) && (mac_auth) != 0));
        aes_encrypt_ccm_safe(&plaintext[(2) as usize], ((24) as u32), &assoc[(2) as usize], ((20) as u16), &iv[(2) as usize], ((12) as u16), &mut enc_buf, &mut enc_buf_len, ((8) as u32), &key[(0) as usize], 128);
        pass = i32::from(((pass) != 0 && (((if enc_buf[..((enc_buf_len) as usize)] == ciphertext[(2) as usize][..((enc_buf_len) as usize)] { 0 } else { 1 })) == 0)));
        aes_decrypt_ccm_safe(&ciphertext[(2) as usize], ((32) as u32), &assoc[(2) as usize], ((20) as u16), &iv[(2) as usize], ((12) as u16), &mut enc_buf, &mut enc_buf_len, ((8) as u32), &mut mac_auth, &key[(0) as usize], 128);
        pass = i32::from((((pass) != 0 && (((if enc_buf[..((enc_buf_len) as usize)] == plaintext[(2) as usize][..((enc_buf_len) as usize)] { 0 } else { 1 })) == 0)) && (mac_auth) != 0));
        return (pass);
    }

    pub fn aes_test_safe() -> i32 {
        let mut pass: i32 = 1;
        pass = i32::from(((pass) != 0 && (aes_ecb_test_safe()) != 0));
        pass = i32::from(((pass) != 0 && (aes_cbc_test_safe()) != 0));
        pass = i32::from(((pass) != 0 && (aes_ctr_test_safe()) != 0));
        pass = i32::from(((pass) != 0 && (aes_ccm_test_safe()) != 0));
        return (pass);
    }

    pub fn main_safe(argc: i32, argv: &mut [i8]) -> i32 {
        ();
        return (0);
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn print_hex(str: *mut u8, len: i32) {
    let str_slice = unsafe { core::slice::from_raw_parts_mut(str, 3usize) };
    safe_core::print_hex_safe(str_slice, len)
}

#[no_mangle]
pub extern "C" fn aes_ecb_test() -> i32 {
    safe_core::aes_ecb_test_safe()
}

#[no_mangle]
pub extern "C" fn aes_cbc_test() -> i32 {
    safe_core::aes_cbc_test_safe()
}

#[no_mangle]
pub extern "C" fn aes_ctr_test() -> i32 {
    safe_core::aes_ctr_test_safe()
}

#[no_mangle]
pub extern "C" fn aes_ccm_test() -> i32 {
    safe_core::aes_ccm_test_safe()
}

#[no_mangle]
pub extern "C" fn aes_test() -> i32 {
    safe_core::aes_test_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn aes_test_main(argc: i32, argv: *mut i8) -> i32 {
    let argv_slice = unsafe { core::slice::from_raw_parts_mut(argv, 3usize) };
    safe_core::main_safe(argc, argv_slice)
}

