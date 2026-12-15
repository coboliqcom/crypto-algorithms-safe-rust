//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `base64`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, unused_variables, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type BYTE = u8;

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const charset: [u8; 64] = *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    pub fn revchar_safe(mut ch: i8) -> u8 {
        if ((((ch) as i32) >= (b'A' as i32)) && (((ch) as i32) <= (b'Z' as i32))) {
            ch -= (((b'A' as i32)) as i8);
        } else if ((((ch) as i32) >= (b'a' as i32)) && (((ch) as i32) <= (b'z' as i32))) {
            ch = ((((((ch) as i32) - (b'a' as i32)) + 26)) as i8);
        } else if ((((ch) as i32) >= (b'0' as i32)) && (((ch) as i32) <= (b'9' as i32))) {
            ch = ((((((ch) as i32) - (b'0' as i32)) + 52)) as i8);
        } else if (((ch) as i32) == (b'+' as i32)) {
            ch = ((62) as i8);
        } else if (((ch) as i32) == (b'/' as i32)) {
            ch = ((63) as i8);
        }
        return (((ch)) as u8);
    }

    pub fn base64_encode_safe(in_buf: &[u8], out: &mut [u8], len: usize, mut newline_flag: i32) -> usize {
        let mut idx: usize = 0;
        let mut idx2: usize = 0;
        let mut blks: usize = 0;
        let mut blk_ceiling: usize = 0;
        let mut left_over: usize = 0;
        let mut newline_count: usize = ((0) as usize);
        blks = ((len / ((3) as usize)));
        left_over = (len % ((3) as usize));
        if out.is_empty() {
            idx2 = (blks).wrapping_mul(((4) as usize));
            if (left_over) != 0 {
                idx2 = (idx2).wrapping_add(((4) as usize));
            }
            if (newline_flag) != 0 {
                idx2 = (idx2).wrapping_add((len / ((57) as usize)));
            }
        } else {
            blk_ceiling = (blks).wrapping_mul(((3) as usize));
            idx = ((0) as usize);
            idx2 = ((0) as usize);
            while (idx < blk_ceiling) {
                out[idx2] = charset[(((((in_buf[idx]) as u32)) as u32).wrapping_shr((2) as u32)) as usize];
                out[(idx2).wrapping_add(((1) as usize))] = charset[((((((((((in_buf[idx]) as i32) & 0x03)) << (4)))) as u32) | (((((in_buf[(idx).wrapping_add(((1) as usize))]) as u32)) as u32).wrapping_shr((4) as u32)))) as usize];
                out[(idx2).wrapping_add(((2) as usize))] = charset[((((((((((in_buf[(idx).wrapping_add(((1) as usize))]) as i32) & 0x0f)) << (2)))) as u32) | (((((in_buf[(idx).wrapping_add(((2) as usize))]) as u32)) as u32).wrapping_shr((6) as u32)))) as usize];
                out[(idx2).wrapping_add(((3) as usize))] = charset[((((in_buf[(idx).wrapping_add(((2) as usize))]) as i32) & 0x3F)) as usize];
                if ((((((idx2).wrapping_sub(newline_count)).wrapping_add(((4) as usize))) % ((76) as usize)) == ((0) as usize)) && (newline_flag) != 0) {
                    out[(idx2).wrapping_add(((4) as usize))] = (((b'\n' as i32)) as u8);
                    idx2 = (idx2).wrapping_add(1);
                    newline_count = (newline_count).wrapping_add(1);
                }
                idx = (idx).wrapping_add(((3) as usize));
                idx2 = (idx2).wrapping_add(((4) as usize));
            }
            if (left_over == ((1) as usize)) {
                out[idx2] = charset[(((((in_buf[idx]) as u32)) as u32).wrapping_shr((2) as u32)) as usize];
                out[(idx2).wrapping_add(((1) as usize))] = charset[((((((in_buf[idx]) as i32) & 0x03)) << (4))) as usize];
                out[(idx2).wrapping_add(((2) as usize))] = (((b'=' as i32)) as u8);
                out[(idx2).wrapping_add(((3) as usize))] = (((b'=' as i32)) as u8);
                idx2 = (idx2).wrapping_add(((4) as usize));
            } else if (left_over == ((2) as usize)) {
                out[idx2] = charset[(((((in_buf[idx]) as u32)) as u32).wrapping_shr((2) as u32)) as usize];
                out[(idx2).wrapping_add(((1) as usize))] = charset[((((((((((in_buf[idx]) as i32) & 0x03)) << (4)))) as u32) | (((((in_buf[(idx).wrapping_add(((1) as usize))]) as u32)) as u32).wrapping_shr((4) as u32)))) as usize];
                out[(idx2).wrapping_add(((2) as usize))] = charset[((((((in_buf[(idx).wrapping_add(((1) as usize))]) as i32) & 0x0F)) << (2))) as usize];
                out[(idx2).wrapping_add(((3) as usize))] = (((b'=' as i32)) as u8);
                idx2 = (idx2).wrapping_add(((4) as usize));
            }
        }
        return (idx2);
    }

    pub fn base64_decode_safe(in_buf: &[u8], out: &mut [u8], mut len: usize) -> usize {
        let mut ch: u8 = ((0) as u8);
        let mut idx: usize = ((0) as usize);
        let mut idx2: usize = ((0) as usize);
        let mut blks: usize = ((0) as usize);
        let mut blk_ceiling: usize = ((0) as usize);
        let mut left_over: usize = ((0) as usize);
        if (((in_buf[(len).wrapping_sub(((1) as usize))]) as i32) == (b'=' as i32)) {
            len = (len).wrapping_sub(1);
        }
        if (((in_buf[(len).wrapping_sub(((1) as usize))]) as i32) == (b'=' as i32)) {
            len = (len).wrapping_sub(1);
        }
        blks = (len / ((4) as usize));
        left_over = (len % ((4) as usize));
        if out.is_empty() {
            if ((len >= ((77) as usize)) && (((in_buf[(76) as usize]) as i32) == (b'\n' as i32))) {
                len = (len).wrapping_sub((len / ((((76 + 1))) as usize)));
            }
            blks = (len / ((4) as usize));
            left_over = (len % ((4) as usize));
            idx = (blks).wrapping_mul(((3) as usize));
            if (left_over == ((2) as usize)) {
                idx = (idx).wrapping_add(1);
            } else if (left_over == ((3) as usize)) {
                idx = (idx).wrapping_add(((2) as usize));
            }
        } else {
            blk_ceiling = (blks).wrapping_mul(((4) as usize));
            idx = ((0) as usize);
            idx2 = ((0) as usize);
            while (idx2 < blk_ceiling) {
                if (((in_buf[idx2]) as i32) == (b'\n' as i32)) {
                    idx2 = (idx2).wrapping_add(1);
                }
                out[idx] = ((((((((revchar_safe(((in_buf[idx2]) as i8))) as u32)) as u32).wrapping_shl((2) as u32)) | ((((((((revchar_safe(((in_buf[(idx2).wrapping_add(((1) as usize))]) as i8))) as i32) & 0x30)) >> (4)))) as u32))) as u8);
                out[(idx).wrapping_add(((1) as usize))] = ((((((((revchar_safe(((in_buf[(idx2).wrapping_add(((1) as usize))]) as i8))) as u32)) as u32).wrapping_shl((4) as u32)) | (((((revchar_safe(((in_buf[(idx2).wrapping_add(((2) as usize))]) as i8))) as u32)) as u32).wrapping_shr((2) as u32)))) as u8);
                out[(idx).wrapping_add(((2) as usize))] = ((((((((revchar_safe(((in_buf[(idx2).wrapping_add(((2) as usize))]) as i8))) as u32)) as u32).wrapping_shl((6) as u32)) | ((revchar_safe(((in_buf[(idx2).wrapping_add(((3) as usize))]) as i8))) as u32))) as u8);
                idx = (idx).wrapping_add(((3) as usize));
                idx2 = (idx2).wrapping_add(((4) as usize));
            }
            if (left_over == ((2) as usize)) {
                out[idx] = ((((((((revchar_safe(((in_buf[idx2]) as i8))) as u32)) as u32).wrapping_shl((2) as u32)) | ((((((((revchar_safe(((in_buf[(idx2).wrapping_add(((1) as usize))]) as i8))) as i32) & 0x30)) >> (4)))) as u32))) as u8);
                idx = (idx).wrapping_add(1);
            } else if (left_over == ((3) as usize)) {
                out[idx] = ((((((((revchar_safe(((in_buf[idx2]) as i8))) as u32)) as u32).wrapping_shl((2) as u32)) | ((((((((revchar_safe(((in_buf[(idx2).wrapping_add(((1) as usize))]) as i8))) as i32) & 0x30)) >> (4)))) as u32))) as u8);
                out[(idx).wrapping_add(((1) as usize))] = ((((((((revchar_safe(((in_buf[(idx2).wrapping_add(((1) as usize))]) as i8))) as u32)) as u32).wrapping_shl((4) as u32)) | (((((revchar_safe(((in_buf[(idx2).wrapping_add(((2) as usize))]) as i8))) as u32)) as u32).wrapping_shr((2) as u32)))) as u8);
                idx = (idx).wrapping_add(((2) as usize));
            }
        }
        return (idx);
    }

}

#[no_mangle]
pub extern "C" fn revchar(ch: i8) -> u8 {
    safe_core::revchar_safe(ch)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn base64_encode(in_buf: *const u8, out: *mut u8, len: usize, newline_flag: i32) -> usize {
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    safe_core::base64_encode_safe(in_buf_slice, out_slice, len, newline_flag)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn base64_decode(in_buf: *const u8, out: *mut u8, len: usize) -> usize {
    let in_buf_slice = unsafe { core::slice::from_raw_parts(in_buf, 3usize) };
    let out_slice = unsafe { core::slice::from_raw_parts_mut(out, 3usize) };
    safe_core::base64_decode_safe(in_buf_slice, out_slice, len)
}

