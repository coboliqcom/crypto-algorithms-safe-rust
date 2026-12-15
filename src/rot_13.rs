//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `rot_13`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn rot13_safe(str: &mut [i8]) {
        let mut case_type: i32 = 0;
        let mut idx: i32 = 0;
        let mut len: i32 = 0;
        idx = 0;
        len = ((str).iter().position(|&c| c == 0).unwrap_or((str).len()) as i32);
        while (idx < len) {
            if (((((str[(idx) as usize]) as i32) < (b'A' as i32)) || ((((str[(idx) as usize]) as i32) > (b'Z' as i32)) && (((str[(idx) as usize]) as i32) < (b'a' as i32)))) || (((str[(idx) as usize]) as i32) > (b'z' as i32))) {
                idx += 1; continue;
            }
            if (((str[(idx) as usize]) as i32) >= (b'a' as i32)) {
                case_type = (b'a' as i32);
            } else {
                case_type = (b'A' as i32);
            }
            str[(idx) as usize] = (((((((str[(idx) as usize]) as i32) + 13)) % ((case_type + 26)))) as i8);
            if (((str[(idx) as usize]) as i32) < 26) {
                str[(idx) as usize] += ((case_type) as i8);
            }
            idx += 1;
        }
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn rot13(str: *mut i8) {
    let str_slice = unsafe { core::slice::from_raw_parts_mut(str, 3usize) };
    safe_core::rot13_safe(str_slice)
}

