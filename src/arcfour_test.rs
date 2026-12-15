//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `arcfour_test`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type BYTE = u8;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;
    #[allow(unused_imports)]
    use crate::arcfour::safe_core::arcfour_generate_stream_safe;
    #[allow(unused_imports)]
    use crate::arcfour::safe_core::arcfour_key_setup_safe;

    pub fn rc4_test_safe() -> i32 {
        let mut state: [u8; 256] = [0; 256];
        let mut key: [[u8; 10]; 3] = [[75, 101, 121, 0, 0, 0, 0, 0, 0, 0], [87, 105, 107, 105, 0, 0, 0, 0, 0, 0], [83, 101, 99, 114, 101, 116, 0, 0, 0, 0]];
        let mut stream: [[u8; 10]; 3] = [[((0xEB) as u8), ((0x9F) as u8), ((0x77) as u8), ((0x81) as u8), ((0xB7) as u8), ((0x34) as u8), ((0xCA) as u8), ((0x72) as u8), ((0xA7) as u8), ((0x19) as u8)], [((0x60) as u8), ((0x44) as u8), ((0xdb) as u8), ((0x6d) as u8), ((0x41) as u8), ((0xb7) as u8), 0, 0, 0, 0], [((0x04) as u8), ((0xd4) as u8), ((0x6b) as u8), ((0x05) as u8), ((0x3c) as u8), ((0xa8) as u8), ((0x7b) as u8), ((0x59) as u8), 0, 0]];
        let mut stream_len: [i32; 3] = [10, 6, 8];
        let mut buf: [u8; 1024] = [0; 1024];
        let mut idx: i32 = 0;
        let mut pass: i32 = 1;
        idx = 0;
        while (idx < 3) {
            arcfour_key_setup_safe(&mut state, &key[(idx) as usize], ((key[(idx) as usize]).iter().position(|&c| c == 0).unwrap_or((key[(idx) as usize]).len()) as i32));
            arcfour_generate_stream_safe(&mut state, &mut buf, ((stream_len[(idx) as usize]) as usize));
            pass = i32::from(((pass) != 0 && (((if stream[(idx) as usize][..((stream_len[(idx) as usize]) as usize)] == buf[..((stream_len[(idx) as usize]) as usize)] { 0 } else { 1 })) == 0)));
            idx += 1;
        }
        return (pass);
    }

    pub fn main_safe() -> i32 {
        ();
        return (0);
    }

}

#[no_mangle]
pub extern "C" fn rc4_test() -> i32 {
    safe_core::rc4_test_safe()
}

#[no_mangle]
pub extern "C" fn arcfour_test_main() -> i32 {
    safe_core::main_safe()
}

