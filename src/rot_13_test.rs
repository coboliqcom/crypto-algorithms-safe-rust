//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `rot_13_test`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;
    #[allow(unused_imports)]
    use crate::rot_13::safe_core::rot13_safe;

    pub fn rot13_test_safe() -> i32 {
        let mut text: [i8; 53] = (b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz\x00").map(|__b| __b as i8);
        let mut code: [i8; 53] = (b"NOPQRSTUVWXYZABCDEFGHIJKLMnopqrstuvwxyzabcdefghijklm\x00").map(|__b| __b as i8);
        let mut buf: [i8; 1024] = [0; 1024];
        let mut pass: i32 = 1;
        { let __s = text; for (__i, &__b) in __s.iter().enumerate() { if __i < buf.len() { buf[__i] = (__b as u8) as i8; } } };
        rot13_safe(&mut buf);
        pass = i32::from(((pass) != 0 && (((if ((code).iter().copied().take_while(|&c| c != 0)).map(|c| c as u8).eq(((buf).iter().copied().take_while(|&c| c != 0)).map(|c| c as u8)) { 0i32 } else { 1i32 })) == 0)));
        rot13_safe(&mut buf);
        pass = i32::from(((pass) != 0 && (((if ((text).iter().copied().take_while(|&c| c != 0)).map(|c| c as u8).eq(((buf).iter().copied().take_while(|&c| c != 0)).map(|c| c as u8)) { 0i32 } else { 1i32 })) == 0)));
        return (pass);
    }

    pub fn main_safe() -> i32 {
        ();
        return (0);
    }

}

#[no_mangle]
pub extern "C" fn rot13_test() -> i32 {
    safe_core::rot13_test_safe()
}

#[no_mangle]
pub extern "C" fn rot_13_test_main() -> i32 {
    safe_core::main_safe()
}

