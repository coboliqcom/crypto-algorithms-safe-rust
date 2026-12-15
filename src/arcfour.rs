//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `arcfour`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type BYTE = u8;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn arcfour_key_setup_safe(state: &mut [u8], key: &[u8], len: i32) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut t: u8 = ((0) as u8);
        i = 0;
        while (i < 256) {
            state[(i) as usize] = ((i) as u8);
            i += 1;
        }
        i = 0;
        j = 0;
        while (i < 256) {
            j = ((((j + ((state[(i) as usize]) as i32)) + ((key[((i % len)) as usize]) as i32))) % 256);
            t = state[(i) as usize];
            state[(i) as usize] = state[(j) as usize];
            state[(j) as usize] = t;
            i += 1;
        }
    }

    pub fn arcfour_generate_stream_safe(state: &mut [u8], out: &mut [u8], len: usize) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut idx: usize = ((0) as usize);
        let mut t: u8 = ((0) as u8);
        idx = ((0) as usize);
        i = 0;
        j = 0;
        while (idx < len) {
            i = (((i + 1)) % 256);
            j = (((j + ((state[(i) as usize]) as i32))) % 256);
            t = state[(i) as usize];
            state[(i) as usize] = state[(j) as usize];
            state[(j) as usize] = t;
            out[idx] = state[((((((state[(i) as usize]) as i32) + ((state[(j) as usize]) as i32))) % 256)) as usize];
            idx = (idx).wrapping_add(1);
        }
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn arcfour_key_setup(state: *mut u8, key: *const u8, len: i32) {
    let state_slice = unsafe { core::slice::from_raw_parts_mut(state, 3usize) };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    safe_core::arcfour_key_setup_safe(state_slice, key_slice, len)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn arcfour_generate_stream(state: *mut u8, out: *mut u8, len: usize) {
    let state_slice = unsafe { core::slice::from_raw_parts_mut(state, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    safe_core::arcfour_generate_stream_safe(state_slice, out_slice, len)
}

